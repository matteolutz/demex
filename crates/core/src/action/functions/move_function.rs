use serde::{Deserialize, Serialize};

use crate::{
    ActionRunArgs, ActionRunError, ActionRunResult, functions::FunctionDelegate,
    preset::FixturePresetId,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoveArgs {
    pub preset_to_move: FixturePresetId,
    pub target_preset: FixturePresetId,
}

impl FunctionDelegate for MoveArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        args.preset_pool
            .move_preset(args.ctx, self.preset_to_move, self.target_preset)
            .map_err(ActionRunError::PresetPoolError)?;

        Ok(ActionRunResult::Default)
    }
}
