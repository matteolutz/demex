use crate::{FrontendQuery, fixture::FixturePath};

#[derive(Debug)]
pub struct FixtureNameQuery(pub FixturePath);

impl FrontendQuery for FixtureNameQuery {
    type Response = Option<String>;

    fn respond(self, payload: super::FrontendQueryHandlerPayload) -> Self::Response {
        payload.patch.fixture(&self.0).map(|f| f.name.clone()).ok()
    }
}
