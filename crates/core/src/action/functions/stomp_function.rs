use crate::{ActionRunArgs, ActionRunError, ActionRunResult};

use super::FunctionDelegate;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutorStompArgs {
    pub executor_id: u32,
    pub stomped: bool,
}

impl FunctionDelegate for ExecutorStompArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        args.executor_pool
            .executor_set_stomped(self.executor_id, self.stomped);
        Ok(ActionRunResult::Default)
    }
}
