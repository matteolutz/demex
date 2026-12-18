use serde::{Deserialize, Serialize};

use crate::{Action, ActionRunArgs, ActionRunError, ActionRunResult, preset::FixturePresetId};

use super::FunctionDelegate;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSequenceArgs {
    pub id: Option<u32>,
    pub name: Option<String>,
}

impl FunctionDelegate for CreateSequenceArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let id = self
            .id
            .unwrap_or_else(|| args.preset_pool.next_sequence_id());

        args.preset_pool
            .create_sequence(args.ctx, id, self.name.clone())
            .map_err(ActionRunError::PresetPoolError)?;

        Ok(ActionRunResult::Default)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateExecutorArgs {
    pub id: Option<u32>,
    pub sequence_id: u32,
}

impl FunctionDelegate for CreateExecutorArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let id = self
            .id
            .unwrap_or_else(|| args.executor_pool.next_executor_id());

        args.executor_pool
            .create_executor(args.ctx, id, self.sequence_id)
            .map_err(ActionRunError::ExecutorPoolError)?;

        Ok(ActionRunResult::Default)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMacroArgs {
    pub id: Option<u32>,
    pub action: Box<Action>,
    pub name: Option<String>,
}

impl FunctionDelegate for CreateMacroArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let id = self.id.unwrap_or_else(|| args.preset_pool.next_macro_id());

        args.preset_pool
            .create_macro(args.ctx, id, self.name.clone(), self.action.clone())
            .map_err(ActionRunError::PresetPoolError)?;

        Ok(ActionRunResult::Default)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEffectPresetArgs {
    pub id: FixturePresetId,
    pub name: Option<String>,
}

impl FunctionDelegate for CreateEffectPresetArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        args.preset_pool
            .create_effect_preset(args.ctx, self.id, self.name.clone())
            .map_err(ActionRunError::PresetPoolError)?;

        Ok(ActionRunResult::Default)
    }
}
