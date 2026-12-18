use itertools::Itertools;

use crate::event::{DemexEvent, DemexEventList, DemexExecutorUpdateEvent};

#[derive(Debug)]
pub struct UpdateCtx {
    event_list: DemexEventList,
}

impl UpdateCtx {
    pub fn new() -> Self {
        Self {
            event_list: DemexEventList::new(),
        }
    }
}

impl UpdateCtx {
    pub fn emit(&mut self, event: impl Into<DemexEvent>) {
        self.event_list.push(event.into());
    }

    pub fn emit_all<E, I>(&mut self, events: I)
    where
        E: Into<DemexEvent>,
        I: IntoIterator<Item = E>,
    {
        self.event_list.push_all(events.into_iter().map_into());
    }

    pub fn emit_executor(&mut self, event: DemexExecutorUpdateEvent, executor_id: u32) {
        self.event_list.push(event.into_event(executor_id));
    }

    pub fn emit_all_executor<I>(&mut self, events: I, executor_id: u32)
    where
        I: IntoIterator<Item = DemexExecutorUpdateEvent>,
    {
        self.event_list
            .push_all(events.into_iter().map(|e| e.into_event(executor_id)));
    }

    pub fn events(&self) -> &[DemexEvent] {
        &self.event_list.events()
    }

    pub fn drain_events(&mut self) -> impl Iterator<Item = DemexEvent> + '_ {
        self.event_list.drain()
    }
}
