use std::{collections::HashMap, fmt::Debug};

use itertools::Itertools;
use serde::{Deserialize, Serialize};

use crate::{
    Action, AttributeValue, AttributeValuePresetState, DiscreteFixtureAttributeValues,
    DiscreteFixtureAttributeValuesExt, FixtureAttributeValues, FixtureSelection, Phase, Pool,
    PoolError, PoolType, Speed, UpdateCtx, UpdateMode,
    color::color_space::RgbColorSpace,
    effect::{KeyframeEffect, KeyframeEffectRuntime},
    event::DemexEvent,
    fixture::{FixturePath, Patch},
    gdtf::{Attribute, FeatureGroup},
    preset::{
        FixturePreset, FixturePresetData, FixturePresetDisplayColor, FixturePresetId, Group,
        MAX_DISPLAY_COLORS, Macro,
    },
    sequence::{
        Sequence,
        cue::{Cue, CueIdx, CueTiming, CueTrigger},
    },
    timing::TimingHandler,
};

mod error;
pub use error::*;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PresetPool {
    groups: HashMap<u32, Group>,

    macros: HashMap<u32, Macro>,

    sequences: HashMap<u32, Sequence>,

    presets: HashMap<FixturePresetId, FixturePreset>,
}

impl Default for PresetPool {
    fn default() -> Self {
        Self {
            groups: HashMap::new(),
            macros: HashMap::new(),
            sequences: HashMap::new(),
            presets: HashMap::new(),
        }
    }
}

// Groups
impl PresetPool {
    pub fn record_group(
        &mut self,
        ctx: &mut UpdateCtx,
        fixture_selection: FixtureSelection,
        id: u32,
        name: Option<String>,
    ) -> Result<(), PresetPoolError> {
        if self.groups.contains_key(&id) {
            return Err(PresetPoolError::PresetAlreadyExists(id));
        }

        let group = Group::new(id, name, fixture_selection);
        self.groups.insert(id, group);
        ctx.emit(DemexEvent::PoolItemAdded(PoolType::Group, id));

        Ok(())
    }

    pub fn get_group(&self, id: u32) -> Result<&Group, PresetPoolError> {
        self.groups
            .get(&id)
            .ok_or(PresetPoolError::PresetNotFound(id))
    }

    pub fn get_group_mut(&mut self, id: u32) -> Result<&mut Group, PresetPoolError> {
        self.groups
            .get_mut(&id)
            .ok_or(PresetPoolError::PresetNotFound(id))
    }

    pub fn groups(&self) -> &HashMap<u32, Group> {
        &self.groups
    }

    pub fn next_group_id(&self) -> u32 {
        self.groups.keys().max().unwrap_or(&0) + 1
    }

    pub fn delete_group(&mut self, ctx: &mut UpdateCtx, id: u32) -> Result<(), PresetPoolError> {
        self.groups
            .remove(&id)
            .ok_or(PresetPoolError::PresetNotFound(id))?;

        ctx.emit(DemexEvent::PoolItemsDeleted {
            pool_type: PoolType::Group,
            from_id: id,
            to_id: id,
        });

        Ok(())
    }
}

impl PresetPool {
    pub fn record_preset(
        &mut self,
        ctx: &mut UpdateCtx,
        id: FixturePresetId,
        name: Option<String>,
        should_next: bool,
        data: DiscreteFixtureAttributeValues,
        patch: &Patch,
    ) -> Result<(), PresetPoolError> {
        if let Some(preset) = self.presets.get_mut(&id) {
            if should_next {
                preset.record_next(ctx, data, patch)?;
                return Ok(());
            } else {
                return Err(PresetPoolError::FeaturePresetAlreadyExists(id));
            }
        }

        let display_colors = if id.feature_group == FeatureGroup::Color {
            let colors = data
                .keys()
                .filter_map(|fpath| {
                    patch
                        .fixture(fpath)
                        .ok()
                        .and_then(|fixture| data.get_rgb_color(fixture, RgbColorSpace::default()))
                        .map(FixturePresetDisplayColor::from_rgb_value)
                })
                .dedup()
                .collect::<Vec<_>>();

            if colors.len() > MAX_DISPLAY_COLORS {
                let step_by = (colors.len() / MAX_DISPLAY_COLORS) + 1;
                colors
                    .into_iter()
                    .step_by(step_by)
                    .take(MAX_DISPLAY_COLORS)
                    .collect()
            } else {
                colors
            }
        } else {
            vec![]
        };

        let preset = FixturePreset::new(
            id,
            name,
            FixturePresetData::Default { data },
            display_colors,
        )?;
        self.presets.insert(id, preset);

        ctx.emit(DemexEvent::PoolItemAdded(
            PoolType::Preset(id.feature_group),
            id.preset_id,
        ));

        Ok(())
    }

