use demex_core::Action;
use gpui_kit::{base::dock::PanelEvent, *};

use crate::{
    engine::{DemexEngineHandler, state::DemexUiState},
    ui2::{
        components::table::{Table, TableState},
        panels::{DemexPanel, fixture_list::table::FixtureListTable},
    },
};

mod table;

pub struct FixtureListPanel {
    focus_handle: FocusHandle,

    table_state: Entity<TableState<FixtureListTable>>,

    _subscriptions: Vec<Subscription>,
}

impl FixtureListPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let table_state = cx.new(|cx| TableState::new(FixtureListTable::new(cx), window, cx));

        let refresh_table = |this: &mut FixtureListPanel, cx: &mut Context<Self>| {
            this.table_state.update(cx, |table, cx| {
                table.delegate_mut().rebuild_columns(cx);
                table.refresh_rows(cx)
            });
            cx.notify();
        };

        let _subscriptions = vec![
            cx.observe(&DemexUiState::patch(cx), move |this, _, cx| {
                refresh_table(this, cx)
            }),
            cx.observe(&DemexUiState::fixture_selection(cx), move |this, _, cx| {
                let selected_fixtures = DemexUiState::fixture_selection(cx)
                    .read(cx)
                    .as_ref()
                    .map(|s| s.selection().fixtures().to_vec())
                    .unwrap_or_default();

                this.table_state.update(cx, |table, cx| {
                    table.set_selected_rows_quietly(selected_fixtures, cx);
                });
                cx.notify();
            }),
            cx.observe(&table_state.read(cx).selection(), |_, sel, cx| {
                let selected_fixtures = sel.read(cx).row_ids();
                DemexEngineHandler::engine(cx)
                    .exec_ui(Action::SetSelectedFixtures(selected_fixtures.to_vec()));
            }),
            cx.observe(&DemexUiState::programmer_values(cx), move |_, _, cx| {
                cx.notify()
            }),
            cx.observe(&DemexUiState::highlight(cx), move |_, _, cx| cx.notify()),
        ];

        Self {
            focus_handle: cx.focus_handle(),
            table_state,
            _subscriptions,
        }
    }
}

impl EventEmitter<PanelEvent> for FixtureListPanel {}
impl Focusable for FixtureListPanel {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl DemexPanel for FixtureListPanel {
    fn panel_type() -> super::DockWindowPanelType {
        super::DockWindowPanelType::FixtureList
    }

    fn deserialize(
        _dock_area: gpui_kit::WeakEntity<gpui_kit::component::dock::DockArea>,
        _panel_state: &gpui_kit::component::dock::PanelState,
        _panel_info: &gpui_kit::component::dock::PanelInfo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        FixtureListPanel::new(window, cx)
    }
}

impl Render for FixtureListPanel {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        _cx: &mut gpui_kit::Context<Self>,
    ) -> impl IntoElement {
        div().w_full().h_full().child(Table::new(&self.table_state))
    }
}
