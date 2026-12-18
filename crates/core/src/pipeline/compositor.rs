use std::{fmt, ops::Deref};

use serde::{Deserialize, Serialize};

use crate::{
    AttributeValue, ExecutorPool, FadedAttributeValue, PresetPool,
    executor::{Executor, StompSource},
    fixture::{Fixture, FixtureChannelFunction, FixtureError},
    gdtf::Attribute,
    pipeline::fixture_state::FixtureState,
    timing::TimingHandler,
};

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Default,
    strum_macros::EnumString,
    strum_macros::Display,
)]
pub enum AttributeValuePriority {
    #[default]
    Ltp,
    SuperLtp,
    Htp,
}

impl AttributeValuePriority {
    pub fn priority_value(&self) -> u8 {
        match self {
            Self::SuperLtp => 1,
            Self::Ltp => 0,
            Self::Htp => 0,
        }
    }

    pub fn programmer() -> Self {
        Self::Ltp
    }

    pub fn is_htp(&self) -> bool {
        matches!(self, Self::Htp)
    }

    pub fn is_ltp(&self) -> bool {
        matches!(self, Self::Ltp | Self::SuperLtp)
    }
}

impl PartialOrd for AttributeValuePriority {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.priority_value().cmp(&other.priority_value()))
    }
}

impl Ord for AttributeValuePriority {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.priority_value().cmp(&other.priority_value())
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttributeValueSourceVariant {
    Programmer,
    Executor { executor_id: u32 },

    Highlight,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttributeValueSource {
    variant: AttributeValueSourceVariant,
    priority: AttributeValuePriority,
}

impl AttributeValueSource {
    pub fn programmer() -> Self {
        Self {
            variant: AttributeValueSourceVariant::Programmer,
            priority: AttributeValuePriority::programmer(),
        }
    }

    pub fn highlight() -> Self {
        Self {
            variant: AttributeValueSourceVariant::Highlight,
            priority: AttributeValuePriority::SuperLtp,
        }
    }

    pub fn executor(executor: &Executor) -> Self {
        Self {
            variant: AttributeValueSourceVariant::Executor {
                executor_id: executor.id(),
            },
            priority: executor.priority(),
        }
    }
}

impl AttributeValueSource {
    fn is_stomped_by(
        &self,
        updatable_handler: &ExecutorPool,
        stomp_source: &Option<StompSource>,
    ) -> Result<bool, FixtureError> {
        match self.variant {
            AttributeValueSourceVariant::Programmer => {
                // TODO: should the programmer be stomp protected?
                // Maybe we should add a setting for this
                let programmer_stomp_protected = true;

                Ok(!programmer_stomp_protected)
            }
            AttributeValueSourceVariant::Highlight => Ok(false),
            AttributeValueSourceVariant::Executor { executor_id } => {
                let executor = updatable_handler
                    .executor(executor_id)
                    .map_err(|err| FixtureError::ExecutorPoolError(err.into()))?;

                Ok(!executor.stomp_protected()
                    && stomp_source.as_ref().is_some_and(
                        |s| !matches!(s, StompSource::Executor(id) if id == &executor_id),
                    ))
            }
        }
    }

    fn get_value_for<'a>(
        &'a self,
        fixture: &Fixture,
        fixture_state: &'a FixtureState,
        (attribute, cf): (&Attribute, &FixtureChannelFunction),

        updatable_handler: &ExecutorPool,
        preset_pool: &PresetPool,
        timing_handler: &TimingHandler,
    ) -> Result<FadedAttributeValue, FixtureError> {
        match self.variant {
            AttributeValueSourceVariant::Programmer => {
                let prog_value = fixture_state.get_programmer_value(attribute)?;
                Ok(FadedAttributeValue::new(prog_value.value().clone(), 1.0))
            }
            AttributeValueSourceVariant::Highlight => cf
                .highlight()
                .map(|hl| FadedAttributeValue::new(AttributeValue::discrete(hl), 1.0))
                .ok_or(FixtureError::NoChannelValueSourceFound),
            AttributeValueSourceVariant::Executor { executor_id } => {
                let executor = updatable_handler
                    .executor(executor_id)
                    .map_err(|err| FixtureError::ExecutorPoolError(err.into()))?;

                executor.attribute_value(&fixture.path, attribute, preset_pool, timing_handler)
            }
        }
    }
}

impl AttributeValueSource {
    pub fn to_short_string(&self) -> String {
        match self.variant {
            AttributeValueSourceVariant::Programmer => "P".to_string(),
            AttributeValueSourceVariant::Highlight => "H".to_string(),
            AttributeValueSourceVariant::Executor { executor_id } => executor_id.to_string(),
        }
    }
}

impl fmt::Display for AttributeValueSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.variant {
            AttributeValueSourceVariant::Programmer => write!(f, "Prg"),
            AttributeValueSourceVariant::Highlight => write!(f, "Hlt"),
            AttributeValueSourceVariant::Executor {
                executor_id: runtime_id,
            } => write!(f, "Exe({})", runtime_id),
        }
    }
}

