use std::rc::Rc;

use demex_core::effect::KeyframeCurve;
use gpui_kit::{
    base::v_flex,
    component::select::{Select, SelectEvent, SelectItem, SelectState},
    *,
};
use itertools::Itertools;
use strum::IntoEnumIterator;

use crate::ui2::wm::edit_window::EditWindowDelegate;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct KeyframeEffectCurveSelectItem(KeyframeCurve);

impl From<KeyframeCurve> for KeyframeEffectCurveSelectItem {
    fn from(value: KeyframeCurve) -> Self {
        Self(value)
    }
}

impl SelectItem for KeyframeEffectCurveSelectItem {
    type Value = KeyframeCurve;

    fn title(&self) -> gpui_kit::SharedString {
        format!("{:?}", self.0).into()
    }

    fn value(&self) -> &Self::Value {
        &self.0
    }
}

pub struct EditKeyframeEffectCurveWindow {
    select_state: Entity<SelectState<Vec<KeyframeEffectCurveSelectItem>>>,

    on_change: Rc<dyn Fn(&KeyframeCurve, &mut Window, &mut App)>,

    _subscriptions: Vec<Subscription>,
}

impl EditKeyframeEffectCurveWindow {
    pub fn new(
        on_change: impl Fn(&KeyframeCurve, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let select_state = cx.new(|cx| {
            SelectState::new(KeyframeCurve::iter().map_into().collect(), None, window, cx)
        });

        let _subscriptions = vec![cx.subscribe_in(
            &select_state,
            window,
            |this, _, evt: &SelectEvent<Vec<KeyframeEffectCurveSelectItem>>, window, cx| match evt {
                SelectEvent::Confirm(value) => {
                    if let Some(value) = value {
                        (this.on_change)(value, window, cx);
                        this.discard_and_close(cx);
                    }
                }
            },
        )];

        Self {
            select_state,
            on_change: Rc::new(on_change),
            _subscriptions,
        }
    }
}

impl Render for EditKeyframeEffectCurveWindow {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        _cx: &mut gpui_kit::Context<Self>,
    ) -> impl gpui_kit::IntoElement {
        v_flex()
            .p_4()
            .gap_4()
            .size_full()
            .justify_center()
            .items_center()
            .child(Select::new(&self.select_state))
    }
}

impl EditWindowDelegate for EditKeyframeEffectCurveWindow {
    fn window_title(
        &self,
        _window: &mut gpui_kit::Window,
        _cx: &gpui_kit::App,
    ) -> impl Into<gpui_kit::SharedString> {
        "Edit Keyframe Curve"
    }

    fn window_bounds(cx: &mut gpui_kit::App) -> Option<gpui_kit::WindowBounds> {
        Some(WindowBounds::centered(
            None,
            size(350.0.into(), 250.0.into()),
            cx,
        ))
    }

    fn handle_save(&self, _window: &mut gpui_kit::Window, _cx: &mut gpui_kit::App) {}

    fn handle_discard(&self, _window: &mut gpui_kit::Window, _cx: &mut gpui_kit::App) {}
}