    pub fn create_effect_preset(
        &mut self,
        ctx: &mut UpdateCtx,
        id: FixturePresetId,
        name: Option<String>,
    ) -> Result<(), PresetPoolError> {
        if self.presets.contains_key(&id) {
            return Err(PresetPoolError::FeaturePresetAlreadyExists(id));
        }

        let preset = FixturePreset::new(
            id,
            name,
            FixturePresetData::KeyframeEffect {
                runtime: KeyframeEffectRuntime::new(
                    KeyframeEffect::new(),
                    Speed::default(),
                    Phase::default(),
                ),
            },
            vec![],
        )?;
        self.presets.insert(id, preset);

        ctx.emit(DemexEvent::PoolItemAdded(
            PoolType::Preset(id.feature_group),
            id.preset_id,
        ));

        Ok(())
    }

    pub fn update_preset(
        &mut self,
        id: FixturePresetId,
        keyframe_idx: Option<usize>,
        data: DiscreteFixtureAttributeValues,
        patch: &Patch,
        update_mode: UpdateMode,
    ) -> Result<usize, PresetPoolError> {
        let preset = self.get_preset_mut(id)?;

        let values_updated = preset.update(patch, data, update_mode, keyframe_idx)?;

        Ok(values_updated)
    }

    pub fn move_preset(
        &mut self,
        ctx: &mut UpdateCtx,
        id: FixturePresetId,
        target_preset: FixturePresetId,
    ) -> Result<(), PresetPoolError> {
        let mut preset_to_move = self.get_preset(id)?.clone();

        let target_preset_result = self.get_preset(target_preset);

        if let Ok(target_preset) = target_preset_result {
            return Err(PresetPoolError::PresetAlreadyExists(
                target_preset.id().preset_id,
            ));
        }

        preset_to_move.move_to(target_preset);
        self.presets.remove(&id);
        self.presets.insert(target_preset, preset_to_move);

        ctx.emit(DemexEvent::PoolItemMoved {
            pool_type: PoolType::Preset(target_preset.feature_group),
            from_id: id.preset_id,
            to_id: target_preset.preset_id,
        });

        Ok(())
    }

    pub fn presets_mut(&mut self) -> &mut HashMap<FixturePresetId, FixturePreset> {
        &mut self.presets
    }

    pub fn presets(&self) -> &HashMap<FixturePresetId, FixturePreset> {
        &self.presets
    }

    pub fn presets_for_feature_group(&self, feature_group: FeatureGroup) -> Vec<&FixturePreset> {
        self.presets
            .values()
            .filter(|p| p.id().feature_group == feature_group)
            .collect()
    }

    pub fn next_preset_id(&self, feature_group: FeatureGroup) -> u32 {
        self.presets
            .keys()
            .filter(|k| k.feature_group == feature_group)
            .map(|k| k.preset_id)
            .max()
            .unwrap_or(0)
            + 1
    }

    pub fn get_preset_range(
        &self,
        preset_id_from: FixturePresetId,
        preset_id_to: FixturePresetId,
    ) -> Result<Vec<&FixturePreset>, PresetPoolError> {
        let mut presets = Vec::new();

        if preset_id_from.feature_group != preset_id_to.feature_group {
            return Err(PresetPoolError::FeatureGroupMismatch(
                preset_id_from.feature_group,
                preset_id_to.feature_group,
            ));
        }

        for i in preset_id_from.preset_id..=preset_id_to.preset_id {
            let preset = self.get_preset(FixturePresetId {
                feature_group: preset_id_from.feature_group,
                preset_id: i,
            })?;
            presets.push(preset);
        }

        Ok(presets)
    }

