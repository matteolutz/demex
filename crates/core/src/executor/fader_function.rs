use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::gdtf::FeatureType;

#[derive(
    Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Default, strum::EnumString, strum::Display,
)]
pub enum ExecutorFaderFunction {
    #[default]
    Intensity,
    Speed,
    FadeAll,
    FadeFeatures(BTreeSet<FeatureType>),
}
