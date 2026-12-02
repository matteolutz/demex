use std::{
    collections::{HashMap, HashSet},
    time,
};

use serde::{Deserialize, Serialize};

use crate::{
    AttributeValue, AttributeValuePresetState, FixtureAttributeValues, PresetPool, PresetPoolError,
    UpdateMode,
    fixture::{Fixture, FixturePath},
    gdtf::Attribute,
    implement_set_property,
    preset::FixturePresetId,
    selection::FixtureSelection,
    timing::TimingHandler,
    utils::ease::{ease_in_out_quad, ease_in_quad, ease_out_quad},
};

mod cue_out;
pub use cue_out::CueOut;

#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Default,
    strum_macros::EnumString,
    strum_macros::Display,
    strum_macros::EnumIter,
)]
pub enum CueFadingFunction {
    #[default]
    Linear,

    EaseInQuad,
    EaseOutQuad,
    EaseInOutQuad,
}

impl CueFadingFunction {
    pub fn apply(&self, x: f32) -> f32 {
        match self {
            Self::Linear => x,
            Self::EaseInQuad => ease_in_quad(x),
            Self::EaseOutQuad => ease_out_quad(x),
            Self::EaseInOutQuad => ease_in_out_quad(x),
        }
    }
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    Serialize,
    Deserialize,
    Default,
    strum_macros::EnumString,
    strum_macros::Display,
    strum_macros::EnumIter,
)]
pub enum CueTrigger {
    /// Cue is triggered manually
    #[default]
    Manual,

    /// Cue is automatically triggered, after previous cue finished
    /// all of it's fading and delays
    Follow,

    /// Cue is automatically triggered, after a certain time. The time begins with the start of the previous cue
    Time(f32),
}

impl CueTrigger {
    pub fn to_pretty_string(&self) -> String {
        match self {
            Self::Manual => "Manual".to_string(),
            Self::Follow => "Follow".to_string(),
            Self::Time(time) => format!("{:.2}s", time),
        }
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, Default)]
pub enum CueTimingOriginDirection {
    #[default]
    LowToHigh,
    HighToLow,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CueTiming {
    /// Offset (in seconds), that is applied between the fade in and down
    /// of each fixture
    offset: f32,

    /// Oirgin, where the offset is applied
    direction: CueTimingOriginDirection,
}

impl CueTiming {
    pub fn offset(&self) -> f32 {
        self.offset
    }

    pub fn origin(&self) -> CueTimingOriginDirection {
        self.direction
    }

    pub fn total_offset(&self, num_offsets: usize) -> f32 {
        let offset = match self.direction {
            CueTimingOriginDirection::LowToHigh | CueTimingOriginDirection::HighToLow => {
                self.offset * (num_offsets as f32 - 1.0)
            }
        };

        f32::max(offset, 0.0)
    }

