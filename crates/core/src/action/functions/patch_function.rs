use serde::{Deserialize, Serialize};

use crate::{
    ActionRunArgs, ActionRunError, ActionRunResult, fixture::GdtfFixturePatch,
    functions::FunctionDelegate,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchFixturesArgs {
    pub fixtures: Vec<GdtfFixturePatch>,
}

impl FunctionDelegate for PatchFixturesArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let patch = args.patch.clone().add_fixtures(self.fixtures.clone());
        Ok(ActionRunResult::UpdatePatch(patch))
    }
}
