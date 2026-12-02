use crate::{Component, gdtf::Attribute, selection::FixtureSelection};

#[derive(Debug, Clone, Default)]
pub struct DemexEngineState {
    /// The currently selected fixtures.
    pub fixture_selection: Option<FixtureSelection>,

    /// The encoder attributes that are visible to the frontend.
    /// This information is used to have the same encoders on input devices.
    pub visible_encoder_attributes: Vec<Attribute>,
}

impl Component for DemexEngineState {}
