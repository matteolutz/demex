use std::time;

use crate::{
    FixtureSelectionWithGroup, Object, PoolItemDescriptor, pool::PoolType, preset::FixturePresetId,
};

mod executor;
pub use executor::*;

mod update;
pub use update::*;

#[derive(Debug, Clone, PartialEq)]
pub enum DemexEvent {
    ExecutorGo(u32),
    ExecutorStop(u32),
    ExecutorFaderValueChanged {
        executor_id: u32,
        value: f32,
    },
    ExecutorUpdateEvent {
        id: u32,
        event: DemexExecutorUpdateEvent,
    },

    PoolItemAdded(PoolItemDescriptor),
    PoolItemFlagsUpdated(PoolItemDescriptor),
    PoolItemsDeleted {
        pool_type: PoolType,
        from_id: u32,
        to_id: u32,
    },
    PoolItemMoved {
        item: PoolItemDescriptor,
        new_id: u32,
    },

    GrandmasterFaderValueChanged(f32),

    GroupmasterValueChanged {
        group_master_id: u32,
        value: f32,
    },

    SpeedmasterFaderValueChanged {
        speed_master_id: u32,
        bpm: f32,
    },
    SpeedmasterTapped {
        speed_master_id: u32,
        instant: time::Instant,
    },

    GlobalEncoderValueChanged(u32),

    FixtureSelectionChanged(Option<FixtureSelectionWithGroup>),
    HighlightChanged(Option<FixtureSelectionWithGroup>),

    ObjectPropertyChanged(Object, String),

    KeyframeEffectUpdate(FixturePresetId),
}

#[derive(Debug, Clone, Default)]
pub struct DemexEventList {
    events: Vec<DemexEvent>,
}

impl DemexEventList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn events(&self) -> &[DemexEvent] {
        &self.events
    }

    pub fn clear(&mut self) {
        self.events.clear();
    }

    pub fn drain(&mut self) -> impl Iterator<Item = DemexEvent> + '_ {
        self.events.drain(..)
    }

    pub fn push(&mut self, event: impl Into<DemexEvent>) {
        self.events.push(event.into());
    }

    pub fn push_optional(&mut self, event: Option<impl Into<DemexEvent>>) {
        if let Some(event) = event {
            self.push(event);
        }
    }

    pub fn push_all(&mut self, events: impl IntoIterator<Item = DemexEvent>) {
        self.events.extend(events);
    }

    pub fn push_all_optional(&mut self, events: Option<impl IntoIterator<Item = DemexEvent>>) {
        if let Some(events) = events {
            self.push_all(events);
        }
    }
}
