use std::{collections::HashMap, f32};

use serde::{Deserialize, Serialize};

use crate::{
    AttributeValue, AttributeValuePresetState, DiscreteFixtureAttributeValues, Phase, PoolItem,
    PoolType, PresetPoolError, Speed, UpdateCtx, UpdateMode,
    color::color_space::RgbValue,
    effect::{Keyframe, KeyframeCurve, KeyframeEffect, KeyframeEffectRuntime},
    event::DemexEvent,
    fixture::{Fixture, FixturePath, Patch},
    gdtf::Attribute,
    implement_set_property,
    preset::FixturePresetId,
    timing::TimingHandler,
};

pub(crate) const MAX_DISPLAY_COLORS: usize = 5;

#[derive(Debug, PartialEq, Eq)]
pub enum FixturePresetTarget {
    AllSelected,
    SomeSelected,
    None,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum FixturePresetData {
    Default {
        data: DiscreteFixtureAttributeValues,
    },
    KeyframeEffect {
        runtime: KeyframeEffectRuntime,
    },
}

impl Default for FixturePresetData {
    fn default() -> Self {
        Self::Default {
            data: HashMap::new(),
        }
    }
}

impl FixturePresetData {
    pub fn is_effect(&self) -> bool {
        matches!(self, Self::KeyframeEffect { .. })
    }
}

/// 12-bit RGB color (4bit per channel)
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct FixturePresetDisplayColor(u16);

impl FixturePresetDisplayColor {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        let r_4 = ((r >> 4) & 0xF) as u16;
        let g_4 = ((g >> 4) & 0xF) as u16;
        let b_4 = ((b >> 4) & 0xF) as u16;
        Self((r_4 << 8) | (g_4 << 4) | b_4)
    }

    pub fn from_rgb_value(value: RgbValue) -> Self {
        Self::new(
            (value.r * 255.0) as u8,
            (value.g * 255.0) as u8,
            (value.b * 255.0) as u8,
        )
    }

    pub fn r(self) -> u8 {
        let r_4 = ((self.0 >> 8) & 0xF) as u8;
        r_4 << 4
    }

    pub fn g(self) -> u8 {
        let g_4 = ((self.0 >> 4) & 0xF) as u8;
        g_4 << 4
    }

    pub fn b(self) -> u8 {
        let b_4 = (self.0 & 0xF) as u8;
        b_4 << 4
    }

    pub fn rgb(self) -> [u8; 3] {
        [self.r(), self.g(), self.b()]
    }

