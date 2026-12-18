use crate::{ActionRunArgs, ActionRunError, ActionRunResult};

use super::FunctionDelegate;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutorStopArgs {
    pub executor_id: u32,
}

impl FunctionDelegate for ExecutorStopArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        args.executor_pool
            .stop_executor(args.ctx, self.executor_id, args.pipeline, args.preset_pool)
            .map_err(ActionRunError::ExecutorPoolError)
            .map(|_| ActionRunResult::Default)
    }
}