    pub fn get_preset(
        &self,
        preset_id: FixturePresetId,
    ) -> Result<&FixturePreset, PresetPoolError> {
        self.presets
            .get(&preset_id)
            .ok_or(PresetPoolError::FeaturePresetNotFound(preset_id))
    }

    pub fn get_preset_mut(
        &mut self,
        preset_id: FixturePresetId,
    ) -> Result<&mut FixturePreset, PresetPoolError> {
        self.presets
            .get_mut(&preset_id)
            .ok_or(PresetPoolError::FeaturePresetNotFound(preset_id))
    }

    pub fn get_preset_value_for_fixture(
        &self,
        preset_id: FixturePresetId,
        fixture_path: &FixturePath,
        attribute: &Attribute,
        timing_handler: &TimingHandler,
        state: Option<&AttributeValuePresetState>,
    ) -> Option<AttributeValue> {
        let preset = self.get_preset(preset_id);

        preset
            .ok()
            .and_then(|p| p.value(fixture_path, attribute, timing_handler, state))
    }

    fn delete_preset(&mut self, preset_id: FixturePresetId) -> Result<(), PresetPoolError> {
        self.presets
            .remove(&preset_id)
            .ok_or(PresetPoolError::FeaturePresetNotFound(preset_id))?;
        Ok(())
    }

    pub fn delete_preset_range(
        &mut self,
        ctx: &mut UpdateCtx,
        preset_id_from: FixturePresetId,
        preset_id_to: FixturePresetId,
    ) -> Result<usize, PresetPoolError> {
        if preset_id_from.feature_group != preset_id_to.feature_group {
            return Err(PresetPoolError::FeatureGroupMismatch(
                preset_id_from.feature_group,
                preset_id_to.feature_group,
            ));
        }

        let mut count = 0;
        for id in preset_id_from.preset_id..=preset_id_to.preset_id {
            self.delete_preset(FixturePresetId {
                feature_group: preset_id_from.feature_group,
                preset_id: id,
            })?;
            count += 1;
        }

        ctx.emit(DemexEvent::PoolItemsDeleted {
            pool_type: PoolType::Preset(preset_id_from.feature_group),
            from_id: preset_id_from.preset_id,
            to_id: preset_id_to.preset_id,
        });

        Ok(count)
    }

    pub fn make_preset_global(
        &mut self,
        ctx: &mut UpdateCtx,
        id: FixturePresetId,
    ) -> Result<(), PresetPoolError> {
        let preset = self.get_preset_mut(id)?;
        preset.make_global()?;
        ctx.emit(DemexEvent::KeyframeEffectUpdate(id));
        Ok(())
    }
}

// Macros
impl PresetPool {
    pub fn create_macro(
        &mut self,
        ctx: &mut UpdateCtx,
        id: u32,
        name: Option<String>,
        action: Box<Action>,
    ) -> Result<(), PresetPoolError> {
        if self.macros.contains_key(&id) {
            return Err(PresetPoolError::PresetAlreadyExists(id));
        }

        self.macros.insert(id, Macro::new(id, name, action));
        ctx.emit(DemexEvent::PoolItemAdded(PoolType::Macro, id));

        Ok(())
    }

    pub fn get_macro(&self, id: u32) -> Result<&Macro, PresetPoolError> {
        self.macros
            .get(&id)
            .ok_or(PresetPoolError::PresetNotFound(id))
    }

    pub fn get_macro_mut(&mut self, id: u32) -> Result<&mut Macro, PresetPoolError> {
        self.macros
            .get_mut(&id)
            .ok_or(PresetPoolError::PresetNotFound(id))
    }

    pub fn next_macro_id(&self) -> u32 {
        self.macros.keys().max().unwrap_or(&0) + 1
    }

