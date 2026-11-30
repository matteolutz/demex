use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{
    channel3::attribute::FixtureChannel3Attribute,
    fixture::{FixturePath, error::FixtureError},
    presets::PresetHandler,
    sequence::FadeFixtureChannelValue,
    state::fixture_state::FixtureState,
    updatables::{UpdatableHandler, executor::DemexExecutor},
};

use super::{
    channel3::channel_value::FixtureChannelValue3, timing::TimingHandler, updatables::StompSource,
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
pub enum FixtureChannelValuePriority {
    #[default]
    Ltp,
    SuperLtp,
    Htp,
}

impl FixtureChannelValuePriority {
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

impl PartialOrd for FixtureChannelValuePriority {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.priority_value().cmp(&other.priority_value()))
    }
}

impl Ord for FixtureChannelValuePriority {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.priority_value().cmp(&other.priority_value())
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FixtureChannelValueSourceVariant {
    Programmer,
    Executor { executor_id: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixtureChannelValueSource {
    variant: FixtureChannelValueSourceVariant,
    priority: FixtureChannelValuePriority,
}

impl FixtureChannelValueSource {
    pub fn programmer() -> Self {
        Self {
            variant: FixtureChannelValueSourceVariant::Programmer,
            priority: FixtureChannelValuePriority::programmer(),
        }
    }

    pub fn executor(executor: &DemexExecutor) -> Self {
        Self {
            variant: FixtureChannelValueSourceVariant::Executor {
                executor_id: executor.id(),
            },
            priority: executor.priority(),
        }
    }
}

impl FixtureChannelValueSource {
    fn is_stomped_by(
        &self,
        updatable_handler: &UpdatableHandler,
        stomp_source: &Option<StompSource>,
    ) -> Result<bool, FixtureError> {
        match self.variant {
            FixtureChannelValueSourceVariant::Programmer => {
                // TODO: should the programmer be stomp protected?
                // Maybe we should add a setting for this
                let programmer_stomp_protected = true;

                Ok(!programmer_stomp_protected)
            }
            FixtureChannelValueSourceVariant::Executor { executor_id } => {
                let executor = updatable_handler
                    .executor(executor_id)
                    .map_err(|err| FixtureError::UpdatableHandlerError(err.into()))?;

                Ok(!executor.stomp_protected()
                    && stomp_source.as_ref().is_some_and(
                        |s| !matches!(s, StompSource::Executor(id) if id == &executor_id),
                    ))
            }
        }
    }

    fn get_value_for<'a>(
        &'a self,
        fixture_path: &FixturePath,
        fixture_state: &'a FixtureState,
        attribute: &FixtureChannel3Attribute,

        updatable_handler: &UpdatableHandler,
        preset_handler: &PresetHandler,
        timing_handler: &TimingHandler,
    ) -> Result<FadeFixtureChannelValue, FixtureError> {
        match self.variant {
            FixtureChannelValueSourceVariant::Programmer => {
                let prog_value = fixture_state.get_programmer_value(attribute)?;
                Ok(FadeFixtureChannelValue::new_programmer(prog_value.clone()))
            }
            FixtureChannelValueSourceVariant::Executor { executor_id } => {
                let executor = updatable_handler
                    .executor(executor_id)
                    .map_err(|err| FixtureError::UpdatableHandlerError(err.into()))?;

                executor.attribute_value(fixture_path, attribute, preset_handler, timing_handler)
            }
        }
    }
}

impl FixtureChannelValueSource {
    pub fn to_short_string(&self) -> String {
        match self.variant {
            FixtureChannelValueSourceVariant::Programmer => "P".to_string(),
            FixtureChannelValueSourceVariant::Executor { executor_id } => executor_id.to_string(),
        }
    }
}

impl fmt::Display for FixtureChannelValueSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.variant {
            FixtureChannelValueSourceVariant::Programmer => write!(f, "Prg"),
            FixtureChannelValueSourceVariant::Executor {
                executor_id: runtime_id,
            } => write!(f, "Exe({})", runtime_id),
        }
    }
}

#[derive(Debug, Clone)]
pub struct FixtureChannelValueSourceList(Vec<FixtureChannelValueSource>);

impl Default for FixtureChannelValueSourceList {
    fn default() -> Self {
        Self(vec![FixtureChannelValueSource::programmer()])
    }
}

impl FixtureChannelValueSourceList {
    /// Clear the list of sources, leaving only the programmer source.
    pub fn clear(&mut self) {
        self.0.clear();
        self.0.push(FixtureChannelValueSource::programmer());
    }

    /// Push a new value source to the list, removing any existing source that has the same variant.
    /// The list is then reordered by priority.
    pub fn push(&mut self, value_source: FixtureChannelValueSource) {
        self.0
            .retain(|source| !source.variant.eq(&value_source.variant));
        self.0.push(value_source);
        self.reorder();
    }

    /// Remove a value source from the list by its variant.
    pub fn remove(&mut self, value_source_variant: FixtureChannelValueSourceVariant) {
        self.0
            .retain(|source| !source.variant.eq(&value_source_variant));
    }

    fn reorder(&mut self) {
        self.0.sort_by_key(|source| source.priority);
    }
}

impl FixtureChannelValueSourceList {
    pub fn compose_value(
        &self,
        fixture_path: &FixturePath,
        fixture_state: &FixtureState,
        attribute: &FixtureChannel3Attribute,
        updatable_handler: &UpdatableHandler,
        preset_handler: &PresetHandler,
        timing_handler: &TimingHandler,
    ) -> Result<FixtureChannelValue3, FixtureError> {
        let last_stomp_source = updatable_handler.last_stomp_source();

        let mut value = FixtureChannelValue3::home();

        for source in self.0.iter() {
            let source_value = if source.is_stomped_by(updatable_handler, &last_stomp_source)? {
                FadeFixtureChannelValue::home_ltp()
            } else {
                source.get_value_for(
                    fixture_path,
                    fixture_state,
                    attribute,
                    updatable_handler,
                    preset_handler,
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
                FixtureChannelValue3::home()
            };

            let (source_value, source_value_alpha) = source_value.into();
            value = base_value.mix(source_value, source_value_alpha);
        }

        Ok(value)
    }
}
