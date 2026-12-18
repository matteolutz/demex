use crate::{
    ActionRunError, FixtureSelectorError, fixture::FixtureError, gdtf::FeatureGroup,
    preset::FixturePresetId, sequence::cue::CueIdx,
};

#[derive(Debug)]
pub enum PresetPoolError {
    PresetAlreadyExists(u32),
    PresetCannotRecordNextKeyframe(FixturePresetId),
    PresetKeyframeNotFound(FixturePresetId, usize),
    PresetKeyframeNotRecallable(FixturePresetId, usize),
    FeaturePresetAlreadyExists(FixturePresetId),
    PresetNotFound(u32),
    PresetNotAnEffect(FixturePresetId),
    PresetIsEffect(FixturePresetId),
    FeaturePresetNotFound(FixturePresetId),
    FeatureGroupMismatch(FeatureGroup, FeatureGroup),
    FixtureError(FixtureError),
    FixtureSelectorError(Box<FixtureSelectorError>),
    MacroExecutionError(Box<ActionRunError>),
    CueAlreadyExists(u32, CueIdx),
    CueNotFound(u32, CueIdx),
    CantUpdateNonDefaultCue(u32, CueIdx),
    InvalidCueRange(CueIdx, CueIdx),
}

impl std::fmt::Display for PresetPoolError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            PresetPoolError::PresetAlreadyExists(id) => {
                write!(
                    f,
                    "Object with id {} already exists. Use \"update\" to modify or extend it",
                    id
                )
            }
            PresetPoolError::PresetCannotRecordNextKeyframe(id) => {
                write!(
                    f,
                    "Object with id {} cannot record next keyframe. Use \"update\" to modify it",
                    id
                )
            }
            PresetPoolError::PresetKeyframeNotFound(id, idx) => {
                write!(
                    f,
                    "Object with id {} does not have a keyframe at index {}",
                    id, idx
                )
            }
            PresetPoolError::PresetKeyframeNotRecallable(id, idx) => {
                write!(
                    f,
                    "Object with id {} has a keyframe at index {}, but it is not recallable",
                    id, idx
                )
            }
            PresetPoolError::FeaturePresetAlreadyExists(id) => {
                write!(
                    f,
                    "Object with id {} already exists. Use \"update\" to modify or extend it",
                    id
                )
            }
            PresetPoolError::PresetNotFound(id) => {
                write!(f, "Object with id {} not found", id)
            }
            PresetPoolError::PresetNotAnEffect(id) => {
                write!(f, "Object with id {} is not an effect", id)
            }
            PresetPoolError::PresetIsEffect(id) => {
                write!(f, "Object with id {} is an effect", id)
            }
            PresetPoolError::FeaturePresetNotFound(id) => {
                write!(f, "Object with id {} not found", id)
            }
            PresetPoolError::FeatureGroupMismatch(g1, g2) => {
                write!(
                    f,
                    "Feature group mismatch: {} and {} are not in the same group",
                    g1.name(),
                    g2.name()
                )
            }
            PresetPoolError::FixtureError(err) => write!(f, "{}", err),
            PresetPoolError::FixtureSelectorError(err) => write!(f, "{}", err),
            PresetPoolError::MacroExecutionError(err) => write!(f, "{}", err),
            PresetPoolError::CueAlreadyExists(preset_id, cue_idx) => {
                write!(
                    f,
                    "Cue {} already exists in sequence {}. Use \"update\" to modify it",
                    cue_idx, preset_id
                )
            }
            PresetPoolError::CueNotFound(preset_id, cue_idx) => {
                write!(f, "Cue {} not found in sequence {}", cue_idx, preset_id)
            }
            PresetPoolError::CantUpdateNonDefaultCue(sequence_id, cue_idx) => {
                write!(
                    f,
                    "Cue {} in sequence {} is not a default cue and can't be updated",
                    cue_idx, sequence_id
                )
            }
            PresetPoolError::InvalidCueRange(cue_idx_from, cue_idx_to) => {
                write!(f, "Invalid cue range: {} to {}", cue_idx_from, cue_idx_to)
            }
        }
    }
}

impl std::error::Error for PresetPoolError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }
}
