use crate::{FixtureSelectorContext, FrontendQuery, Object, ObjectDelegate};

#[derive(Debug)]
pub struct ObjectPropertyQuery {
    pub object: Object,
    pub property: String,
}

impl FrontendQuery for ObjectPropertyQuery {
    type Response = Option<String>;

    fn respond(self, payload: super::FrontendQueryHandlerPayload) -> Self::Response {
        self.object
            .clone()
            .get(
                payload.show.preset_pool,
                payload.show.executor_pool,
                FixtureSelectorContext::new(&payload.state.fixture_selection),
                self.property.clone(),
            )
            .inspect_err(move |err| {
                log::warn!(
                    "Failed to get object {:?} property {:?}: {}",
                    self.object,
                    self.property,
                    err
                )
            })
            .ok()
    }
}
