use std::collections::HashSet;

use cue::{Cue, CueIdx};
use itertools::Itertools;
use serde::{Deserialize, Serialize};

use crate::{
    PresetPool, PresetPoolError, fixture::FixturePath, implement_set_property, pool::PoolItem,
    sequence::cue::CueOut,
};

pub mod cue;
// pub mod runtime;

pub mod frontend;

#[derive(
    Debug,
    Copy,
    Clone,
    Serialize,
    Deserialize,
    Default,
    PartialEq,
    Eq,
    strum_macros::EnumString,
    strum_macros::Display,
)]
pub enum SequenceStopBehavior {
    #[default]
    ManualStop,

    Restart,

    AutoStop,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Sequence {
    pub(crate) id: u32,

    pub(crate) name: String,

    #[serde(default)]
    pub(crate) stop_behavior: SequenceStopBehavior,

    pub(crate) cues: Vec<Cue>,

    #[serde(default)]
    pub(crate) cue_out: CueOut,
}

impl Sequence {
    pub fn new(id: u32, name: String) -> Self {
        Self {
            id,
            name,
            cues: Vec::new(),
            stop_behavior: SequenceStopBehavior::default(),
            cue_out: CueOut::default(),
        }
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn stop_behavior(&self) -> SequenceStopBehavior {
        self.stop_behavior
    }

    pub fn stop_behavior_mut(&mut self) -> &mut SequenceStopBehavior {
        &mut self.stop_behavior
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn name_mut(&mut self) -> &mut String {
        &mut self.name
    }

    pub fn cue_out(&self) -> &CueOut {
        &self.cue_out
    }

    pub fn cue_out_mut(&mut self) -> &mut CueOut {
        &mut self.cue_out
    }

    pub fn add_cue(&mut self, cue: Cue) {
        self.cues.push(cue);
    }

    pub fn cues(&self) -> &Vec<Cue> {
        &self.cues
    }

    /// Get all CueIdx's between two given cues (`to` is inclusive)
    pub fn cues_between(&self, from: CueIdx, to: CueIdx) -> impl Iterator<Item = CueIdx> {
        self.find_cue_idx(from)
            .into_iter()
            .zip(self.find_cue_idx(to))
            .flat_map(|(from_idx, to_idx)| self.cues[from_idx..=to_idx].iter())
            .map(|cue| cue.cue_idx)
    }

    /// Get all CueIdx's from the given CueIdx up to the end
    pub fn cues_to_out(&self, from: CueIdx) -> impl Iterator<Item = CueIdx> {
        self.find_cue_idx(from)
            .into_iter()
            .flat_map(|from_idx| self.cues[from_idx..].iter())
            .map(|cue| cue.cue_idx)
    }

    pub fn next_cue_idx(&self) -> CueIdx {
        if let Some(last) = self.cues.last() {
            last.cue_idx().next_major()
        } else {
            (1, 0).into()
        }
    }

    pub fn cues_mut(&mut self) -> &mut Vec<Cue> {
        &mut self.cues
    }

    pub fn cue(&self, idx: usize) -> &Cue {
        &self.cues[idx]
    }

    pub fn find_cue(&self, cue_idx: CueIdx) -> Result<&Cue, PresetPoolError> {
        self.cues
            .iter()
            .find(|cue| cue.cue_idx() == cue_idx)
            .ok_or(PresetPoolError::CueNotFound(self.id, cue_idx))
    }

    pub fn find_cue_idx(&self, cue_idx: CueIdx) -> Result<usize, PresetPoolError> {
        self.cues
            .iter()
            .find_position(|cue| cue.cue_idx() == cue_idx)
            .map(|(pos, _)| pos)
            .ok_or(PresetPoolError::CueNotFound(self.id, cue_idx))
    }

    pub fn find_cue_mut(&mut self, cue_idx: CueIdx) -> Result<&mut Cue, PresetPoolError> {
        self.cues
            .iter_mut()
            .find(|cue| cue.cue_idx() == cue_idx)
            .ok_or(PresetPoolError::CueNotFound(self.id, cue_idx))
    }

    pub fn affected_fixtures(&self, preset_pool: &PresetPool) -> HashSet<FixturePath> {
        self.cues
            .iter()
            .flat_map(|c| c.affected_fixtures(preset_pool))
            .collect()
    }
}

#[derive(strum_macros::EnumString, strum_macros::Display)]
pub enum SequenceProperty {
    Name,
    StopBehavior,

    CueOutFade,
    CueOutFadingFunction,
}

implement_set_property! {
    for Sequence with SequenceProperty,

    Name => name as String,
    StopBehavior => stop_behavior as SequenceStopBehavior,

    CueOutFade => cue_out.fade as f32,
    CueOutFadingFunction => cue_out.fading_function as cue::CueFadingFunction
}

impl From<&Sequence> for PoolItem {
    fn from(value: &Sequence) -> Self {
        PoolItem {
            id: value.id,
            name: value.name.clone().into(),
            colors: None,
            flags: 0,
        }
    }
}
