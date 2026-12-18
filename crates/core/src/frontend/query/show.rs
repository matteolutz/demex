use crate::{FrontendQuery, show::DemexShow};

#[derive(Debug)]
pub struct ShowQuery;

impl FrontendQuery for ShowQuery {
    type Response = DemexShow;

    fn respond(self, payload: super::FrontendQueryHandlerPayload) -> Self::Response {
        payload.show.clone_into_show()
    }
}
