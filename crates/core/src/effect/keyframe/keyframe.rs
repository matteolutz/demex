use std::collections::{HashMap, HashSet};

use itertools::Itertools;
use serde::{Deserialize, Serialize};

use crate::{
    ClampedValue, DiscreteAttributeValue, DiscreteFixtureAttributeValues, UpdateMode,
    fixture::{FixturePath, Patch},
    gdtf::Attribute,
    utils::ease::{ease_in_out_quad, ease_in_quad, ease_out_quad},
};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize, Default, strum::EnumIter)]
pub enum KeyframeCurve {
    #[default]
    Linear,

    Snap,
    EaseIn,
    EaseOut,
    EaseInOut,
}

impl KeyframeCurve {
    pub fn value(&self, t: f32) -> f32 {
        match self {
            Self::Linear => t.clamp(0.0, 1.0),
            Self::Snap => {
                if t >= 1.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Self::EaseIn => ease_in_quad(t.clamp(0.0, 1.0)),
            Self::EaseOut => ease_out_quad(t.clamp(0.0, 1.0)),
            Self::EaseInOut => ease_in_out_quad(t.clamp(0.0, 1.0)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KeyframeData {
    Selective(HashMap<FixturePath, HashMap<Attribute, ClampedValue>>),
    Global(HashMap<Attribute, ClampedValue>),
}

impl From<HashMap<FixturePath, HashMap<Attribute, ClampedValue>>> for KeyframeData {
    fn from(value: HashMap<FixturePath, HashMap<Attribute, ClampedValue>>) -> Self {
        Self::Selective(value)
    }
}

impl Default for KeyframeData {
    fn default() -> Self {
        Self::Global(HashMap::new())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Keyframe {
    pub(crate) starting_point: f32,

    pub(crate) data: KeyframeData,

    pub(crate) curve: KeyframeCurve,
}

impl Keyframe {
    pub fn new(starting_point: f32, data: impl Into<KeyframeData>, curve: KeyframeCurve) -> Self {
        Self {
            starting_point,
            data: data.into(),
            curve,
        }
    }

    pub fn from_data(
        starting_point: f32,
        data: DiscreteFixtureAttributeValues,
        curve: KeyframeCurve,
        patch: &Patch,
    ) -> Self {
        Self {
            starting_point,
            data: data
                .into_iter()
                .map(|(f_id, values)| {
                    let fixture = patch.fixture(&f_id).unwrap();

                    (
                        f_id,
                        values
                            .into_iter()
                            .map(|(channel, value)| {
                                (
                                    channel,
                                    value.to_clamped(fixture.channel_function(&channel).unwrap()),
                                )
                            })
                            .collect::<HashMap<_, _>>(),
                    )
                })
                .collect::<HashMap<_, _>>()
                .into(),
            curve,
        }
    }

    pub fn is_global(&self) -> bool {
        matches!(self.data, KeyframeData::Global(_))
    }

    pub fn make_global(&mut self) {
        match &self.data {
            KeyframeData::Selective(_) => {
                let attributes = self.attributes();
                self.data = KeyframeData::Global(
                    attributes
                        .into_iter()
                        .map(|attribute| {
                            let values = self.values_for_attribute(&attribute);
                            let avg: f32 = values.iter().map(|c| c.as_f32()).sum::<f32>()
                                / values.len() as f32;
                            (attribute, avg.into())
                        })
                        .collect(),
                );
            }
            KeyframeData::Global(_) => {}
        }
    }

    pub fn update(
        &mut self,
        patch: &Patch,
        values_to_update: DiscreteFixtureAttributeValues,
        update_mode: UpdateMode,
    ) -> usize {
        match &mut self.data {
            KeyframeData::Selective(data) => {
                let mut updated = 0;

                for (fixture_path, new_fixture_values) in values_to_update {
                    // if we already have a value for this fixture and we are not in override mode, skip
                    if data.contains_key(&fixture_path) && update_mode != UpdateMode::Override {
                        continue;
                    }

                    let Ok(fixture) = patch.fixture(&fixture_path) else {
                        continue;
                    };

                    // Insert or update
                    data.insert(
                        fixture_path,
                        new_fixture_values
                            .into_iter()
                            .filter_map(|(attribute, value)| {
                                let cf = fixture.channel_function(&attribute)?;
                                Some((attribute, value.to_clamped(cf)))
                            })
                            .collect(),
                    );

                    updated += 1;
                }

                updated
            }
            KeyframeData::Global(_) => 0,
        }
    }

    pub fn starting_point(&self) -> f32 {
        self.starting_point
    }

    pub fn set_starting_point(&mut self, starting_point: f32) {
        self.starting_point = starting_point;
    }

    pub fn curve(&self) -> KeyframeCurve {
        self.curve
    }

    pub fn curve_mut(&mut self) -> &mut KeyframeCurve {
        &mut self.curve
    }

    pub fn is_affected(&self, fixture_path: &FixturePath) -> bool {
        match &self.data {
            KeyframeData::Global(_) => true,
            KeyframeData::Selective(values) => values.contains_key(fixture_path),
        }
    }

    fn fixture_data(
        &self,
        fixture_path: &FixturePath,
    ) -> Option<&HashMap<Attribute, ClampedValue>> {
        match &self.data {
            KeyframeData::Selective(values) => values.get(fixture_path),
            KeyframeData::Global(values) => Some(values),
        }
    }

    pub fn affected_attributes_for_fixture(
        &self,
        fixture_path: &FixturePath,
    ) -> Option<Vec<Attribute>> {
        Some(self.fixture_data(fixture_path)?.keys().copied().collect())
    }

    pub fn values(&self) -> Option<DiscreteFixtureAttributeValues> {
        match &self.data {
            KeyframeData::Selective(values) => Some(
                values
                    .iter()
                    .map(|(&fpath, values)| {
                        (
                            fpath,
                            values
                                .iter()
                                .map(|(&attr, &value)| {
                                    (attr, DiscreteAttributeValue::discrete(value))
                                })
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            KeyframeData::Global(_) => None,
        }
    }

    pub fn value(
        &self,
        fixture_path: &FixturePath,
        attribute: &Attribute,
    ) -> Option<&ClampedValue> {
        self.fixture_data(fixture_path)?.get(attribute)
    }

    pub fn value_at(
        &self,
        fixture_path: &FixturePath,
        attribute: &Attribute,
        t: f32,
    ) -> Option<(&ClampedValue, f32)> {
        // t is in the range 0.0..=1.0
        let value = self.value(fixture_path, attribute)?;
        Some((value, self.curve.value(t)))
    }

    pub fn values_for_attribute(&self, attribute: &Attribute) -> Vec<ClampedValue> {
        match &self.data {
            KeyframeData::Global(values) => values
                .get(attribute)
                .map(|value| vec![*value])
                .unwrap_or_default(),
            KeyframeData::Selective(values) => values
                .iter()
                .filter_map(|(_, values)| values.get(attribute).copied())
                .dedup()
                .collect(),
        }
    }

    pub fn attributes(&self) -> HashSet<Attribute> {
        match &self.data {
            KeyframeData::Global(values) => values.keys().copied().collect(),
            KeyframeData::Selective(values) => values
                .iter()
                .flat_map(|(_, values)| values.keys().copied())
                .collect(),
        }
    }
}
