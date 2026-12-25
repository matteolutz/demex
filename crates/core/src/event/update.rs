use itertools::Itertools;

use crate::{
    AttributeValue, ProgrammerUpdate,
    event::{DemexEvent, DemexEventList, DemexExecutorUpdateEvent},
    fixture::FixturePath,
    gdtf::Attribute,
};

#[derive(Debug)]
pub struct UpdateCtx {
    event_list: DemexEventList,

    programmer_update: Option<ProgrammerUpdate>,
}

impl UpdateCtx {
    pub fn new() -> Self {
        Self {
            event_list: DemexEventList::new(),
            programmer_update: None,
        }
    }
}

impl Default for UpdateCtx {
    fn default() -> Self {
        Self::new()
    }
}

impl UpdateCtx {
    pub fn executor_ctx<'a>(&'a mut self, executor_id: u32) -> ExecutorUpdateCtx<'a> {
        ExecutorUpdateCtx {
            ctx: self,
            executor_id,
        }
    }

    pub fn clear(&mut self) {
        self.event_list.clear();
        self.programmer_update = None;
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

    fn emit_executor(&mut self, event: DemexExecutorUpdateEvent, executor_id: u32) {
        self.event_list.push(event.into_event(executor_id));
    }

    fn emit_all_executor<I>(&mut self, events: I, executor_id: u32)
    where
        I: IntoIterator<Item = DemexExecutorUpdateEvent>,
    {
        self.event_list
            .push_all(events.into_iter().map(|e| e.into_event(executor_id)));
    }

    pub fn events(&self) -> &[DemexEvent] {
        self.event_list.events()
    }

    pub fn drain_events(&mut self) -> impl Iterator<Item = DemexEvent> + '_ {
        self.event_list.drain()
    }
}

impl UpdateCtx {
    fn programmer_update_mut(&mut self) -> &mut ProgrammerUpdate {
        self.programmer_update.get_or_insert_default()
    }

    pub fn insert_changed_programmer_value(
        &mut self,
        fixture: FixturePath,
        attribute: Attribute,
        value: AttributeValue,
    ) {
        self.programmer_update_mut()
            .get(fixture)
            .values
            .insert(attribute, value);
    }

    pub fn insert_changed_programmer_values(
        &mut self,
        fixture: FixturePath,
        values: impl IntoIterator<Item = (Attribute, AttributeValue)>,
    ) {
        self.programmer_update_mut()
            .get(fixture)
            .values
            .extend(values);
    }

    pub fn home_all(&mut self) {
        self.programmer_update_mut().home_all = true;
    }

    pub fn home_fixtures(&mut self, fixtures: impl IntoIterator<Item = FixturePath>) {
        let update = self.programmer_update_mut();
        for fixture in fixtures {
            update.get(fixture).home = true;
        }
    }

    pub fn take_programmer_update(&mut self) -> Option<ProgrammerUpdate> {
        self.programmer_update.take()
    }
}

#[derive(Debug)]
pub struct ExecutorUpdateCtx<'a> {
    ctx: &'a mut UpdateCtx,
    executor_id: u32,
}

impl ExecutorUpdateCtx<'_> {
    pub fn emit(&mut self, event: DemexExecutorUpdateEvent) {
        self.ctx.emit_executor(event, self.executor_id);
    }

    pub fn emit_all<I>(&mut self, events: I)
    where
        I: IntoIterator<Item = DemexExecutorUpdateEvent>,
    {
        self.ctx.emit_all_executor(events, self.executor_id);
    }
}
