use serde::{Deserialize, Serialize};

use crate::{channel3::clamped_value::ClampedValue, fixture::FixtureChannelFunction};

#[derive(Debug, Serialize, Deserialize, Copy, Clone, Default)]
pub enum FixtureChannelDiscreteValue {
    #[default]
    Home,

    Discrete {
        value: ClampedValue,
    },

    DiscreteSet {
        set_idx: u32,
    },
}

impl FixtureChannelDiscreteValue {
    pub fn discrete(value: impl Into<ClampedValue>) -> Self {
        Self::Discrete {
            value: value.into(),
        }
    }

    pub fn discrete_set(channel_set: &str, channel_function: &FixtureChannelFunction) -> Self {
        let set_idx = channel_function.get_set_idx(channel_set);
        set_idx
            .map(|set_idx| Self::DiscreteSet {
                set_idx: set_idx as u32,
            })
            .unwrap_or(Self::Home)
    }
}

impl FixtureChannelDiscreteValue {
    pub fn mix(self, other: Self, mix: f32, cf: &FixtureChannelFunction) -> Self {
        if self == other {
            return self;
        }

        let value = self.to_clamped(cf);
        let other_value = other.to_clamped(cf);

        let mixed_value = ((value.as_f32() * (1.0 - mix)) + (other_value.as_f32() * mix)).into();

        Self::Discrete { value: mixed_value }
    }
}

impl PartialEq for FixtureChannelDiscreteValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Home, Self::Home) => true,
            (Self::Discrete { value: l_value }, Self::Discrete { value: r_value }) => {
                l_value == r_value
            }
            (
                Self::DiscreteSet {
                    set_idx: l_channel_set,
                },
                Self::DiscreteSet {
                    set_idx: r_channel_set,
                },
            ) => l_channel_set == r_channel_set,
            _ => false,
        }
    }
}

impl Eq for FixtureChannelDiscreteValue {}

impl FixtureChannelDiscreteValue {
    pub fn is_home(&self) -> bool {
        matches!(self, Self::Home)
    }

    pub fn to_clamped(&self, channel_function: &FixtureChannelFunction) -> ClampedValue {
        match self {
            &Self::Discrete { value } => value,
            &Self::DiscreteSet { set_idx } => channel_function.unproject(
                channel_function
                    .set_by_idx(set_idx as usize)
                    .unwrap_or_else(|| channel_function.default()),
            ),
            Self::Home => channel_function.unprojected_default(),
        }
    }

    pub fn to_projected(
        &self,
        channel_function: &FixtureChannelFunction,
        mult: f32,
    ) -> ClampedValue {
        let val = self.to_clamped(channel_function) * mult;
        channel_function.project(val)
    }
}

impl FixtureChannelDiscreteValue {
    pub fn to_string(&self) -> String {
        match self {
            Self::Home => "Home".to_owned(),
            Self::DiscreteSet { set_idx } => {
                format!("set_idx = {}", set_idx)
            }
            Self::Discrete { value } => format!("{:.1}%", value.as_f32() * 100.0),
        }
    }
}
