use std::{
    collections::{BTreeMap, HashMap},
    ops::Deref,
};

use crate::{
    AttributeValue, PresetPool,
    fixture::{Fixture, FixtureChannelFunction, FixtureError},
    gdtf::{Attribute, AttributeSelector},
    pipeline::{
        AttributeValueCompositor, AttributeValueSource, AttributeValueSourceVariant,
        CompositedAttributeValue,
    },
};

#[derive(Debug, Clone)]
pub struct AttributeValueCache {
    pub value: CompositedAttributeValue,

    /// When set to true, this will cause the output value
    /// to be submitted to the output thread in the next iteration
    pub was_updated: bool,

    /// When set to true, this will cause the output value
    /// to be `update()`d in the next iteration, even if the value is
    /// the same as before.
    pub force_update: bool,
}

impl AttributeValueCache {
    pub fn should_output(&self, preset_pool: &PresetPool) -> bool {
        self.was_updated || self.value.has_effect(preset_pool)
    }

    pub fn new_changed(value: CompositedAttributeValue) -> Self {
        Self {
            was_updated: true,
            force_update: true,
            value,
        }
    }

    pub fn reset(&mut self) {
        self.was_updated = false;
        self.force_update = false;
    }

    pub fn should_update_from(&self, value: &CompositedAttributeValue) -> bool {
        self.force_update || &self.value != value
    }

    pub fn update(&mut self, value: CompositedAttributeValue) {
        self.was_updated = true;
        self.force_update = false;
        self.value = value;
    }

    pub fn value(&self) -> &AttributeValue {
        &self.value
    }
}

/// Represents a value in the programmer,
/// along with its last updated time.
#[derive(Debug, Default, Clone)]
pub struct ProgrammerValue {
    /// The actual attribute value
    value: AttributeValue,

    /// When this value was last updated
    updated_at: Option<std::time::Instant>,
}

impl ProgrammerValue {
    fn update(&mut self, value: AttributeValue, updated_at: std::time::Instant) {
        self.value = value;
        self.updated_at = Some(updated_at);
    }

    pub fn value(&self) -> &AttributeValue {
        &self.value
    }

    pub fn updated_at(&self) -> Option<std::time::Instant> {
        self.updated_at
    }
}

impl Deref for ProgrammerValue {
    type Target = AttributeValue;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl From<AttributeValue> for ProgrammerValue {
    fn from(value: AttributeValue) -> Self {
        Self {
            value,
            updated_at: None,
        }
    }
}

/// Represents a cached entry for a physical control channel
/// This is used to determine which attribute value is currently
/// controlling a given physical channel.
#[derive(Debug, Clone)]
pub(crate) struct PhysicalControlCacheEntry {
    pub controlling_attribute: Attribute,
    pub last_updated: Option<std::time::Instant>,
}

impl PhysicalControlCacheEntry {
    pub fn new(controlling_attribute: Attribute) -> Self {
        Self {
            controlling_attribute,
            last_updated: None,
        }
    }

    pub fn should_output(&self, attribute: &Attribute) -> bool {
        &self.controlling_attribute == attribute
    }

    /// If the attribute is the controlling attribute, update the last_updated time.
    ///
    /// If the attribute is not the controlling attribute, check if the last_updated time
    /// is None or older than the given updated_at time and update the controlling attribute
    /// and last_updated time if so.
    pub fn update_from(
        &mut self,
        (attribute, cf): (&Attribute, &FixtureChannelFunction),
        updated_at: std::time::Instant,
    ) {
        // if the attribute is the controlling attribute,
        // update the last_updated time
        if &self.controlling_attribute == attribute {
            self.last_updated = Some(updated_at);
            return;
        }

        // otherwise, if the last_updated time is None
        // just update the controlling attribute and last_updated time
        let Some(lu) = self.last_updated.as_mut() else {
            self.controlling_attribute = *attribute;
            self.last_updated = Some(updated_at);
            return;
        };

        // if the last_updated time is older than the given updated_at time,
        // or if the last_updated time is the same as the given updated_at time
        // and the channel function is initial, update the controlling attribute and last_updated time
        if *lu < updated_at || (*lu == updated_at && cf.is_initial()) {
            self.controlling_attribute = *attribute;
            *lu = updated_at;
        }
    }
}

#[derive(Debug, Clone)]
pub struct FixtureState {
    /// The current values in the programmer for this fixture.
    programmer_values: HashMap<Attribute, ProgrammerValue>,

    /// Mapping from physical channel indnex to attribute,
    /// and the last time that attribute was updated.
    /// This is used to determine which attribute value is
    /// output for a given physical channel index.
    physical_control_cache: HashMap<usize, PhysicalControlCacheEntry>,

    /// The cached output values for this fixture, which are used to determine
    /// whether the output values have changed and need to be sent to the output thread.
    cached_output: BTreeMap<Attribute, AttributeValueCache>,

    /// The compositor for this fixture, which handles the
    /// composition of attribute values from different sources.
    compositor: AttributeValueCompositor,
}

impl FixtureState {
    pub fn compositor(&self) -> &AttributeValueCompositor {
        &self.compositor
    }

    pub fn cached_output_moved(self) -> BTreeMap<Attribute, AttributeValueCache> {
        self.cached_output
    }

    pub fn cached_output(&self) -> &BTreeMap<Attribute, AttributeValueCache> {
        &self.cached_output
    }

    pub fn cached_output_mut(&mut self) -> &mut BTreeMap<Attribute, AttributeValueCache> {
        &mut self.cached_output
    }

    pub(crate) fn home(&mut self, clear_sources: bool) -> Result<(), FixtureError> {
        if clear_sources {
            // remove every source except the programmer
            self.compositor.clear_sources();
        }

        for value in self.programmer_values.values_mut() {
            *value = AttributeValue::home().into();
        }

        Ok(())
    }

