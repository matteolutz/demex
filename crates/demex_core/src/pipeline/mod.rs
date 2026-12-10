use std::collections::{HashMap, HashSet};

use crate::{
    AttributeValue, ClampedValue, Component, DiscreteFixtureAttributeValues, ExecutorPool,
    FixtureAttributeValues, MasterHandler, PresetPool,
    fixture::{
        Fixture, FixtureChannelFunctionKind, FixtureError, FixturePath, Patch, RelationKind,
    },
    gdtf::{Attribute, AttributeSelector},
    timing::TimingHandler,
};

mod fixture_state;
pub use fixture_state::*;

mod compositor;
pub use compositor::*;

mod multiverse;
pub use multiverse::*;

impl Component for Pipeline {}

#[derive(Debug, Default, Copy, Clone)]
pub enum RelationCache {
    #[default]
    None,
    Multiply(ClampedValue),
    Overwrite(ClampedValue),
}

impl RelationCache {
    pub fn update(&mut self, kind: RelationKind, value: ClampedValue) {
        *self = match (*self, kind) {
            (Self::None, RelationKind::Override) => Self::Overwrite(value),
            (Self::None, RelationKind::Multiply) => Self::Multiply(value),
            (Self::Multiply(_), RelationKind::Override) => Self::Overwrite(value),
            (Self::Multiply(mult), RelationKind::Multiply) => Self::Multiply(mult * value),
            (Self::Overwrite(_), RelationKind::Override) => Self::Overwrite(value),
            (Self::Overwrite(ovr), RelationKind::Multiply) => Self::Overwrite(ovr),
        };
    }
}

#[derive(Debug)]
pub struct Pipeline {
    fixture_states: HashMap<FixturePath, FixtureState>,

    fixture_relation_cache: HashMap<FixturePath, HashMap<Attribute, RelationCache>>,

    multiverse: DmxMultiverse,
}

