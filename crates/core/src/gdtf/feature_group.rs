use std::str::FromStr;

use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;

use super::feature_type::FeatureType;

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Hash,
    Default,
    PartialOrd,
    Ord,
    strum_macros::EnumIter,
    Serialize,
    Deserialize,
)]
pub enum FeatureGroup {
    #[default]
    Dimmer,

    Position,
    Gobo,
    Color,
    Beam,
    Focus,
    Control,
    Shapers,
    Video,

    All,
}

impl FeatureGroup {
    pub fn features(&self) -> impl Iterator<Item = FeatureType> + '_ {
        FeatureType::iter().filter(|feature| feature.feature_group() == *self)
    }

    pub fn iter_without_all() -> impl Iterator<Item = Self> {
        Self::iter().filter(|fg| *fg != FeatureGroup::All)
    }
}

impl FromStr for FeatureGroup {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Dimmer" => Ok(Self::Dimmer),
            "Position" => Ok(Self::Position),
            "Gobo" => Ok(Self::Gobo),
            "Color" => Ok(Self::Color),
            "Beam" => Ok(Self::Beam),
            "Focus" => Ok(Self::Focus),
            "Control" => Ok(Self::Control),
            "Shapers" => Ok(Self::Shapers),
            "Video" => Ok(Self::Video),
            "All" => Ok(Self::All),
            _ => Err(()),
        }
    }
}

impl TryFrom<u32> for FeatureGroup {
    type Error = ();

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Dimmer),
            1 => Ok(Self::Position),
            2 => Ok(Self::Gobo),
            3 => Ok(Self::Color),
            4 => Ok(Self::Beam),
            5 => Ok(Self::Focus),
            6 => Ok(Self::Control),
            7 => Ok(Self::Shapers),
            8 => Ok(Self::Video),
            99 => Ok(Self::All),
            _ => Err(()),
        }
    }
}

impl From<FeatureGroup> for u32 {
    fn from(value: FeatureGroup) -> Self {
        match value {
            FeatureGroup::Dimmer => 0,
            FeatureGroup::Position => 1,
            FeatureGroup::Gobo => 2,
            FeatureGroup::Color => 3,
            FeatureGroup::Beam => 4,
            FeatureGroup::Focus => 5,
            FeatureGroup::Control => 6,
            FeatureGroup::Shapers => 7,
            FeatureGroup::Video => 8,
            FeatureGroup::All => 99,
        }
    }
}

impl FeatureGroup {
    pub fn name(&self) -> &str {
        match self {
            Self::Dimmer => "Dimmer",
            Self::Position => "Position",
            Self::Gobo => "Gobo",
            Self::Color => "Color",
            Self::Beam => "Beam",
            Self::Focus => "Focus",
            Self::Control => "Control",
            Self::Shapers => "Shapers",
            Self::Video => "Video",
            Self::All => "All",
        }
    }

    pub fn default_feature(&self) -> FeatureType {
        match self {
            Self::Dimmer => FeatureType::Dimmer,
            Self::Position => FeatureType::PanTilt,
            Self::Gobo => FeatureType::Gobo,
            Self::Color => FeatureType::Rgb,
            Self::Beam => FeatureType::Beam,
            Self::Focus => FeatureType::Focus,
            Self::Control => FeatureType::Control,
            Self::Shapers => FeatureType::Shapers,
            Self::Video => FeatureType::Video,
            // TODO: should we change this??
            Self::All => FeatureType::Dimmer,
        }
    }
}

impl std::fmt::Display for FeatureGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}