    pub fn rgb_f(self) -> [f32; 3] {
        [
            self.r() as f32 / 255.0,
            self.g() as f32 / 255.0,
            self.b() as f32 / 255.0,
        ]
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FixturePreset {
    id: FixturePresetId,

    name: String,

    #[serde(default)]
    display_colors: Vec<FixturePresetDisplayColor>,

    #[serde(default)]
    fade_up: f32,

    data: FixturePresetData,
}

impl FixturePreset {
    pub fn new(
        id: FixturePresetId,
        name: Option<String>,
        data: FixturePresetData,
        mut display_colors: Vec<FixturePresetDisplayColor>,
    ) -> Result<Self, PresetPoolError> {
        let name = name.unwrap_or(format!("Preset {}", id));

        display_colors.dedup();

        Ok(Self {
            id,
            name,
            data,
            display_colors,
            fade_up: 0.0,
        })
    }

    pub fn is_effect(&self) -> bool {
        self.data.is_effect()
    }

    pub fn data(&self) -> &FixturePresetData {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut FixturePresetData {
        &mut self.data
    }

    pub fn stored_attributes(&self, fixture_path: &FixturePath) -> Vec<Attribute> {
        match &self.data {
            FixturePresetData::Default { data } => data
                .get(fixture_path)
                .map(|values| values.keys().cloned().collect())
                .unwrap_or_default(),
            FixturePresetData::KeyframeEffect { runtime } => runtime
                .effect()
                .affected_attributes_for_fixture(fixture_path),
        }
    }

    pub fn get_target(&self, selected_fixtures: &[FixturePath]) -> FixturePresetTarget {
        match &self.data {
            FixturePresetData::Default { data } => {
                let mutual = data
                    .keys()
                    .filter(|k| selected_fixtures.contains(k))
                    .collect::<Vec<_>>();

                if mutual.is_empty() {
                    FixturePresetTarget::None
                } else if mutual.len() == selected_fixtures.len() {
                    FixturePresetTarget::AllSelected
                } else {
                    FixturePresetTarget::SomeSelected
                }
            }
            FixturePresetData::KeyframeEffect { runtime } => {
                let affected_fixtures = selected_fixtures
                    .iter()
                    .filter(|f_path| runtime.effect().is_affected(f_path))
                    .count();

                if affected_fixtures == 0 {
                    FixturePresetTarget::None
                } else if affected_fixtures == selected_fixtures.len() {
                    FixturePresetTarget::AllSelected
                } else {
                    FixturePresetTarget::SomeSelected
                }
            }
        }
    }

    pub fn id(&self) -> FixturePresetId {
        self.id
    }

    pub fn move_to(&mut self, id: FixturePresetId) {
        self.id = id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn name_mut(&mut self) -> &mut String {
        &mut self.name
    }

    pub fn display_colors(&self) -> impl Iterator<Item = FixturePresetDisplayColor> {
        self.display_colors.iter().copied()
    }

    pub fn value(
        &self,
        fixture: &Fixture,
        attribute: &Attribute,
        timing_handler: &TimingHandler,
        state: Option<&AttributeValuePresetState>,
    ) -> Option<AttributeValue> {
        let started_delta = state
            .and_then(|state| state.started())
            .map(|started| started.elapsed().as_secs_f32())
            .unwrap_or(0.0);

        let _fade = if self.fade_up > 0.0 {
            (started_delta / self.fade_up).clamp(0.0, 1.0)
        } else {
            1.0
        };

        let val = match &self.data {
            FixturePresetData::Default { data } => data
                .get(&fixture.path)
                .and_then(|values| values.get(attribute).cloned())
                .map(AttributeValue::Discrete),
            FixturePresetData::KeyframeEffect { runtime } => {
                let fixture_offset = state
                    .and_then(|state| state.selection().offset(&fixture.path))
                    .unwrap_or_default();

                if let Some(started) = state.and_then(|s| s.started()) {
                    runtime.get_attribute_value_with_started(
                        &fixture.path,
                        attribute,
                        fixture_offset,
                        timing_handler,
                        started,
                    )
                } else {
                    None
                }
            }
        };

        // val.map(|val| ((val as f32 / 255.0) * fade * 255.0) as u8)
        val
    }

    pub fn record_next(
        &mut self,
        ctx: &mut UpdateCtx,
        data: DiscreteFixtureAttributeValues,
        patch: &Patch,
    ) -> Result<(), PresetPoolError> {
        match &mut self.data {
            FixturePresetData::KeyframeEffect { runtime } => {
                runtime.effect_mut().layers_mut()[0].add_keyframe(Keyframe::from_data(
                    0.0,
                    data,
                    KeyframeCurve::default(),
                    patch,
                ));

                ctx.emit(DemexEvent::PoolItemFlagsUpdated(
                    PoolType::Preset(self.id.feature_group),
                    self.id.preset_id,
                ));

                Ok(())
            }
            FixturePresetData::Default { data: preset_data } => {
                let mut effect = KeyframeEffect::from_data(preset_data.clone(), patch);
                effect.layers_mut()[0].add_keyframe(Keyframe::from_data(
                    0.0,
                    data,
                    KeyframeCurve::default(),
                    patch,
                ));

                let effect_runtime =
                    KeyframeEffectRuntime::new(effect, Speed::default(), Phase::default());

                self.data = FixturePresetData::KeyframeEffect {
                    runtime: effect_runtime,
                };

                ctx.emit(DemexEvent::PoolItemFlagsUpdated(
                    PoolType::Preset(self.id.feature_group),
                    self.id.preset_id,
                ));

                Ok(())
            }
        }
    }

    pub fn update(
        &mut self,
        patch: &Patch,
        values_to_update: DiscreteFixtureAttributeValues,
        update_mode: UpdateMode,
        keyframe_idx: Option<usize>,
    ) -> Result<usize, PresetPoolError> {
        match &mut self.data {
            FixturePresetData::Default { data } => {
                if keyframe_idx.is_some() {
                    return Err(PresetPoolError::PresetNotAnEffect(self.id));
                }

                let mut updated = 0;

                for (fixture_id, new_fixture_values) in values_to_update {
                    // if we already have a value for this fixture and we are not in override mode, skip
                    if data.contains_key(&fixture_id) && update_mode != UpdateMode::Override {
                        continue;
                    }

                    // Insert or update
                    data.insert(fixture_id, new_fixture_values);

                    updated += 1;
                }

                Ok(updated)
            }
            FixturePresetData::KeyframeEffect { runtime } => {
                let Some(keyframe_idx) = keyframe_idx else {
                    return Err(PresetPoolError::PresetIsEffect(self.id));
                };

                let keyframe = runtime.effect_mut().layers_mut()[0]
                    .keyframes_mut()
                    .get_mut(keyframe_idx)
                    .ok_or(PresetPoolError::PresetKeyframeNotFound(
                        self.id,
                        keyframe_idx,
                    ))?;

                Ok(keyframe.update(patch, values_to_update, update_mode))
            }
        }
    }

    pub(crate) fn make_global(&mut self) -> Result<(), PresetPoolError> {
        match &mut self.data {
            FixturePresetData::KeyframeEffect { runtime } => {
                runtime.effect_mut().make_global();
                Ok(())
            }
            _ => Err(PresetPoolError::PresetNotAnEffect(self.id)),
        }
    }

    pub fn keyframe_values(
        &self,
        keyframe_idx: usize,
    ) -> Result<DiscreteFixtureAttributeValues, PresetPoolError> {
        match &self.data {
            FixturePresetData::KeyframeEffect { runtime } => {
                let keyframe = runtime.effect().layers()[0]
                    .keyframes()
                    .get(keyframe_idx)
                    .ok_or(PresetPoolError::PresetKeyframeNotFound(
                        self.id,
                        keyframe_idx,
                    ))?;

                keyframe
                    .values()
                    .ok_or(PresetPoolError::PresetKeyframeNotRecallable(
                        self.id,
                        keyframe_idx,
                    ))
            }
            _ => Err(PresetPoolError::PresetNotAnEffect(self.id)),
        }
    }
}

#[derive(strum_macros::EnumString, strum_macros::Display)]
pub enum FixturePresetProperty {
    Name,
}

implement_set_property! {
    for FixturePreset with FixturePresetProperty,

    Name => name as String
}

#[repr(u32)]
pub enum FixturePresetFlags {
    KeyframeEffect = 0x1 << 1,
}

impl From<&FixturePreset> for PoolItem {
    fn from(value: &FixturePreset) -> Self {
        let mut flags = 0;

        match value.data {
            FixturePresetData::KeyframeEffect { .. } => {
                flags |= FixturePresetFlags::KeyframeEffect as u32
            }
            _ => {}
        };

        PoolItem {
            id: value.id.preset_id,
            name: value.name.clone().into(),
            colors: (!value.display_colors.is_empty()).then(|| {
                value
                    .display_colors
                    .iter()
                    .map(|color| color.rgb_f())
                    .collect()
            }),
            flags: flags,
        }
    }
}
