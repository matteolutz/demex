use demex_core::Action;
use demex_dmx::{DemexDmxOutputConfig, DemexDmxOutputConfigData, debug::DebugOutputVerbosity};
use demex_headless::id::DemexProtoDeviceId;
use gpui_kit::{
    component::{
        button::{Button, ButtonVariants},
        form::{field, v_form},
        select::{Select, SelectEvent, SelectItem, SelectState},
    },
    *,
};

use itertools::Itertools;
use strum::IntoEnumIterator;

use crate::{
    engine::{DemexEngineHandler, state::DemexUiState},
    ui2::wm::edit_window::EditWindowDelegate,
};

#[derive(Clone, PartialEq, Eq)]
struct UiDebugOutputVerbosity(pub DebugOutputVerbosity);
impl From<DebugOutputVerbosity> for UiDebugOutputVerbosity {
    fn from(value: DebugOutputVerbosity) -> Self {
        Self(value)
    }
}

impl SelectItem for UiDebugOutputVerbosity {
    type Value = Self;

    fn title(&self) -> gpui_kit::SharedString {
        format!("{:?}", self.0).into()
    }

    fn value(&self) -> &Self::Value {
        self
    }
}

pub struct AddDebugOutputWindow {
    selected_verbosity: Entity<SelectState<Vec<UiDebugOutputVerbosity>>>,

    _subscriptions: Vec<gpui_kit::Subscription>,
}

impl AddDebugOutputWindow {
    pub fn new(window: &mut Window, cx: &mut gpui_kit::Context<Self>) -> Self {
        let selected_verbosity = cx.new(|cx| {
            SelectState::new(
                DebugOutputVerbosity::iter().map_into().collect(),
                None,
                window,
                cx,
            )
        });

        let _subscriptions = vec![cx.subscribe(
            &selected_verbosity,
            |this, _, _: &SelectEvent<Vec<UiDebugOutputVerbosity>>, cx| {
                this.set_edited(true, cx);
            },
        )];

        Self {
            selected_verbosity,
            _subscriptions,
        }
    }

    pub fn submit(&self, _window: &mut Window, cx: &mut Context<Self>) {
        let Some(verbosity) = self.selected_verbosity.read(cx).selected_value() else {
            return;
        };

        let mut output_configs = DemexUiState::patch(cx).read(cx).output_configs().to_vec();
        output_configs.push(DemexDmxOutputConfig::new(
            DemexDmxOutputConfigData::Debug(verbosity.0),
            DemexProtoDeviceId::Controller,
        ));

        DemexEngineHandler::engine(cx).exec_ui(Action::UpdateOutputConfigs(output_configs.clone()));

        self.discard_and_close(cx);
    }
}

impl Render for AddDebugOutputWindow {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::Context<Self>,
    ) -> impl gpui_kit::IntoElement {
        div().size_full().p_4().child(
            v_form()
                .child(
                    field()
                        .required(true)
                        .label("Debug verbosity")
                        .child(Select::new(&self.selected_verbosity)),
                )
                .child(
                    field().label_indent(false).child(
                        Button::new("submit")
                            .primary()
                            .child("Add")
                            .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx))),
                    ),
                ),
        )
    }
}

impl EditWindowDelegate for AddDebugOutputWindow {
    fn window_title(
        &self,
        _window: &mut gpui_kit::Window,
        _cx: &gpui_kit::App,
    ) -> impl Into<gpui_kit::SharedString> {
        "Add Debug Output"
    }

    fn should_have_save_button(_cx: &gpui_kit::App) -> bool
    where
        Self: Sized,
    {
        false
    }

    fn window_bounds(cx: &mut gpui_kit::App) -> Option<gpui_kit::WindowBounds> {
        Some(WindowBounds::centered(
            None,
            size(500.0.into(), 300.0.into()),
            cx,
        ))
    }

    fn handle_save(&self, _window: &mut gpui_kit::Window, _cx: &mut gpui_kit::App) {}

    fn handle_discard(&self, _window: &mut gpui_kit::Window, _cx: &mut gpui_kit::App) {}
}
