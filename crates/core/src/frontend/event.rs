use std::collections::HashMap;

use crate::{
    AttributeValue, FixtureAttributeValues,
    event::DemexEvent,
    fixture::{FixturePath, Patch},
    gdtf::Attribute,
};

#[derive(Debug, Clone, Default)]
pub struct FrontendTick {}

#[derive(Debug, Clone, Default)]
pub struct FixtureProgrammerUpdate {
    pub values: HashMap<Attribute, AttributeValue>,
    pub home: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ProgrammerUpdate {
    pub fixtures: HashMap<FixturePath, FixtureProgrammerUpdate>,
    pub home_all: bool,
}

impl ProgrammerUpdate {
    pub(crate) fn get(&mut self, fixture_path: FixturePath) -> &mut FixtureProgrammerUpdate {
        self.fixtures.entry(fixture_path).or_default()
    }
}

#[derive(Debug, Clone)]
pub enum FrontendEvent {
    DemexEvent(DemexEvent),

    AppendToCommandInput(String),

    Error(String),
    Info(String),
    Warn(String),

    Lock,
    Save,

    PatchUpdate(Patch),

    Tick(FrontendTick),

    FixtureValuesUpdate(FixtureAttributeValues),
    ProgrammerValuesUpdate(ProgrammerUpdate),
}

impl From<DemexEvent> for FrontendEvent {
    fn from(event: DemexEvent) -> Self {
        FrontendEvent::DemexEvent(event)
    }
}