    pub fn delete_macro(&mut self, ctx: &mut UpdateCtx, id: u32) -> Result<(), PresetPoolError> {
        self.macros
            .remove(&id)
            .ok_or(PresetPoolError::PresetNotFound(id))?;

        ctx.emit(DemexEvent::PoolItemsDeleted {
            pool_type: PoolType::Macro,
            from_id: id,
            to_id: id,
        });

        Ok(())
    }

    pub fn macros(&self) -> &HashMap<u32, Macro> {
        &self.macros
    }
}

// Sequences
impl PresetPool {
    pub fn create_sequence(
        &mut self,
        ctx: &mut UpdateCtx,
        id: u32,
        name: Option<String>,
    ) -> Result<(), PresetPoolError> {
        if self.sequences.contains_key(&id) {
            return Err(PresetPoolError::PresetAlreadyExists(id));
        }

        self.sequences.insert(
            id,
            Sequence::new(id, name.unwrap_or(format!("Sequence {}", id))),
        );
        ctx.emit(DemexEvent::PoolItemAdded(PoolType::Sequence, id));

        Ok(())
    }

    pub fn next_sequence_id(&self) -> u32 {
        self.sequences.keys().max().unwrap_or(&0) + 1
    }

    pub fn update_sequence_cue(
        &mut self,
        sequence_id: u32,
        cue_idx: CueIdx,
        update_mode: UpdateMode,
        new_data: FixtureAttributeValues,
        new_selection: &FixtureSelection,
    ) -> Result<usize, PresetPoolError> {
        let sequence = self
            .sequences
            .get_mut(&sequence_id)
            .ok_or(PresetPoolError::PresetNotFound(sequence_id))?;

        let cue = sequence
            .cues_mut()
            .iter_mut()
            .find(|c| c.cue_idx() == cue_idx)
            .ok_or(PresetPoolError::CueNotFound(sequence_id, cue_idx))?;

        let values_updated = cue.update(sequence_id, new_data, new_selection, update_mode)?;

        Ok(values_updated)
    }

    pub fn record_sequence_cue(
        &mut self,
        ctx: &mut UpdateCtx,
        sequence_id: u32,
        cue_idx: Option<CueIdx>,
        data: FixtureAttributeValues,
        selection: FixtureSelection,
    ) -> Result<(), PresetPoolError> {
        // does this cue already exist?
        if let Some(cue_idx) = cue_idx {
            if self
                .sequences
                .get(&sequence_id)
                .ok_or(PresetPoolError::PresetNotFound(sequence_id))?
                .cues()
                .iter()
                .any(|c| c.cue_idx() == cue_idx)
            {
                return Err(PresetPoolError::CueAlreadyExists(sequence_id, cue_idx));
            }
        }

        let discrete_cue_idx = match cue_idx {
            Some(cue_idx) => cue_idx,
            None => {
                let sequence = self
                    .sequences
                    .get(&sequence_id)
                    .ok_or(PresetPoolError::PresetNotFound(sequence_id))?;
                sequence.next_cue_idx()
            }
        };

        let cue = Cue::new(
            discrete_cue_idx,
            data,
            selection,
            0.0,
            0.0,
            0.0,
            CueTiming::default(),
            CueTrigger::Manual,
        );

        let cues = self
            .sequences
            .get_mut(&sequence_id)
            .ok_or(PresetPoolError::PresetNotFound(sequence_id))?
            .cues_mut();

        for (idx, c) in cues.iter().enumerate() {
            if c.cue_idx() > discrete_cue_idx {
                cues.insert(idx, cue);

                ctx.emit(DemexEvent::PoolItemAdded(
                    PoolType::SequenceCue(sequence_id),
                    discrete_cue_idx.into(),
                ));
                return Ok(());
            }
        }

        // if we didn't insert the cue yet, it means it's the last cue
        cues.push(cue);
        ctx.emit(DemexEvent::PoolItemAdded(
            PoolType::SequenceCue(sequence_id),
            discrete_cue_idx.into(),
        ));

        Ok(())
    }

