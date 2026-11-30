use gpui::{
    AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, ParentElement,
    Render, Styled, Subscription, Window,
};
use gpui_component::{dock::PanelEvent, v_flex};

use crate::ui2::{
    components::table::{Table, TableState},
    panels::{DemexPanel, testing::table::TestingTable},
};

mod table;

pub struct TestingPanel {
    focus_handle: FocusHandle,

    test_table: Entity<TableState<TestingTable>>,

    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<PanelEvent> for TestingPanel {}
impl Focusable for TestingPanel {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl DemexPanel for TestingPanel {
    fn panel_type() -> super::DockWindowPanelType {
        super::DockWindowPanelType::TestingPanel
    }

    fn deserialize(
        _dock_area: gpui::WeakEntity<gpui_component::dock::DockArea>,
        _panel_state: &gpui_component::dock::PanelState,
        _panel_info: &gpui_component::dock::PanelInfo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        TestingPanel::new(window, cx)
    }
}

impl TestingPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let _subscriptions = vec![];

        Self {
            focus_handle: cx.focus_handle(),
            test_table: cx.new(|cx| TableState::new(TestingTable::default(), window, cx)),
            _subscriptions,
        }
    }
}

impl Render for TestingPanel {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        v_flex()
            .size_full()
            .child(Table::new(self.test_table.clone()))
    }
}
