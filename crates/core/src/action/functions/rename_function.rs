use serde::{Deserialize, Serialize};

use crate::{ActionRunArgs, ActionRunError, ActionRunResult, Object, ObjectDelegate};

use super::FunctionDelegate;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameObjectArgs {
    pub object: Object,
    pub new_name: String,
}

impl FunctionDelegate for RenameObjectArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        self.object.clone().set(
            args.ctx,
            args.preset_pool,
            args.executor_pool,
            args.fixture_selector_context,
            "Name".to_string(),
            self.new_name.clone(),
        )
    }
}
