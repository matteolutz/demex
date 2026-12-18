use std::collections::HashMap;

use crate::{FrontendQuery, utils::thread::DemexThreadStats};

#[derive(Debug)]
pub struct ThreadStatsQuery;

impl FrontendQuery for ThreadStatsQuery {
    type Response = HashMap<String, DemexThreadStats>;

    fn respond(self, payload: super::FrontendQueryHandlerPayload) -> Self::Response {
        payload.stats.read(|stats| stats.stats().clone())
    }
}
