use crate::{ActionRunArgs, ActionRunError, ActionRunResult};

use super::FunctionDelegate;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeedMasterTapArgs {
    pub speedmaster_id: u32,
}

impl FunctionDelegate for SpeedMasterTapArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        args.timing_handler
            .tap_speed_master_value(args.ctx, self.speedmaster_id, args.issued_at)
            .map_err(ActionRunError::TimingHandlerError)
            .map(|_| ActionRunResult::Default)
    }
}
