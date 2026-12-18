use std::time;

use crate::event::DemexEvent;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DemexExecutorUpdateEvent {
    CueActivate(usize, time::Instant),
    CueDeactivate(usize),
}

impl DemexExecutorUpdateEvent {
    pub fn into_event(self, id: u32) -> DemexEvent {
        DemexEvent::ExecutorUpdateEvent { id, event: self }
    }
}
