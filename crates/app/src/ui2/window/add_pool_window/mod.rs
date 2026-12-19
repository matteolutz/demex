use demex_core::PoolType;
use gpui_kit::{
    base::{
        input::{InputEvent, InputState},
        v_flex,
    },
    component::{
        button::Button,
        input::NumberInput,
        select::{Select, SelectEvent, SelectItem, SelectState},
    },
    *,
};
use itertools::Itertools;

use crate::ui2::{
    panels::{multipool::MultiPoolPanel, pool::pool_type::PoolTypeExt},
    wm::edit_window::EditWindowDelegate,
};

mod actions {
    use gpui_kit::{App, KeyBinding};

    use crate::ui2::ext::KeyBindingExt;

    pub const CONTEXT: &str = "demex-add-pool-window";

    gpui_kit::actions!([QuitAddPoolWindow]);

    pub fn init(cx: &mut App) {
        cx.bind_keys([KeyBinding::load_action(
            "escape",
            QuitAddPoolWindow,
            Some(CONTEXT),
            cx,
        )]);
    }
}

pub(super) fn init(cx: &mut App) {
    actions::init(cx);
}

#[derive(Clone, PartialEq, Eq)]
struct PoolTypeSelectItem {
    title: SharedString,
    value: PoolType,
}

impl From<PoolType> for PoolTypeSelectItem {
    fn from(value: PoolType) -> Self {
        Self {
            title: value.to_string().into(),
            value,
        }
    }
}

impl SelectItem for PoolTypeSelectItem {
    type Value = PoolType;

    fn title(&self) -> gpui_kit::SharedString {
        self.title.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.value
    }
}

pub struct AddPoolWindow {
    pool: Entity<MultiPoolPanel>,

    select_state: Entity<SelectState<Vec<PoolTypeSelectItem>>>,
    input_state: Entity<InputState>,

    start_cell: (u16, u16),
    end_cell: (u16, u16),

    _subscriptions: Vec<Subscription>,
}

impl AddPoolWindow {
    pub fn new(
        pool: Entity<MultiPoolPanel>,
        start_cell: (u16, u16),
        end_cell: (u16, u16),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let select_state = cx.new(|cx| {
            SelectState::new(
                PoolType::all().into_iter().map_into().collect(),
                None,
                window,
                cx,
            )
        });

        let input_state = cx.new(|cx| InputState::new(window, cx).default_value("0"));

        let _subscriptions = vec![
            cx.subscribe(
                &select_state,
                |this, _, evt: &SelectEvent<Vec<PoolTypeSelectItem>>, cx| match evt {
                    SelectEvent::Confirm(_) => {
                        this.set_edited(true, cx);
                    }
                },
            ),
            cx.subscribe(&input_state, |this, _, evt: &InputEvent, cx| match evt {
                InputEvent::Change => {
                    this.set_edited(true, cx);
                }
                _ => {}
            }),
        ];

        Self {
            pool,
            select_state,
            input_state,
            start_cell,
            end_cell,
            _subscriptions,
        }
    }
}

impl Render for AddPoolWindow {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut Context<Self>,
    ) -> impl gpui_kit::IntoElement {
        v_flex()
            .key_context(actions::CONTEXT)
            .on_action(cx.listener(|this, _: &actions::QuitAddPoolWindow, _, cx| {
                this.close(cx);
            }))
            .size_full()
            .p_4()
            .gap_2()
            .justify_between()
            .child(
                v_flex()
                    .w_full()
                    .gap_2()
                    .child(Select::new(&self.select_state))
                    .child(NumberInput::new(&self.input_state).placeholder("Start ID")),
            )
            .child(
                Button::new("save")
                    .w_full()
                    .label("Ok")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.handle_save(window, cx);
                        this.discard_and_close(cx);
                    })),
            )
    }
}

impl EditWindowDelegate for AddPoolWindow {
    fn window_title(
        &self,
        _window: &mut gpui_kit::Window,
        _cx: &gpui_kit::App,
    ) -> impl Into<gpui_kit::SharedString> {
        "Add Pool"
    }

    fn handle_save(&self, _window: &mut gpui_kit::Window, cx: &mut gpui_kit::App) {
        if let Some((pool_type, start_id)) = self
            .select_state
            .read(cx)
            .selected_value()
            .copied()
            .zip(self.input_state.read(cx).value().parse::<u32>().ok())
        {
            self.pool.update(cx, |pool, cx| {
                pool.add_pool(pool_type, self.start_cell, self.end_cell, start_id, cx);
            });
        }
    }

    fn handle_discard(&self, _window: &mut gpui_kit::Window, _cx: &mut gpui_kit::App) {}

    fn window_bounds(cx: &mut App) -> Option<gpui_kit::WindowBounds> {
        Some(WindowBounds::centered(
            None,
            size(600.0.into(), 400.0.into()),
            cx,
        ))
    }
}
