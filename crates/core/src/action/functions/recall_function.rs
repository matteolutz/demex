use serde::{Deserialize, Serialize};

use crate::{
    ActionRunArgs, ActionRunError, ActionRunResult, preset::FixturePresetId, sequence::cue::CueIdx,
};

use super::FunctionDelegate;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecallSequenceCueArgs {
    pub sequence_id: u32,
    pub cue_idx: CueIdx,
}

impl FunctionDelegate for RecallSequenceCueArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let sequence = args
            .preset_pool
            .get_sequence(self.sequence_id)
            .map_err(ActionRunError::PresetPoolError)?;

        let cue = sequence
            .find_cue(self.cue_idx)
            .map_err(ActionRunError::PresetPoolError)?;

        let values = cue.values();
        args.pipeline
            .set_programmer_values(values.clone(), args.patch, args.issued_at)
            .map_err(ActionRunError::FixtureError)?;

        Ok(ActionRunResult::new())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecallEffectKeyframeArgs {
    pub preset_id: FixturePresetId,
    pub keyframe_idx: u32,
}

impl FunctionDelegate for RecallEffectKeyframeArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let preset = args
            .preset_pool
            .get_preset(self.preset_id)
            .map_err(ActionRunError::PresetPoolError)?;

        let values = preset
            .keyframe_values(self.keyframe_idx as usize)
            .map_err(ActionRunError::PresetPoolError)?;

        args.pipeline
            .set_programmer_values(values, args.patch, args.issued_at)
            .map_err(ActionRunError::FixtureError)?;

        Ok(ActionRunResult::new())
    }
}
