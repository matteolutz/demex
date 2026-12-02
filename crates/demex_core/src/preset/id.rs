use serde::{Deserialize, Serialize};

use crate::{PresetPoolError, ValueOrRange, gdtf::FeatureGroup};

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq, Default)]
pub struct FixturePresetId {
    pub feature_group: FeatureGroup,
    pub preset_id: u32,
}

impl FixturePresetId {
    pub fn new(feature_group: FeatureGroup, preset_id: u32) -> Self {
        Self {
            feature_group,
            preset_id,
        }
    }
}

impl From<(FeatureGroup, u32)> for FixturePresetId {
    fn from((feature_group, preset_id): (FeatureGroup, u32)) -> Self {
        Self::new(feature_group, preset_id)
    }
}

impl PartialOrd for FixturePresetId {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for FixturePresetId {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let ord = self.feature_group.cmp(&other.feature_group);
        if ord == std::cmp::Ordering::Equal {
            self.preset_id.cmp(&other.preset_id)
        } else {
            ord
        }
    }
}

impl std::fmt::Display for FixturePresetId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.feature_group.name(), self.preset_id)
    }
}

impl Serialize for FixturePresetId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(&self)
    }
}

impl<'de> Deserialize<'de> for FixturePresetId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() != 2 {
            return Err(serde::de::Error::custom("Invalid FixturePresetId"));
        }
        let feature_group = parts[0]
            .parse()
            .map_err(|_| serde::de::Error::custom("Failed to deserialize feature group"))?;
        let preset_id = parts[1].parse().map_err(serde::de::Error::custom)?;
        Ok(Self {
            feature_group,
            preset_id,
        })
    }
}

pub(crate) trait PresetIdValueRangeExt {
    fn try_into_id_list(self) -> Result<Vec<FixturePresetId>, PresetPoolError>;
}

impl PresetIdValueRangeExt for ValueOrRange<FixturePresetId> {
    fn try_into_id_list(self) -> Result<Vec<FixturePresetId>, PresetPoolError> {
        match self {
            ValueOrRange::Single(value) => Ok(vec![value]),
            ValueOrRange::Thru(from, to) => {
                if from.feature_group != to.feature_group {
                    return Err(PresetPoolError::FeatureGroupMismatch(
                        from.feature_group,
                        to.feature_group,
                    ));
                }

                Ok((from.preset_id..=to.preset_id)
                    .map(|preset_id| FixturePresetId {
                        feature_group: from.feature_group,
                        preset_id,
                    })
                    .collect())
            }
        }
    }
}
