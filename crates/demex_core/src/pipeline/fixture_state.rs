use std::collections::HashMap;

use crate::{
    AttributeValue, PresetPool,
    fixture::{Fixture, FixtureError},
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

#[derive(Debug, Clone)]
pub struct FixtureState {
    programmer_values: HashMap<Attribute, AttributeValue>,

    compositor: AttributeValueCompositor,
    cached_output: HashMap<Attribute, AttributeValueCache>,
}

impl FixtureState {
    pub fn compositor(&self) -> &AttributeValueCompositor {
        &self.compositor
    }

    pub fn cached_output_moved(self) -> HashMap<Attribute, AttributeValueCache> {
        self.cached_output
    }

    pub fn cached_output(&self) -> &HashMap<Attribute, AttributeValueCache> {
        &self.cached_output
    }

    pub fn cached_output_mut(&mut self) -> &mut HashMap<Attribute, AttributeValueCache> {
        &mut self.cached_output
    }

    pub fn home(&mut self, clear_sources: bool) -> Result<(), FixtureError> {
        if clear_sources {
            // remove every source except the programmer
            self.compositor.clear_sources();
        }

        for value in self.programmer_values.values_mut() {
            *value = AttributeValue::home();
        }

        Ok(())
    }

    pub fn push_value_source(&mut self, value_source: AttributeValueSource) {
        self.compositor.push_source(value_source);
    }

    pub fn remove_value_source(&mut self, value_source: AttributeValueSourceVariant) {
        self.compositor.remove_source(value_source);
    }

    pub fn get_programmer_value(
        &self,
        attribute: &Attribute,
    ) -> Result<&AttributeValue, FixtureError> {
        self.programmer_values
            .get(attribute)
            .ok_or_else(|| FixtureError::GdtfAttributeNotFound(*attribute))
    }

    pub fn set_programmer_values<V>(
        &mut self,
        fixture: &Fixture,
        values: impl IntoIterator<Item = (Attribute, V)>,
    ) -> Result<(), FixtureError>
    where
        V: Into<AttributeValue>,
    {
        for (attribute, value) in values {
            self.set_programmer_value(fixture, &attribute, value.into())?;
        }

        Ok(())
    }

    pub fn set_programmer_value(
        &mut self,
        fixture: &Fixture,
        attribute: &Attribute,
        value: AttributeValue,
    ) -> Result<(), FixtureError> {
        // find the channel function
        let channel_function = fixture
            .channel_function(attribute)
            .ok_or(FixtureError::GdtfAttributeNotFound(*attribute))?;

        // get the programmer value
        let programmer_value = self
            .programmer_values
            .get_mut(attribute)
            .ok_or_else(|| FixtureError::GdtfAttributeNotFound(*attribute))?;

        // assign it
        *programmer_value = value.clone();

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
                    *other_value =
                        AttributeValue::discrete(other_channel_function.unprojected_default())
                } else if !other_value.is_home() && value.is_home() {
                    // set home value for function 0
                    *other_value = AttributeValue::home();
                }
            }
        }

        Ok(())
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
            .map(|(&attribute, value)| (attribute, value))
    }
}

impl FixtureState {
    pub fn new(fixture: &Fixture) -> Self {
        let programmer_values: HashMap<Attribute, AttributeValue> = fixture
            .channel_functions()
            .map(|(attribute, _)| (*attribute, AttributeValue::home()))
            .collect();

        let cached_output = programmer_values
            .clone()
            .into_iter()
            .map(|(key, value)| {
                (
                    key,
                    AttributeValueCache::new_changed(CompositedAttributeValue {
                        value,
                        source_idx: Some(0),
                    }),
                )
            })
            .collect();

        Self {
            programmer_values,
            cached_output,
            compositor: AttributeValueCompositor::default(),
        }
    }
}
