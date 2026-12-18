use std::collections::HashMap;

use crate::{FrontendQuery, FrontendState};

#[derive(Debug)]
pub struct FrontendStateQuery;

impl FrontendQuery for FrontendStateQuery {
    type Response = FrontendState;

    fn respond(self, payload: super::FrontendQueryHandlerPayload) -> Self::Response {
        // TODO
        let state = FrontendState {
            patch: payload.patch.clone(),
            fixture_selection: None,
            fixture_states: HashMap::new(),
            pools: HashMap::new(),
            speedmasters: payload.show.timing_handler.speed_master_values().clone(),
        };
        state
    }
}
