use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;

use crate::{
    HomeableObject, Object, ObjectType, PoolItemDescriptor, gdtf::FeatureGroup,
    preset::FixturePresetId,
};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PoolType {
    Executor,
    Preset(FeatureGroup),
    Sequence,
    SequenceCue(u32),
    Group,
    Macro,
}

impl Default for PoolType {
    fn default() -> Self {
        PoolType::Preset(FeatureGroup::default())
    }
}

impl PoolType {
    pub fn all() -> Vec<PoolType> {
        [Self::Executor, Self::Sequence, Self::Group, Self::Macro]
            .into_iter()
            .chain(FeatureGroup::iter().map(Self::Preset))
            .collect()
    }

    pub fn get_object(&self, id: u32) -> Object {
        match self {
            Self::Macro => Object::Macro(id),
            Self::Executor => HomeableObject::Executor(id).into(),
            Self::Group => HomeableObject::Group(id).into(),
            &Self::Preset(feature_group) => Object::Preset(FixturePresetId::new(feature_group, id)),
            Self::Sequence => Object::Sequence(id),
            &Self::SequenceCue(seq_id) => Object::SequenceCue(seq_id, id.into()),
        }
    }

    pub fn into_descriptor(self, id: u32) -> PoolItemDescriptor {
        PoolItemDescriptor {
            pool_type: self,
            id,
        }
    }
}

impl From<PoolType> for ObjectType {
    fn from(value: PoolType) -> Self {
        match value {
            PoolType::Executor => ObjectType::Executor,
            PoolType::Preset(_) => ObjectType::Preset,
            PoolType::Sequence => ObjectType::Sequence,
            PoolType::SequenceCue(_) => ObjectType::SequenceCue,
            PoolType::Group => ObjectType::Group,
            PoolType::Macro => ObjectType::Macro,
        }
    }
}
