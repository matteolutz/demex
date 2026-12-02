use crate::{ActionRunArgs, ActionRunError, ActionRunResult};

use super::FunctionDelegate;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutorGoArgs {
    pub executor_id: u32,
}

impl FunctionDelegate for ExecutorGoArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        args.executor_pool
            .executor_go(
                args.ctx,
                self.executor_id,
                args.pipeline,
                args.preset_pool,
                args.issued_at.elapsed().as_secs_f32(),
            )
            .map_err(ActionRunError::ExecutorPoolError)
            .map(|_| ActionRunResult::Default)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutorGoOutArgs {
    pub executor_id: u32,
}

impl FunctionDelegate for ExecutorGoOutArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        args.executor_pool
            .executor_cue_out(self.executor_id, args.issued_at.elapsed().as_secs_f32())
            .map_err(ActionRunError::ExecutorPoolError)
            .map(|_| ActionRunResult::Default)
    }
}
