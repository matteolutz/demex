use std::{collections::HashMap, time};

use serde::{Deserialize, Serialize};

use crate::{
    ClampedValue, PresetPool,
    color::color_space::{RgbColorSpace, RgbValue},
    fixture::{Fixture, FixtureChannelFunction, FixturePath},
    gdtf::Attribute,
    preset::FixturePresetId,
    selection::FixtureSelection,
    timing::TimingHandler,
};

pub type DiscreteFixtureAttributeValues =
    HashMap<FixturePath, HashMap<Attribute, DiscreteAttributeValue>>;

pub type FixtureAttributeValues = HashMap<FixturePath, HashMap<Attribute, AttributeValue>>;

#[derive(Debug, Serialize, Deserialize, Copy, Clone, Default)]
pub enum DiscreteAttributeValue {
    #[default]
    Home,

    Discrete {
        value: ClampedValue,
    },

    DiscreteSet {
        set_idx: u32,
    },
}

impl DiscreteAttributeValue {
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

impl DiscreteAttributeValue {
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

impl PartialEq for DiscreteAttributeValue {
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

impl Eq for DiscreteAttributeValue {}

impl DiscreteAttributeValue {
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

impl DiscreteAttributeValue {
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AttributeValuePresetState {
    #[serde(default, skip_deserializing, skip_serializing)]
    started: Option<time::Instant>,

    with_selection: FixtureSelection,
}

impl AttributeValuePresetState {
    pub fn new(started: time::Instant, with_selection: FixtureSelection) -> Self {
        Self {
            started: Some(started),
            with_selection,
        }
    }

    pub fn now(selection: FixtureSelection) -> Self {
        Self {
            started: Some(time::Instant::now()),
            with_selection: selection,
        }
    }

    pub fn started(&self) -> Option<time::Instant> {
        self.started
    }

    pub fn with_started(mut self, started: Option<time::Instant>) -> Self {
        self.started = started;
        self
    }

    pub fn selection(&self) -> &FixtureSelection {
        &self.with_selection
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum AttributeValue {
    Discrete(DiscreteAttributeValue),

    Preset {
        id: FixturePresetId,

        #[serde(default, skip_serializing_if = "Option::is_none")]
        state: Option<AttributeValuePresetState>,
    },

    Mix {
        a: Box<Self>,
        b: Box<Self>,
        mix: f32,
    },
}

impl From<DiscreteAttributeValue> for AttributeValue {
    fn from(value: DiscreteAttributeValue) -> Self {
        Self::Discrete(value)
    }
}

impl Default for AttributeValue {
    fn default() -> Self {
        Self::Discrete(DiscreteAttributeValue::default())
    }
}

impl PartialEq for AttributeValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Discrete(l), Self::Discrete(r)) => l == r,

            (
                Self::Preset {
                    id: l_id,
                    state: l_state,
                },
                Self::Preset {
                    id: r_id,
                    state: r_state,
                },
            ) => l_id == r_id && l_state == r_state,

            (
                Self::Mix {
                    a: a_a,
                    b: a_b,
                    mix: a_mix,
                },
                Self::Mix {
                    a: b_a,
                    b: b_b,
                    mix: b_mix,
                },
            ) => (a_mix - b_mix).abs() < f32::EPSILON && a_a == b_a && a_b == b_b,

            _ => false,
        }
    }
}

impl Eq for AttributeValue {}

impl AttributeValue {
    pub fn home() -> Self {
        Self::Discrete(DiscreteAttributeValue::Home)
    }

    pub fn is_home(&self) -> bool {
        matches!(self, Self::Discrete(DiscreteAttributeValue::Home))
    }

    pub fn discrete(value: impl Into<ClampedValue>) -> Self {
        Self::Discrete(DiscreteAttributeValue::Discrete {
            value: value.into(),
        })
    }

    pub fn discrete_set(channel_set: &String, fixture: &Fixture, attribute: &Attribute) -> Self {
        if let Some(cf) = fixture.channel_function(attribute) {
            Self::Discrete(DiscreteAttributeValue::discrete_set(channel_set, cf))
        } else {
            Self::home()
        }
    }

    pub fn preset(preset_id: FixturePresetId, state: Option<AttributeValuePresetState>) -> Self {
        Self::Preset {
            id: preset_id,
            state,
        }
    }

    pub fn mix(self, other: Self, mix: f32) -> Self {
        if self == other {
            return self;
        }

        if mix <= 0.0 {
            return self;
        }

        if mix >= 1.0 {
            return other;
        }

        Self::Mix {
            a: Box::new(self),
            b: Box::new(other),
            mix,
        }
    }

    pub fn has_effect(&self, preset_pool: &PresetPool) -> bool {
        match self {
            Self::Preset { id, .. } => preset_pool
                .get_preset(*id)
                .is_ok_and(|preset| preset.is_effect()),
            Self::Mix { a, b, .. } => a.has_effect(preset_pool) || b.has_effect(preset_pool),
            _ => false,
        }
    }

    pub fn with_started(self, started: Option<time::Instant>) -> Self {
        match self {
            Self::Discrete(_) => self,
            Self::Preset { id, state } => Self::Preset {
                id,
                state: state.map(|state| state.with_started(started)),
            },
            Self::Mix { a, b, mix } => Self::Mix {
                a: Box::new(a.with_started(started.clone())),
                b: Box::new(b.with_started(started)),
                mix,
            },
        }
    }

    pub fn try_as_discrete(&self) -> Option<&DiscreteAttributeValue> {
        match self {
            Self::Discrete(discrete) => Some(discrete),
            _ => None,
        }
    }

