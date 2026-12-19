use demex_core::utils::version::VERSION_STR;
use gpui_kit::{
    base::{h_flex, v_flex},
    component::{
        ActiveTheme,
        dock::{DockArea, DockAreaState, DockLayout, DockPlacement, DockSkin},
    },
    prelude::FluentBuilder,
    *,
};
use serde::{Deserialize, Serialize};

use crate::{
    engine::{showfile::DemexShowFileManager, state::DemexUiState},
    settings::DemexWindowSettings,
    ui2::{
        components::context::DemexContextLayer,
        ext::GpuiContextExtension,
        panels::DockWindowPanelType,
        titlebar::{DemexTitleBar, titlebar_options},
        wm::DEMEX_APP_ID,
    },
};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DockWindowConfig {
    pub dock_area_state: DockAreaState,
}

impl DockWindowConfig {
    pub(super) fn gpui_window_options(settings: Option<DemexWindowSettings>) -> WindowOptions {
        WindowOptions {
            window_bounds: settings
                .as_ref()
                .and_then(|settings| settings.bounds)
                .map(|bounds| bounds.into()),
            display_id: None,
            titlebar: Some(titlebar_options()),
            app_id: Some(DEMEX_APP_ID.to_string()),
            ..Default::default()
        }
    }
}

pub struct DockWindow {
    title_bar: Entity<DemexTitleBar>,
    dock_area: Entity<DockArea>,

    is_main: bool,

    context_layer: Entity<DemexContextLayer>,

    _subscriptions: Vec<Subscription>,
}

impl DockWindow {
    fn apply_default_dock_area(
        da: &mut DockArea,
        is_main: bool,
        window: &mut Window,
        cx: &mut Context<DockArea>,
    ) {
        let mut layout = DockLayout::v_split();

        let center_layout = DockLayout::tabs()
            .panel_view(
                DockWindowPanelType::FixtureSelection.build_panel_view(window, cx),
                cx,
            )
            .panel_view(
                DockWindowPanelType::FixtureList.build_panel_view(window, cx),
                cx,
            )
            .panel_view(
                DockWindowPanelType::Multipool.build_panel_view(window, cx),
                cx,
            )
            .panel_view(
                DockWindowPanelType::LayoutView.build_panel_view(window, cx),
                cx,
            )
            .panel_view(
                DockWindowPanelType::SequenceEditor.build_panel_view(window, cx),
                cx,
            )
            .panel_view(
                DockWindowPanelType::AttributeEditor.build_panel_view(window, cx),
                cx,
            );

        layout = layout.child(center_layout, None);

        if is_main {
            layout = layout.child(
                DockLayout::tabs().panel_view(
                    DockWindowPanelType::CommandPanel.build_panel_view(window, cx),
                    cx,
                ),
                Some(130.0.into()),
            );
        }

        if cfg!(debug_assertions) {
            layout = DockLayout::h_split().child(layout, None).child(
                DockLayout::tabs().panel_view(
                    DockWindowPanelType::PerformancePanel.build_panel_view(window, cx),
                    cx,
                ),
                Some(300.0.into()),
            );
        }

        da.set_center(layout, window, cx);
    }

    fn init_dockarea(
        config: Option<DockWindowConfig>,
        is_main: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<DockArea> {
        let (da, _skin) = DockSkin::dock_area("dock-area", Some(5), window, cx);

        let should_load_default = config
            .map(|config| {
                da.update(cx, |da, cx| {
                    da.load(config.dock_area_state, window, cx).ok()
                })
            })
            .is_none();

        if should_load_default {
            da.update(cx, |da, cx| {
                Self::apply_default_dock_area(da, is_main, window, cx)
            });
        }

        da
    }
}

impl DockWindow {
    pub fn new(
        config: Option<DockWindowConfig>,
        is_main: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let dock_area = Self::init_dockarea(config, is_main, window, cx);

        let _subscriptions = vec![
            cx.observe_and_notify(&DemexShowFileManager::last_autosave(cx)),
            cx.observe_and_notify(&DemexUiState::highlight(cx)),
        ];

        Self {
            title_bar: cx.new(|cx| DemexTitleBar::dock_window(cx)),
            dock_area,
            context_layer: cx.new(|_| DemexContextLayer::default()),
            is_main,
            _subscriptions,
        }
    }

    pub fn update_config(&self, config: DockWindowConfig, window: &mut Window, cx: &mut App) {
        self.dock_area.update(cx, |dock_area, cx| {
            let _ = dock_area
                .load(config.dock_area_state, window, cx)
                .inspect_err(|err| log::warn!("Failed to load dock area state: {}", err));
            cx.notify();
        });
    }

    pub fn reset_config(&self, window: &mut Window, cx: &mut App) {
        self.dock_area.update(cx, |dock_area, cx| {
            Self::apply_default_dock_area(dock_area, self.is_main, window, cx);
            cx.notify();
        });
    }

    pub fn dump_config(&self, cx: &App) -> DockWindowConfig {
        DockWindowConfig {
            dock_area_state: self.dock_area.read(cx).dump(cx),
        }
    }

    pub fn context_layer(&self) -> Entity<DemexContextLayer> {
        self.context_layer.clone()
    }

    pub fn focus_panel(&mut self, _panel_name: &str, _window: &mut Window, _cx: &mut App) -> bool {
        // TODO: focus the panel
        false
    }

    pub fn add_panel(
        &self,
        panel_type: DockWindowPanelType,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dock_area.update(cx, |da, cx| {
            da.add_panel_view(
                panel_type.build_panel_view(window, cx),
                DockPlacement::Center,
                None,
                window,
                cx,
            );
        });
        cx.notify();
    }
}

impl DockWindow {
    pub fn render_status_bar(
        &self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let last_autosave = DemexShowFileManager::last_autosave(cx).read(cx).clone();
        let highlight = DemexUiState::highlight(cx).read(cx);

        h_flex()
            .justify_between()
            .items_center()
            .px_4()
            .w_full()
            .h_6()
            .border_t_1()
            .border_color(cx.theme().border)
            .text_color(cx.theme().muted_foreground)
            .text_sm()
            .child(format!("demex v{}-{}", VERSION_STR, env!("GIT_HASH")))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .gap_2()
                    .px_4()
                    .when(highlight.is_some(), |this| {
                        this.child(div().text_color(cx.theme().red).child("HIGHLIGHT"))
                    }),
            )
            .child(format!(
                "Last autosave: {}",
                last_autosave
                    .map(|la| format!("{} seconds ago", la.elapsed().as_secs()))
                    .unwrap_or_else(|| "-".to_string())
            ))
    }
}

impl Render for DockWindow {
    fn render(
        &mut self,
        window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::Context<Self>,
    ) -> impl gpui_kit::IntoElement {
        v_flex()
            .relative()
            .size_full()
            .child(self.title_bar.clone())
            .child(self.dock_area.clone())
            .child(self.render_status_bar(window, cx))
            .child(self.context_layer.clone())
    }
}
