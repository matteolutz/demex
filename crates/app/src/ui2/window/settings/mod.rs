use gpui_kit::{
    component::setting::{SettingField, SettingGroup, SettingItem, SettingPage, Settings},
    *,
};

use crate::ui2::wm::edit_window::EditWindowDelegate;

mod actions {
    use gpui_kit::{App, KeyBinding};

    use crate::ui2::ext::KeyBindingExt;

    pub const CONTEXT: &str = "demex-settings-window";

    gpui_kit::actions!([QuitSettings]);

    pub fn init(cx: &mut App) {
        cx.bind_keys([
            KeyBinding::load_action("escape", QuitSettings, Some(CONTEXT), cx),
            KeyBinding::load_action("ctrl-m", QuitSettings, Some(CONTEXT), cx),
        ]);
    }
}

pub(super) fn init(cx: &mut App) {
    actions::init(cx);
}

pub struct SettingsWindow {}

impl SettingsWindow {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {}
    }
}

impl EditWindowDelegate for SettingsWindow {
    fn window_title(
        &self,
        _window: &mut gpui_kit::Window,
        _cx: &gpui_kit::App,
    ) -> impl Into<gpui_kit::SharedString> {
        "Settings"
    }

    fn should_reactivate() -> bool {
        true
    }

    fn handle_save(&self, _window: &mut gpui_kit::Window, _cx: &mut gpui_kit::App) {
        todo!()
    }

    fn handle_discard(&self, _window: &mut gpui_kit::Window, _cx: &mut gpui_kit::App) {
        todo!()
    }
}

impl Render for SettingsWindow {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::Context<Self>,
    ) -> impl gpui_kit::IntoElement {
        div()
            .key_context(actions::CONTEXT)
            .on_action(cx.listener(|this, _: &actions::QuitSettings, _, cx| {
                this.close(cx);
            }))
            .size_full()
            .child(Settings::new("demex-settings").pages(vec![
                SettingPage::new("General").default_open(true).group(
                    SettingGroup::new().title("Test").item(SettingItem::new(
                        "Enable Test Feature",
                        SettingField::switch(|_| false, |_, _| {}),
                    )),
                ),
                SettingPage::new("Outputs").group(SettingGroup::new().title("Test")),
            ]))
    }
}
