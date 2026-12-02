use std::sync::mpsc;

use crate::{
    FrontendEvent, FrontendQueryDispatcher, FrontendQueryHandler, FrontendQueryHandlerPayload,
    FrontendState,
};

/// Engine-side handle for submitting `FrontendEvent`s
/// and handle `FrontendQuery`s
pub(crate) struct FrontendHandle {
    pub event_tx: mpsc::Sender<FrontendEvent>,
    pub query_handler: FrontendQueryHandler,
}

impl FrontendHandle {
    pub fn send(&self, event: impl Into<FrontendEvent>) {
        let _ = self.event_tx.send(event.into());
    }

    pub fn send_many<E, I>(&self, event: I)
    where
        E: Into<FrontendEvent>,
        I: IntoIterator<Item = E>,
    {
        for event in event {
            let _ = self.event_tx.send(event.into());
        }
    }

    pub fn handle_all_queries(&self, payload: FrontendQueryHandlerPayload) {
        self.query_handler.handle_all(payload);
    }
}

/// Frontend-side handle to dispatch `FrontendQuery`s and
/// to receive the initial `FrontendState`
pub struct EngineHandle {
    pub dispatcher: FrontendQueryDispatcher,
    pub state: FrontendState,
}
