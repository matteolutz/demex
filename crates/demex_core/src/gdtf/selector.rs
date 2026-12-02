use serde::{Deserialize, Serialize};

use crate::gdtf::{Attribute, FeatureGroup, FeatureType};

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub enum AttributeSelector {
    #[default]
    All,

    Features(Vec<FeatureType>),
    FeatureGroup(FeatureGroup),
}

impl From<FeatureGroup> for AttributeSelector {
    fn from(value: FeatureGroup) -> Self {
        Self::FeatureGroup(value)
    }
}

impl AttributeSelector {
    pub fn should_include(&self, attribute: &Attribute) -> bool {
        match self {
            Self::All => true,
            Self::Features(features) => attribute
                .feature_type()
                .is_some_and(|ft| features.contains(&ft)),
            &Self::FeatureGroup(feature_group) => {
                feature_group == FeatureGroup::All
                    || attribute
                        .feature_type()
                        .is_some_and(|ft| ft.feature_group() == feature_group)
            }
        }
    }
}
