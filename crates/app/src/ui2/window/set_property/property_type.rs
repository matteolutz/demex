use std::ops::RangeInclusive;

use demex_core::{
    preset::{FixturePresetProperty, GroupProperty},
    sequence::{SequenceProperty, cue::CueProperty},
};

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TimeUnit {
    Seconds,
}

impl TimeUnit {
    pub fn get_suffix(&self) -> &str {
        match self {
            Self::Seconds => "s",
        }
    }
}

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum NumberInputMode {
    #[default]
    None,
    Integer {
        allow_negative: bool,
    },
    Float {
        allow_negative: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum SetPropertyWindowPropertyType {
    String,

    Integer {
        range: Option<RangeInclusive<u32>>,
    },
    Float {
        range: Option<RangeInclusive<f32>>,
    },
    Percentage,

    RelativeTime {
        unit: TimeUnit,
        allow_negative: bool,
    },
}

impl SetPropertyWindowPropertyType {
    pub fn string() -> Self {
        Self::String
    }

    pub fn integer() -> Self {
        Self::Integer { range: None }
    }

    pub fn integer_with_range(range: impl Into<RangeInclusive<u32>>) -> Self {
        Self::Integer {
            range: Some(range.into()),
        }
    }

    pub fn float() -> Self {
        Self::Float { range: None }
    }

    pub fn float_with_range(range: impl Into<RangeInclusive<f32>>) -> Self {
        Self::Float {
            range: Some(range.into()),
        }
    }

    pub fn relative_time(unit: TimeUnit, allow_negative: bool) -> Self {
        Self::RelativeTime {
            unit,
            allow_negative,
        }
    }

    pub fn relative_positive_seconds() -> Self {
        Self::RelativeTime {
            unit: TimeUnit::Seconds,
            allow_negative: false,
        }
    }

    pub fn number_input_mode(&self) -> NumberInputMode {
        match self {
            Self::Integer { .. } => NumberInputMode::Integer {
                allow_negative: true,
            },
            Self::Float { .. } => NumberInputMode::Float {
                allow_negative: true,
            },
            &Self::RelativeTime { allow_negative, .. } => NumberInputMode::Float { allow_negative },
            Self::Percentage => NumberInputMode::Float {
                allow_negative: false,
            },
            Self::String => NumberInputMode::None,
        }
    }
}

impl SetPropertyWindowPropertyType {
    pub fn format_value(&self, value: &str) -> String {
        match self {
            Self::Float { .. } | Self::Integer { .. } | Self::String => value.to_string(),
            Self::Percentage => format!("{}%", value),
            Self::RelativeTime {
                unit,
                allow_negative: _,
            } => format!("{}{}", value, unit.get_suffix()),
        }
    }

    pub fn get_validator(self) -> Box<dyn Fn(&str, &mut gpui_kit::App) -> bool + 'static> {
        match self {
            Self::String => Box::new(|_, _| true),
            Self::Float { range } => Box::new(move |value, _| {
                let Some(value) = value.parse::<f32>().ok() else {
                    return false;
                };

                if let Some(range) = &range {
                    return range.contains(&value);
                }

                true
            }),
            Self::Integer { range } => Box::new(move |value, _| {
                let Some(value) = value.parse::<u32>().ok() else {
                    return false;
                };

                if let Some(range) = &range {
                    return range.contains(&value);
                }

                true
            }),
            Self::Percentage => Box::new(move |value, _| {
                let Some(value) = value.parse::<f32>().ok() else {
                    return false;
                };

                (0.0..=100.0).contains(&value)
            }),
            Self::RelativeTime {
                unit: _,
                allow_negative,
            } => Box::new(move |value, _| {
                let Some(value) = value.parse::<f32>().ok() else {
                    return false;
                };

                allow_negative || (!allow_negative && value >= 0.0)
            }),
        }
    }
}

pub trait PropertyKeyTypeExt: std::fmt::Display {
    fn property_type(&self) -> SetPropertyWindowPropertyType;
}

impl PropertyKeyTypeExt for CueProperty {
    fn property_type(&self) -> SetPropertyWindowPropertyType {
        match self {
            CueProperty::Name => SetPropertyWindowPropertyType::String,
            CueProperty::InFade | CueProperty::InDelay => {
                SetPropertyWindowPropertyType::relative_positive_seconds()
            }
            CueProperty::SnapPercent => SetPropertyWindowPropertyType::Percentage,

            // Not quite implemented
            CueProperty::Block => SetPropertyWindowPropertyType::String,
            CueProperty::Trigger => SetPropertyWindowPropertyType::String,
            CueProperty::FadingFunction => SetPropertyWindowPropertyType::String,
            CueProperty::MoveInBlack => SetPropertyWindowPropertyType::String,
        }
    }
}

impl PropertyKeyTypeExt for SequenceProperty {
    fn property_type(&self) -> SetPropertyWindowPropertyType {
        match self {
            SequenceProperty::Name => SetPropertyWindowPropertyType::String,
            SequenceProperty::CueOutFade => {
                SetPropertyWindowPropertyType::relative_positive_seconds()
            }

            // not quite implemented
            SequenceProperty::StopBehavior => SetPropertyWindowPropertyType::String,
            SequenceProperty::CueOutFadingFunction => SetPropertyWindowPropertyType::String,
        }
    }
}

impl PropertyKeyTypeExt for FixturePresetProperty {
    fn property_type(&self) -> SetPropertyWindowPropertyType {
        match self {
            FixturePresetProperty::Name => SetPropertyWindowPropertyType::String,
        }
    }
}

impl PropertyKeyTypeExt for GroupProperty {
    fn property_type(&self) -> SetPropertyWindowPropertyType {
        match self {
            GroupProperty::Name => SetPropertyWindowPropertyType::String,
        }
    }
}