    pub fn to_discrete(
        &self,
        fixture: &Fixture,
        attribute: &Attribute,
        preset_pool: &PresetPool,
        timing_handler: &TimingHandler,
    ) -> DiscreteAttributeValue {
        match self {
            &Self::Discrete(discrete) => discrete,
            Self::Preset { id, state } => preset_pool
                .get_preset_value_for_fixture(
                    *id,
                    fixture,
                    attribute,
                    timing_handler,
                    state.as_ref(),
                )
                .unwrap_or_default()
                .to_discrete(fixture, attribute, preset_pool, timing_handler),
            Self::Mix { a, b, mix } => {
                let channel_function = fixture
                    .channel_function(attribute)
                    .expect("Fixture should have channel function for this attribute");

                let a = a.to_discrete(fixture, attribute, preset_pool, timing_handler);
                let b = b.to_discrete(fixture, attribute, preset_pool, timing_handler);
                a.mix(b, *mix, channel_function)
            }
        }
    }

    pub fn get_as_display(
        &self,
        fixture: &Fixture,
        attribute: &Attribute,
        preset_pool: &PresetPool,
        timing_handler: &TimingHandler,
    ) -> ClampedValue {
        match self {
            Self::Discrete(discrete) => {
                if let Some(cf) = fixture.channel_function(attribute) {
                    discrete.to_clamped(cf)
                } else {
                    0.0.into()
                }
            }
            Self::Mix { a, b, mix } => {
                let a_val = a.get_as_display(fixture, attribute, preset_pool, timing_handler);
                let b_val = b.get_as_display(fixture, attribute, preset_pool, timing_handler);

                ((a_val.as_f32() * (1.0 - mix)) + (b_val.as_f32() * mix)).into()
            }
            Self::Preset { id, state } => preset_pool
                .get_preset_value_for_fixture(
                    *id,
                    fixture,
                    attribute,
                    timing_handler,
                    state.as_ref(),
                )
                .unwrap_or_default()
                .get_as_display(fixture, attribute, preset_pool, timing_handler),
        }
    }
}

impl AttributeValue {
    pub fn to_opaque_string(&self) -> String {
        match self {
            Self::Preset { id: preset_id, .. } => {
                format!("Preset {}", preset_id)
            }
            Self::Discrete(discrete) => discrete.to_string(),
            Self::Mix { a, b, mix } => {
                if *mix == 0.0 {
                    a.to_opaque_string()
                } else if *mix == 1.0 {
                    b.to_opaque_string()
                } else {
                    format!(
                        "{} * {:.2} + {} * {:.2}",
                        a.to_opaque_string(),
                        1.0 - mix,
                        b.to_opaque_string(),
                        mix
                    )
                }
            }
        }
    }

    pub fn to_string(&self, preset_pool: &PresetPool) -> String {
        match self {
            Self::Preset { id: preset_id, .. } => {
                if let Ok(preset) = preset_pool.get_preset(*preset_id) {
                    preset.name().to_owned()
                } else {
                    format!("Preset {} (deleted)", preset_id)
                }
            }
            Self::Discrete(discrete) => discrete.to_string(),
            Self::Mix { a, b, mix } => {
                if *mix == 0.0 {
                    a.to_string(preset_pool)
                } else if *mix == 1.0 {
                    b.to_string(preset_pool)
                } else {
                    format!(
                        "{} * {:.2} + {} * {:.2}",
                        a.to_string(preset_pool),
                        1.0 - mix,
                        b.to_string(preset_pool),
                        mix
                    )
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct FadedAttributeValue {
    pub(crate) value: AttributeValue,
    pub(crate) alpha: f32,
}

impl PartialEq for FadedAttributeValue {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value && (self.alpha - other.alpha).abs() < f32::EPSILON
    }
}

impl Eq for FadedAttributeValue {}

impl FadedAttributeValue {
    pub fn new(value: AttributeValue, alpha: f32) -> Self {
        Self { value, alpha }
    }

    pub fn new_programmer(value: AttributeValue) -> Self {
        Self::new(value, 1.0)
    }

    pub fn home_ltp() -> Self {
        FadedAttributeValue::new(AttributeValue::home(), 1.0)
    }

    pub fn value(&self) -> &AttributeValue {
        &self.value
    }

    pub fn alpha(&self) -> f32 {
        self.alpha
    }

    pub fn set_alpha(&mut self, alpha: f32) {
        self.alpha = alpha;
    }

    pub fn multiply(mut self, fade: f32) -> Self {
        self.alpha *= fade;
        self
    }
}

pub trait DiscreteFixtureAttributeValuesExt {
    fn get_rgb_color(&self, fixture: &Fixture, color_space: RgbColorSpace) -> Option<RgbValue>;
}

impl DiscreteFixtureAttributeValuesExt for DiscreteFixtureAttributeValues {
    fn get_rgb_color(&self, fixture: &Fixture, color_space: RgbColorSpace) -> Option<RgbValue> {
        let values = self.get(&fixture.path)?;

        let clamped_value = |attribute: &Attribute| {
            values
                .get(attribute)
                .zip(fixture.channel_function(attribute))
                .map(|(value, cf)| value.to_clamped(cf))
        };

        if let (Some(r), Some(g), Some(b)) = (
            clamped_value(&Attribute::ColorAddR),
            clamped_value(&Attribute::ColorAddG),
            clamped_value(&Attribute::ColorAddB),
        ) {
            return Some(RgbValue::new(
                r.as_f32(),
                g.as_f32(),
                b.as_f32(),
                color_space,
            ));
        }

        None
    }
}