    pub fn get_sequence(&self, id: u32) -> Result<&Sequence, PresetPoolError> {
        self.sequences
            .get(&id)
            .ok_or(PresetPoolError::PresetNotFound(id))
    }

    pub fn get_sequence_mut(&mut self, id: u32) -> Result<&mut Sequence, PresetPoolError> {
        self.sequences
            .get_mut(&id)
            .ok_or(PresetPoolError::PresetNotFound(id))
    }

    pub fn sequences(&self) -> &HashMap<u32, Sequence> {
        &self.sequences
    }

    pub fn delete_sequence(&mut self, ctx: &mut UpdateCtx, id: u32) -> Result<(), PresetPoolError> {
        self.sequences
            .remove(&id)
            .ok_or(PresetPoolError::PresetNotFound(id))?;

        ctx.emit(DemexEvent::PoolItemsDeleted {
            pool_type: PoolType::Sequence,
            from_id: id,
            to_id: id,
        });

        Ok(())
    }

    pub fn delete_sequence_cues(
        &mut self,
        ctx: &mut UpdateCtx,
        sequence_id: u32,
        cue_from: CueIdx,
        cue_to: CueIdx,
    ) -> Result<usize, PresetPoolError> {
        if cue_from > cue_to {
            return Err(PresetPoolError::InvalidCueRange(cue_from, cue_to));
        }

        let sequence = self
            .sequences
            .get_mut(&sequence_id)
            .ok_or(PresetPoolError::PresetNotFound(sequence_id))?;

        let initial_len = sequence.cues().len();
        sequence
            .cues_mut()
            .retain(|c| c.cue_idx() < cue_from || c.cue_idx() > cue_to);

        ctx.emit(DemexEvent::PoolItemsDeleted {
            pool_type: PoolType::SequenceCue(sequence_id),
            from_id: cue_from.into(),
            to_id: cue_to.into(),
        });

        Ok(initial_len - sequence.cues().len())
    }
}

impl Pool for PresetPool {
    fn get(
        &self,
        pool_type: crate::pool::PoolType,
        id: u32,
    ) -> Result<crate::pool::PoolItem, crate::pool::PoolError> {
        match pool_type {
            PoolType::Preset(preset_type) => {
                let preset_id = FixturePresetId::new(preset_type, id);
                let item = self
                    .presets
                    .get(&preset_id)
                    .ok_or(PoolError::PoolItemNotFound(pool_type, id))?;
                Ok(item.into())
            }
            PoolType::Sequence => Ok(self
                .sequences
                .get(&id)
                .ok_or(PoolError::PoolItemNotFound(pool_type, id))?
                .into()),
            PoolType::Group => Ok(self
                .groups
                .get(&id)
                .ok_or(PoolError::PoolItemNotFound(pool_type, id))?
                .into()),
            PoolType::Macro => Ok(self
                .macros
                .get(&id)
                .ok_or(PoolError::PoolItemNotFound(pool_type, id))?
                .into()),
            pool_type => Err(PoolError::InvalidPoolType(pool_type)),
        }
    }

    fn get_all(&self, pool_type: PoolType) -> Result<Vec<crate::pool::PoolItem>, PoolError> {
        match pool_type {
            PoolType::Preset(preset_type) => {
                let presets = self
                    .presets
                    .values()
                    .filter(|p| p.id().feature_group == preset_type)
                    .map(|p| p.into())
                    .collect();

                Ok(presets)
            }
            PoolType::Sequence => Ok(self.sequences.values().map(|s| s.into()).collect()),
            PoolType::Group => Ok(self.groups.values().map(|s| s.into()).collect()),
            PoolType::Macro => Ok(self.macros.values().map(|s| s.into()).collect()),
            pool_type => Err(PoolError::InvalidPoolType(pool_type)),
        }
    }

    fn set_name(
        &mut self,
        _pool_type: crate::pool::PoolType,
        _id: u32,
        _name: String,
    ) -> Result<(), crate::pool::PoolError> {
        todo!()
    }
}