impl Pipeline {
    pub fn new<'a>(fixtures: impl IntoIterator<Item = &'a Fixture>) -> Self {
        let mut universes: HashSet<u16> = HashSet::new();

        let fixture_states = fixtures
            .into_iter()
            .inspect(|f| {
                universes.insert(f.base_address().universe);
            })
            .map(|f| (f.path(), FixtureState::new(f)))
            .collect::<HashMap<_, _>>();

        let fixture_relation_cache = fixture_states
            .iter()
            .map(|(&path, _)| (path, HashMap::new()))
            .collect();

        Self {
            fixture_states,
            fixture_relation_cache,
            multiverse: DmxMultiverse::with_universes(universes),
        }
    }

    pub fn fixtures(&self) -> &HashMap<FixturePath, FixtureState> {
        &self.fixture_states
    }

    pub fn multiverse(&self) -> &DmxMultiverse {
        &self.multiverse
    }

    /// Set default fixture states for fixtures that are present in the patch
    /// but not in the current fixture states.
    pub fn insert_new_fixtures(&mut self, patch: &Patch) {
        for fixture in patch.fixtures() {
            if self.fixture_states.contains_key(&fixture.path) {
                continue;
            }

            self.fixture_states
                .insert(fixture.path, FixtureState::new(fixture));
        }
    }
    pub fn fixture(&self, fixture_path: &FixturePath) -> Result<&FixtureState, FixtureError> {
        self.fixture_states
            .get(fixture_path)
            .ok_or(FixtureError::NotFound(*fixture_path))
    }

    pub fn fixture_mut(
        &mut self,
        fixture_path: &FixturePath,
    ) -> Result<&mut FixtureState, FixtureError> {
        self.fixture_states
            .get_mut(fixture_path)
            .ok_or(FixtureError::NotFound(*fixture_path))
    }

    pub fn home_all(&mut self, clear_sources: bool) -> Result<(), FixtureError> {
        for (_, state) in self.fixture_states.iter_mut() {
            state.home(clear_sources)?;
        }

        Ok(())
    }

    pub fn highlight(&mut self, fixture_path: &FixturePath) -> Result<(), FixtureError> {
        let state = self.fixture_mut(fixture_path)?;
        state.push_value_source(AttributeValueSource::highlight());
        Ok(())
    }

    pub fn unhighlight_all(&mut self) -> Result<(), FixtureError> {
        for (_, state) in self.fixture_states.iter_mut() {
            state.remove_value_source(AttributeValueSourceVariant::Highlight);
        }
        Ok(())
    }

    /// Set programmer values for all of the given fixtures.
    /// This will ignore any errors, so that if one fixture or
    /// one attribute fails, the others will still be set.
    pub fn set_programmer_values<V>(
        &mut self,
        values: HashMap<FixturePath, HashMap<Attribute, V>>,
        patch: &Patch,
        issued_at: std::time::Instant,
    ) -> Result<(), FixtureError>
    where
        V: Into<AttributeValue>,
    {
        for (fpath, attr_values) in values {
            let state = self.fixture_mut(&fpath)?;
            let fixture = patch.fixture(&fpath)?;

            _ = state
                .set_programmer_values(fixture, attr_values, issued_at)
                .inspect_err(|err| {
                    log::warn!(
                        "Failed to set programmer values for fixture {}: {}",
                        fpath,
                        err
                    )
                });
        }

        Ok(())
    }

    pub fn tagged_programmer_discrete_values(
        &self,
        fixtures: impl IntoIterator<Item = FixturePath>,
        selector: impl Into<AttributeSelector>,
        patch: &Patch,
        preset_pool: &PresetPool,
        timing_handler: &TimingHandler,
    ) -> DiscreteFixtureAttributeValues {
        let selector = selector.into();

        fixtures
            .into_iter()
            .filter_map(|fpath| {
                let fixture = patch.fixture(&fpath).ok()?;
                let state = self.fixture_states.get(&fpath)?;

                let discrete_values = state
                    .tagged_programmer_values(selector.clone())
                    .map(|(attribute, value)| {
                        (
                            attribute,
                            value.to_discrete(fixture, &attribute, preset_pool, timing_handler),
                        )
                    })
                    .collect();

                Some((fpath, discrete_values))
            })
            .collect()
    }

    pub fn tagged_programmer_values(
        &self,
        fixtures: impl IntoIterator<Item = FixturePath>,
        selector: impl Into<AttributeSelector>,
    ) -> FixtureAttributeValues {
        let selector = selector.into();

        fixtures
            .into_iter()
            .filter_map(|fpath| {
                let state = self.fixture_states.get(&fpath)?;

                let values = state
                    .tagged_programmer_values(selector.clone())
                    .map(|(attribute, value)| (attribute, value.clone()))
                    .collect();

                Some((fpath, values))
            })
            .collect()
    }

    /// Iterate over all fixture states and compose the output value
    /// for each attribute. If the output value has changed, update the
    /// cached output value.
    pub fn update_output_values(
        &mut self,
        patch: &Patch,
        preset_pool: &PresetPool,
        executor_pool: &ExecutorPool,
        timing_handler: &TimingHandler,
        updated_output_values: &mut HashMap<FixturePath, HashMap<Attribute, AttributeValue>>,
    ) -> Result<(), FixtureError> {
        // FIXME: this is used as the "updated_at" time for the output values,
        // but it should be the time that the compositor calculated the value,
        // not the time that we are iterating over the fixture states.
        let now = std::time::Instant::now();

        for (path, state) in self.fixture_states.iter_mut() {
            let fixture = patch.fixture(path)?;

            for (attribute, cf) in fixture.channel_functions() {
                let new_output_value = state
                    .compositor()
                    .compose_value(
                        fixture,
                        state,
                        (attribute, cf),
                        executor_pool,
                        preset_pool,
                        timing_handler,
                    )
                    .unwrap_or_default();

                let Some(output_value) = state.cached_output_mut().get_mut(attribute) else {
                    continue;
                };

                if !output_value.should_update_from(&new_output_value) {
                    continue;
                }

                updated_output_values
                    .entry(*path)
                    .or_default()
                    .insert(*attribute, new_output_value.value.clone());
                output_value.update(new_output_value);

                if let Some(physical_cache) = cf
                    .physical_channel_ix()
                    .and_then(|ix| state.physical_control_cache_entry_mut(ix))
                {
                    physical_cache.update_from((attribute, cf), now);
                }
            }
        }

        Ok(())
    }

    pub fn map_output_values(
        &mut self,
        patch: &Patch,
        preset_pool: &PresetPool,
        timing_handler: &TimingHandler,
        master_handler: &mut MasterHandler,
    ) -> Result<(), FixtureError> {
        self.multiverse.clear_dirty_universes();

        // clear the fixture relation cache, since we will be recalculating it
        self.fixture_relation_cache
            .iter_mut()
            .for_each(|(_, c)| c.clear());

        for (path, state) in self.fixture_states.iter_mut() {
            let fixture = patch.fixture(path)?;

            let fixture_master_changed = master_handler.force_output().should_force_output(path);
            let fixture_master_value = master_handler.get_fixture_master_value(path);

            for (attribute, cf) in fixture.channel_functions() {
                // if this is a physical chanenl function,
                // we need to check if the physical control cache entry
                // should output this attribute. If not, we skip it.
                // we could also do this below in the match {..} but
                // when doing it here, we can skip the discrete value calculation
                if let Some(physical_cache) = cf
                    .physical_channel_ix()
                    .and_then(|ix| state.physical_control_cache_entry(ix))
                {
                    if !physical_cache.should_output(attribute) {
                        continue;
                    }
                }

                // get the cached output value for this attribute
                let Some(output_value) = state.cached_output_mut().get_mut(&attribute) else {
                    continue;
                };

                let should_master_output = fixture_master_changed && cf.should_react_to_master();

                // if it should not output, we skip it
                if !output_value.should_output(preset_pool) && !should_master_output {
                    continue;
                }

                let discrete_value = output_value.value().to_discrete(
                    fixture,
                    attribute,
                    preset_pool,
                    timing_handler,
                );
                output_value.reset();

                let value_multiplier = if cf.should_react_to_master() {
                    fixture_master_value.as_f32()
                } else {
                    1.0
                };

                let clamped_value = discrete_value.to_projected(cf, value_multiplier);

                match cf.kind() {
                    FixtureChannelFunctionKind::Physical { addresses, .. } => {
                        self.multiverse.set_clamped_value(addresses, clamped_value);
                    }
                    FixtureChannelFunctionKind::Virtual { relations } => {
                        for rel in relations {
                            let fixture_rel_cache = self
                                .fixture_relation_cache
                                .entry(rel.fixture_path)
                                .or_default(); // should the fixture

                            let attribute_rel_cache =
                                fixture_rel_cache.entry(rel.attribute).or_default();

                            attribute_rel_cache.update(rel.kind, clamped_value);
                        }
                    }
                }
            }

            // TODO: resolve relation cache
        }

        Ok(())
    }

    //     // TODO: optimize this really, really bad function
    //     pub fn submit_output_values(
    //         &mut self,
    //         value_queue_tx: &mpsc::Sender<PipelineQueueEntry>,
    //         patch: &Patch,
    //         preset_pool: &PresetPool,
    //         timing_handler: &TimingHandler,
    //         master_handler: &mut MasterHandler,
    //     ) -> Result<(), FixtureError> {
    //         // this contains attributes, that we need to force update
    //         // in a second pass
    //         let mut force_output_attributes = HashSet::new();
    //
    //         for (path, state) in self.fixture_states.iter_mut() {
    //             force_output_attributes.clear();
    //             let mut updated_values = HashMap::new();
    //
    //             let fixture = patch.fixture(path)?;
    //
    //             // is this fixture affected by any master changes?
    //             let output_for_master_change = master_handler.force_output().should_force_output(path);
    //
    //             for (attribute, output_value) in state.cached_output_mut() {
    //                 let cf = fixture.channel_function(attribute);
    //
    //                 // is this attribute affected by master changes or is it in the force output set?
    //                 let should_force_output_attribute = (output_for_master_change
    //                     && cf.as_ref().is_some_and(|cf| cf.should_react_to_master()))
    //                     || force_output_attributes.contains(attribute);
    //
    //                 if !should_force_output_attribute && !output_value.should_output(preset_pool) {
    //                     continue;
    //                 }
    //
    //                 // if we added this attribute to the force output set in a previous iteration,
    //                 // remove it now that we are processing it
    //                 force_output_attributes.remove(attribute);
    //
    //                 // get the discrete value for this attribute
    //                 let discrete_value = output_value.value().to_discrete(
    //                     fixture,
    //                     &attribute,
    //                     preset_pool,
    //                     timing_handler,
    //                 );
    //
    //                 // insert the updated value into the map
    //                 updated_values.insert(*attribute, (discrete_value, None));
    //
    //                 // this means we just homed this attribute
    //                 if output_value.value().is_home()
    //                 // if the channel function is not initial, we should also output the initial
    //                 // attribute
    //                     && let Some(FixtureChannelFunctionInitial::Other(other)) = cf.map(|cf| cf.initial)
    //                 {
    //                     // add the initial attribute to the force output set
    //                     force_output_attributes.insert(other.clone());
    //                 }
    //
    //                 // reset the output value to clear any pending updates
    //                 output_value.reset();
    //             }
    //
    //             // add any remaining force output attributes to the queue
    //             for force_output_attribute in force_output_attributes.drain() {
    //                 let Some(output_value) = state.cached_output_mut().get_mut(&force_output_attribute)
    //                 else {
    //                     continue;
    //                 };
    //
    //                 let discrete_value = output_value.value().clone().to_discrete(
    //                     fixture,
    //                     &force_output_attribute,
    //                     preset_pool,
    //                     timing_handler,
    //                 );
    //
    //                 updated_values.insert(force_output_attribute, (discrete_value, None));
    //
    //                 // the output_value should already be reset.
    //                 // If it was flagged dirty, it should have been cleared by the previous pass.
    //                 // But just to make sure..
    //                 output_value.reset();
    //             }
    //
    //             if !updated_values.is_empty() {
    //                 let master_value = master_handler.get_fixture_master_value(path);
    //
    //                 value_queue_tx
    //                     .send(PipelineQueueEntry {
    //                         fixture_path: *path,
    //                         master_value,
    //                         values: updated_values,
    //                     })
    //                     .expect("Output channel has hung up");
    //             }
    //         }
    //
    //         master_handler.update();
    //
    //         Ok(())
    //     }
}