/// Result of composing an attribute value from multiple sources,
/// including the final (mixed) value and index of the
/// maximum priority source that contributed to the final value (if any).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CompositedAttributeValue {
    /// The final (mixed) value after composing all sources.
    pub value: AttributeValue,

    /// The index of the maximum priority source
    /// that contributed to the final value.
    pub source: Option<AttributeValueSourceVariant>,
}

impl Deref for CompositedAttributeValue {
    type Target = AttributeValue;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

#[derive(Debug, Clone)]
pub struct AttributeValueCompositor(Vec<AttributeValueSource>);

impl Default for AttributeValueCompositor {
    fn default() -> Self {
        Self(vec![AttributeValueSource::programmer()])
    }
}

impl AttributeValueCompositor {
    /// Clear the list of sources, leaving only the programmer source.
    pub fn clear_sources(&mut self) {
        self.0.clear();
        self.0.push(AttributeValueSource::programmer());
    }

    /// Push a new value source to the list, removing any existing source that has the same variant.
    /// The list is then reordered by priority.
    pub fn push_source(&mut self, value_source: AttributeValueSource) {
        self.0
            .retain(|source| !source.variant.eq(&value_source.variant));
        self.0.push(value_source);
        self.reorder_sources();
    }

    /// Remove a value source from the list by its variant.
    pub fn remove_source(&mut self, value_source_variant: AttributeValueSourceVariant) {
        self.0
            .retain(|source| !source.variant.eq(&value_source_variant));
    }

    fn reorder_sources(&mut self) {
        self.0.sort_by_key(|source| source.priority);
    }
}

impl AttributeValueCompositor {
    pub fn compose_value(
        &self,
        fixture: &Fixture,
        fixture_state: &FixtureState,
        (attribute, cf): (&Attribute, &FixtureChannelFunction),
        updatable_handler: &ExecutorPool,
        preset_pool: &PresetPool,
        timing_handler: &TimingHandler,
    ) -> Result<CompositedAttributeValue, FixtureError> {
        let last_stomp_source = updatable_handler.last_stomp_source();

        let mut value = AttributeValue::home();
        let mut source_variant = None;

        for source in self.0.iter() {
            let source_value = if source.is_stomped_by(updatable_handler, &last_stomp_source)? {
                FadedAttributeValue::home_ltp()
            } else {
                source.get_value_for(
                    fixture,
                    fixture_state,
                    (attribute, cf),
                    updatable_handler,
                    preset_pool,
                    timing_handler,
                )?
            };

            // ignore any home values
            if source_value.value().is_home() {
                continue;
            }

            // the value we want to mix from
            // for HTP priorities, we always want to mix from the current value, even if it's home
            // for LTP priorities, we want to mix from home
            let base_value = if source.priority.is_htp() {
                value
            } else {
                AttributeValue::home()
            };

            value = base_value.mix(source_value.value, source_value.alpha);
            source_variant = Some(source.variant);
        }

        Ok(CompositedAttributeValue {
            value,
            source: source_variant,
        })
    }
}
