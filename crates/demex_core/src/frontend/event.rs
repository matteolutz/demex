use std::collections::HashMap;

use crate::{
    AttributeValue,
    event::DemexEvent,
    fixture::{FixturePath, Patch},
    gdtf::Attribute,
};

#[derive(Debug, Clone, Default)]
pub struct FrontendTick {}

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
    FixtureValuesUpdate(HashMap<FixturePath, HashMap<Attribute, AttributeValue>>),
}

impl From<DemexEvent> for FrontendEvent {
    fn from(event: DemexEvent) -> Self {
        FrontendEvent::DemexEvent(event)
    }
}