    pub(crate) fn push_value_source(&mut self, value_source: AttributeValueSource) {
        self.compositor.push_source(value_source);
    }

    pub(crate) fn remove_value_source(&mut self, value_source: AttributeValueSourceVariant) {
        self.compositor.remove_source(value_source);
    }

    pub fn programmer_values(&self) -> impl Iterator<Item = (Attribute, &AttributeValue)> {
        self.programmer_values
            .iter()
            .map(|(&attribute, value)| (attribute, &value.value))
    }

    pub fn get_programmer_value(
        &self,
        attribute: &Attribute,
    ) -> Result<&ProgrammerValue, FixtureError> {
        self.programmer_values
            .get(attribute)
            .ok_or_else(|| FixtureError::GdtfAttributeNotFound(*attribute))
    }

    /// Get all tagged pogrammer values for a given feature group.
    pub fn tagged_programmer_values(
        &self,
        selector: impl Into<AttributeSelector>,
    ) -> impl Iterator<Item = (Attribute, &AttributeValue)> {
        let selector = selector.into();

        self.programmer_values
            .iter()
            .filter(|(_, value)| !value.is_home())
            .filter(move |(attribute, _)| selector.should_include(attribute))
            .map(|(&attribute, value)| (attribute, &value.value))
    }

    pub(crate) fn set_programmer_values<V>(
        &mut self,
        fixture: &Fixture,
        values: impl IntoIterator<Item = (Attribute, V)>,
        issued_at: std::time::Instant,
    ) -> Result<(), FixtureError>
    where
        V: Into<AttributeValue>,
    {
        for (attribute, value) in values {
            _ = self
                .set_programmer_value(fixture, &attribute, value.into(), issued_at)
                .inspect_err(|err| {
                    log::warn!(
                        "Failed to set programmer values for attribute {}: {}",
                        attribute,
                        err
                    )
                });
        }

        Ok(())
    }

    pub(crate) fn set_programmer_value(
        &mut self,
        fixture: &Fixture,
        attribute: &Attribute,
        value: AttributeValue,
        issued_at: std::time::Instant,
    ) -> Result<(), FixtureError> {
        // find the channel function
        let channel_function = fixture
            .channel_function(attribute)
            .ok_or_else(|| FixtureError::GdtfAttributeNotFound(*attribute))?;

        // get the programmer value
        let programmer_value = self
            .programmer_values
            .get_mut(attribute)
            .ok_or_else(|| FixtureError::GdtfAttributeNotFound(*attribute))?;

        // assign it
        programmer_value.update(value.clone(), issued_at);

        // handle activation group logic
        if let Some(activation_group) = channel_function.activation_group.as_ref() {
            for (other_attribute, other_channel_function) in
                fixture
                    .channel_functions()
                    .filter(|(other_attribute, other_channel_function)| {
                        attribute != *other_attribute
                            && other_channel_function
                                .activation_group
                                .as_ref()
                                .is_some_and(|other_ag| other_ag == activation_group)
                    })
            {
                let other_value = self.programmer_values.entry(*other_attribute).or_default();

                if other_value.is_home() && !value.is_home() {
                    other_value.update(
                        AttributeValue::discrete(other_channel_function.unprojected_default()),
                        issued_at,
                    )
                } else if !other_value.is_home() && value.is_home() {
                    // set home value for function 0
                    other_value.update(AttributeValue::home(), issued_at);
                }
            }
        }

        // if we are homing the attribute, and the channel function is not
        // the initial channel function, we want to make sure, that we force
        // output the initial channel function, so that it will take control
        // over the physical channel again (See `PhysicalControlCacheEntry::update_from`).
        if let Some(initial_attr) = channel_function.get_other_initial()
            && value.is_home()
        {
            self.mark_for_force_output(&initial_attr);
        }

        Ok(())
    }

    fn mark_for_force_output(&mut self, attribute: &Attribute) {
        if let Some(cache) = self.cached_output.get_mut(attribute) {
            cache.force_update = true;
        }
    }

    pub(crate) fn physical_control_cache_entry(
        &self,
        physical_channel_ix: usize,
    ) -> Option<&PhysicalControlCacheEntry> {
        self.physical_control_cache.get(&physical_channel_ix)
    }

    pub(crate) fn physical_control_cache_entry_mut(
        &mut self,
        physical_channel_ix: usize,
    ) -> Option<&mut PhysicalControlCacheEntry> {
        self.physical_control_cache.get_mut(&physical_channel_ix)
    }
}

impl FixtureState {
    pub fn new(fixture: &Fixture) -> Self {
        let programmer_values: HashMap<Attribute, ProgrammerValue> = fixture
            .channel_functions()
            .map(|(attribute, _)| (*attribute, AttributeValue::home().into()))
            .collect();

        let cached_output = programmer_values
            .clone()
            .into_iter()
            .map(|(key, value)| {
                (
                    key,
                    AttributeValueCache::new_changed(CompositedAttributeValue {
                        value: value.value,
                        source: Some(AttributeValueSourceVariant::Programmer),
                    }),
                )
            })
            .collect();

        let physical_control_cache = fixture
            .channel_functions()
            .filter(|(_, cf)| cf.is_initial()) // use initial cf's as the physical control for the attribute
            .filter_map(|(&attribute, cf)| {
                cf.physical_channel_ix()
                    .map(|ix| (ix, PhysicalControlCacheEntry::new(attribute)))
            })
            .collect();

        Self {
            programmer_values,
            physical_control_cache,
            cached_output,
            compositor: AttributeValueCompositor::default(),
        }
    }
}
