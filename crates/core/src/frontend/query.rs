use std::{
    any::{Any, TypeId},
    collections::HashMap,
    sync::mpsc,
};

use crate::{
    ComponentHandle, engine::state::DemexEngineState, fixture::Patch, show::DemexShowRef,
    utils::thread::DemexThreadStatsHandler,
};

mod fixture_name;
pub use fixture_name::*;

mod frontend_state;
pub use frontend_state::*;

mod thread_stats;
pub use thread_stats::*;

mod show;
pub use show::*;

mod pool;
pub use pool::*;

mod object;
pub use object::*;

mod sequence;
pub use sequence::*;

mod effect;
pub use effect::*;

pub trait FrontendQuery: Send + 'static + std::fmt::Debug {
    type Response: Send + 'static;

    fn respond(self, payload: FrontendQueryHandlerPayload) -> Self::Response;
}

pub struct FrontendQueryEnvelope {
    type_id: TypeId,
    payload: Box<dyn Any + Send>,
    responder: mpsc::Sender<Box<dyn Any + Send>>,
}

#[derive(Clone)]
pub struct FrontendQueryDispatcher {
    tx: mpsc::Sender<FrontendQueryEnvelope>,
}

impl FrontendQueryDispatcher {
    pub fn new(tx: mpsc::Sender<FrontendQueryEnvelope>) -> Self {
        Self { tx }
    }

    // -------------------------------------------------------
    // Send request from frontend; callback executes on UI thread
    // -------------------------------------------------------
    pub fn send<R>(&self, req: R) -> mpsc::Receiver<Box<dyn Any + Send + 'static>>
    where
        R: FrontendQuery,
    {
        let (tx_resp, rx_resp) = mpsc::channel::<Box<dyn Any + Send>>();

        let env = FrontendQueryEnvelope {
            type_id: TypeId::of::<R>(),
            payload: Box::new(req),
            responder: tx_resp,
        };

        self.tx.send(env).unwrap();

        rx_resp
    }
}

#[derive(Copy, Clone)]
pub struct FrontendQueryHandlerPayload<'a> {
    pub patch: &'a Patch,
    pub stats: &'a ComponentHandle<DemexThreadStatsHandler>,
    pub show: DemexShowRef<'a>,
    pub state: &'a DemexEngineState,
}

pub(crate) struct FrontendQueryHandler {
    rx: mpsc::Receiver<FrontendQueryEnvelope>,
    handlers: HashMap<
        TypeId,
        Box<dyn Fn(Box<dyn Any + Send>, FrontendQueryHandlerPayload) -> Box<dyn Any + Send> + Send>,
    >,
}

impl FrontendQueryHandler {
    pub fn new(rx: mpsc::Receiver<FrontendQueryEnvelope>) -> Self {
        Self {
            rx,
            handlers: HashMap::new(),
        }
    }

    pub fn register<R>(&mut self)
    where
        R: FrontendQuery,
    {
        let type_id = TypeId::of::<R>();

        let wrapper = move |boxed: Box<dyn Any + Send>,
                            payload: FrontendQueryHandlerPayload|
              -> Box<dyn Any + Send> {
            let req = *boxed.downcast::<R>().unwrap();
            let res = req.respond(payload);
            Box::new(res)
        };

        self.handlers.insert(type_id, Box::new(wrapper));
    }

    pub fn handle_all(&self, payload: FrontendQueryHandlerPayload) {
        for env in self.rx.try_iter() {
            let handler = self.handlers.get(&env.type_id).unwrap_or_else(|| {
                panic!("No handler registered for request type {:?}", env.type_id)
            });

            let res = handler(env.payload, payload);
            let _ = env.responder.send(res);
        }
    }
}