    pub fn offset_for_fixture(&self, fixture_offset_idx: usize, num_fixtures: usize) -> f32 {
        match self.direction {
            CueTimingOriginDirection::LowToHigh => self.offset * fixture_offset_idx as f32,
            CueTimingOriginDirection::HighToLow => {
                self.offset * (num_fixtures as f32 - 1.0 - fixture_offset_idx as f32)
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CueBuilderEntry {
    pub group_id: Option<u32>,
    pub preset_feature_group_id: Option<u32>,
    pub preset_id: Option<FixturePresetId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CueDataMode {
    /// Default mode, where the data is stored as a map of fixture paths to maps of
    /// attribute names to values
    Default(FixtureAttributeValues),

    /// Builder mode (like MA 3 recipes), where the data is stored as a list of entries
    /// that are used to build the data. Each entry has a group_id or a preset_id.
    Builder(Vec<CueBuilderEntry>),
}

impl Default for CueDataMode {
    fn default() -> Self {
        Self::Default(HashMap::new())
    }
}

#[derive(
    Debug, Copy, Clone, Serialize, Deserialize, Default, Hash, PartialEq, Eq, PartialOrd, Ord,
)]
pub struct CueIdx(u16, u16);

impl CueIdx {
    pub fn major(&self) -> u16 {
        self.0
    }

    pub fn minor(&self) -> u16 {
        self.1
    }

    pub fn next_major(&self) -> Self {
        Self(self.major() + 1, 0)
    }
}

impl std::fmt::Display for CueIdx {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}", self.0, self.1)
    }
}

impl From<u32> for CueIdx {
    fn from(value: u32) -> Self {
        let major = (value >> 16) as u16;
        let minor = (value & 0xFFFF) as u16;

        Self(major, minor)
    }
}

impl From<(u16, u16)> for CueIdx {
    fn from((major, minor): (u16, u16)) -> Self {
        Self(major, minor)
    }
}

impl From<CueIdx> for u32 {
    fn from(value: CueIdx) -> Self {
        ((value.major() as u32) << 16) | value.minor() as u32
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Cue {
    pub(crate) cue_idx: CueIdx,

    #[serde(default)]
    pub(crate) name: String,

    pub(crate) data: CueDataMode,

    pub(crate) selection: FixtureSelection,

    /// Time, to fade into the cue
    pub(crate) in_fade: f32,

    /// Delay, before the cue starts fading in
    pub(crate) in_delay: f32,

    /// When (as a percentage of the in_fade time), snapping of values, that are not
    /// being faded, are changed.
    pub(crate) snap_percent: f32,

    #[serde(default)]
    pub(crate) block: bool,

    #[serde(default)]
    pub(crate) timing: CueTiming,

    pub(crate) trigger: CueTrigger,

    #[serde(default)]
    pub(crate) fading_function: CueFadingFunction,

    /// If the true, this cue will also move all channels except the intensity parameters of all fixtures
    /// in the next cue, that are not active in the current cue.
    #[serde(default)]
    pub(crate) move_in_black: bool,
}

impl Cue {
    pub fn new_default_builder(cue_idx: CueIdx) -> Self {
        Self {
            cue_idx,
            name: format!("Cue {}", cue_idx),

            data: CueDataMode::Builder(Vec::new()),
            // Unused
            selection: FixtureSelection::default(),

            in_fade: 0.0,
            in_delay: 0.0,
            snap_percent: 0.0,
            block: false,
            timing: CueTiming::default(),
            trigger: CueTrigger::Manual,
            fading_function: CueFadingFunction::default(),
            move_in_black: false,
        }
    }

    pub fn new(
        cue_idx: CueIdx,
        data: FixtureAttributeValues,
        selection: FixtureSelection,
        in_fade: f32,
        in_delay: f32,
        snap_percent: f32,
        timing: CueTiming,
        trigger: CueTrigger,
    ) -> Self {
        Self {
            cue_idx,
            name: format!("Cue {}", cue_idx),

            data: CueDataMode::Default(data),
            selection,

            in_fade,
            in_delay,
            snap_percent,
            block: false,
            timing,
            trigger,
            fading_function: Default::default(),
            move_in_black: false,
        }
    }

    pub fn cue_idx(&self) -> CueIdx {
        self.cue_idx
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn name_mut(&mut self) -> &mut String {
        &mut self.name
    }

    pub fn data(&self) -> &CueDataMode {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut CueDataMode {
        &mut self.data
    }

    pub fn in_fade(&self) -> f32 {
        self.in_fade
    }

    pub fn in_fade_mut(&mut self) -> &mut f32 {
        &mut self.in_fade
    }

    pub fn in_delay(&self) -> f32 {
        self.in_delay
    }

    pub fn in_delay_mut(&mut self) -> &mut f32 {
        &mut self.in_delay
    }

    pub fn snap_percent(&self) -> f32 {
        self.snap_percent
    }

    pub fn snap_percent_mut(&mut self) -> &mut f32 {
        &mut self.snap_percent
    }

    pub fn block(&self) -> bool {
        self.block
    }

    pub fn block_mut(&mut self) -> &mut bool {
        &mut self.block
    }

    pub fn timing(&self) -> &CueTiming {
        &self.timing
    }

    pub fn timing_mut(&mut self) -> &mut CueTiming {
        &mut self.timing
    }

    pub fn trigger(&self) -> &CueTrigger {
        &self.trigger
    }

    pub fn trigger_mut(&mut self) -> &mut CueTrigger {
        &mut self.trigger
    }

    pub fn fading_function(&self) -> &CueFadingFunction {
        &self.fading_function
    }

    pub fn fading_function_mut(&mut self) -> &mut CueFadingFunction {
        &mut self.fading_function
    }

    pub fn move_in_black(&self) -> bool {
        self.move_in_black
    }

    pub fn move_in_black_mut(&mut self) -> &mut bool {
        &mut self.move_in_black
    }

    pub fn total_offset(&self, preset_pool: &PresetPool) -> f32 {
        self.timing
            .total_offset(self.selection(preset_pool).num_offsets())
    }

    pub fn offset_for_fixture(&self, fixture_path: &FixturePath, preset_pool: &PresetPool) -> f32 {
        self.timing.offset_for_fixture(
            // TOOD: is .unwrap_or(0) the right thing to do?
            self.selection(preset_pool)
                .offset_idx(fixture_path)
                .unwrap_or(0),
            self.selection(preset_pool).num_offsets(),
        )
    }

    pub fn values(&self) -> &FixtureAttributeValues {
        match &self.data {
            CueDataMode::Default(data) => data,
            CueDataMode::Builder(_) => todo!(),
        }
    }

    pub fn values_for_fixture(
        &self,
        fixture: &Fixture,
        _preset_pool: &PresetPool,
        _timing_handler: &TimingHandler,
        cue_started: Option<time::Instant>,
    ) -> Option<impl Iterator<Item = (Attribute, AttributeValue)>> {
        match &self.data {
            CueDataMode::Default(data) => data.get(&fixture.path).map(move |values| {
                values.iter().map(move |(&attribute, value)| {
                    (attribute, value.clone().with_started(cue_started))
                })
            }),
            CueDataMode::Builder(_entries) => {
                todo!()
                //                 for entry in entries {
                //                     // if it's an empty entry, skip it
                //                     if entry.group_id.is_none() || entry.preset_id.is_none() {
                //                         continue;
                //                     }
                //
                //                     let group = preset_pool.get_group(entry.group_id.unwrap());
                //                     if let Ok(group) = group {
                //                         // if the group doesn't have the fixture, skip it
                //                         if !group.fixture_selection().has_fixture(&fixture.path) {
                //                             continue;
                //                         }
                //
                //                         let preset_state = cue_started.map(|cue_started| {
                //                             AttributeValuePresetState::new(
                //                                 cue_started,
                //                                 group.fixture_selection().clone(),
                //                             )
                //                         });
                //
                //                         let preset = preset_pool.get_preset(entry.preset_id.unwrap());
                //                         if let Ok(preset) = preset {
                //                             return preset
                //                                 .values(fixture, preset_pool, timing_handler, preset_state.as_ref())
                //                                 .into_iter()
                //                                 .map(|(channel_name, value)| {
                //                                     CueFixtureChannelValue::new(value, channel_name, false)
                //                                 })
                //                                 .collect::<Vec<_>>();
                //                         }
                //                     }
                //                 }
                //
                //                 vec![]
            }
        }
    }

    pub fn attribute_value_for_fixture(
        &self,
        fixture: &Fixture,
        attribute: &Attribute,
        preset_pool: &PresetPool,
        timing_handler: &TimingHandler,
        cue_started: Option<time::Instant>,
    ) -> Option<AttributeValue> {
        match &self.data {
            CueDataMode::Default(data) => data
                .get(&fixture.path)
                .and_then(|values| values.get(attribute))
                .map(|v| v.clone().with_started(cue_started)),
            CueDataMode::Builder(entries) => {
                for entry in entries {
                    // if it's an empty entry, skip it
                    if entry.group_id.is_none() || entry.preset_id.is_none() {
                        continue;
                    }

                    let group = preset_pool.get_group(entry.group_id.unwrap());
                    if let Ok(group) = group {
                        // if the group doesn't have the fixture, skip it
                        if !group.fixture_selection().has_fixture(&fixture.path) {
                            continue;
                        }

                        let preset_state = cue_started.map(|cue_started| {
                            AttributeValuePresetState::new(
                                cue_started,
                                group.fixture_selection().clone(),
                            )
                        });

                        let preset = preset_pool.get_preset(entry.preset_id.unwrap());
                        if let Ok(preset) = preset {
                            return preset.value(
                                fixture,
                                attribute,
                                timing_handler,
                                preset_state.as_ref(),
                            );
                        }
                    }
                }

                None
            }
        }
    }

    pub fn update(
        &mut self,
        sequence_id: u32,
        new_data: FixtureAttributeValues,
        new_selection: &FixtureSelection,
        update_mode: UpdateMode,
    ) -> Result<usize, PresetPoolError> {
        match &mut self.data {
            CueDataMode::Default(data) => {
                self.selection.extend_from(new_selection);

                let mut updated = 0;

                for (fixture_path, new_fixture_values) in new_data {
                    // if we already have a value for this fixture and we are not in override mode, skip
                    if data.contains_key(&fixture_path) && update_mode != UpdateMode::Override {
                        continue;
                    }

                    // Insert or update
                    data.insert(fixture_path, new_fixture_values);

                    updated += 1;
                }

                Ok(updated)
            }
            _ => Err(PresetPoolError::CantUpdateNonDefaultCue(
                sequence_id,
                self.cue_idx,
            )),
        }
    }

    pub fn in_time(&self, preset_pool: &PresetPool) -> f32 {
        self.in_delay + self.in_fade + self.total_offset(preset_pool)
    }

    pub fn selection(&self, preset_pool: &PresetPool) -> FixtureSelection {
        match self.data {
            CueDataMode::Default(_) => self.selection.clone(),
            CueDataMode::Builder(ref entries) => {
                let mut selection = FixtureSelection::default();

                for entry in entries {
                    if let Some(group_id) = entry.group_id {
                        if let Ok(group) = preset_pool.get_group(group_id) {
                            selection.extend_from(group.fixture_selection());
                        }
                    }
                }

                selection
            }
        }
    }

    pub fn affected_fixtures(&self, preset_pool: &PresetPool) -> HashSet<FixturePath> {
        self.selection(preset_pool)
            .fixtures()
            .iter()
            .copied()
            .collect()
    }
}

#[derive(strum_macros::EnumString, strum_macros::Display)]
pub enum CueProperty {
    Name,

    InFade,
    InDelay,
    SnapPercent,

    Block,
    Trigger,
    FadingFunction,
    MoveInBlack,
}

implement_set_property! {
    for Cue with CueProperty,

    Name => name as String,
    InFade => in_fade as f32,
    InDelay => in_delay as f32,
    SnapPercent => snap_percent as f32,

    Block => block as bool,
    Trigger => trigger as CueTrigger,
    FadingFunction => fading_function as CueFadingFunction,
    MoveInBlack => move_in_black as bool
}
