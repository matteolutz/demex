use std::path::PathBuf;

use gdtf::fixture_type::FixtureType;
use itertools::Itertools;

use crate::{
    engine::{showfile::DemexShowFileManager, state::DemexUiState},
    settings::DemexSettings,
    storage::themes_dir,
    ui2::{
        self, assets::Assets, config::DemexUiConfig, utils::profiler::DemexUiProfiler,
        wm::WindowManager,
    },
};

use gpui_kit::{
    Task,
    component::{Theme, ThemeRegistry},
};

pub struct DemexAppArgs {
    pub fixture_types: Vec<FixtureType>,
    pub showfile_path: Option<PathBuf>,

    pub touchscreen_mode: bool,
    pub additional_viewports: usize,

    pub disable_autosave: bool,

    pub theme: Option<String>,

    /// Hide the titlebar in the UI (Linux only).
    pub hide_titlebar: bool,

    /// Whether to profile the engine.
    pub should_profile: bool,
}

pub mod actions {
    use crate::{
        engine::{
            DemexEngineHandler,
            showfile::{self, DemexShowFileManager},
            state::DemexUiState,
        },
        ui2::{
            ext::KeyBindingExt,
            wm::{WindowManager, app::WindowManagerAppExt},
        },
    };
    use demex_core::{FrontendStateQuery, syntax::Token};
    use gpui_kit::{App, KeyBinding, Menu, MenuItem, SystemMenuType};

    gpui_kit::actions!(
        demex,
        [
            Quit,
            Save,
            SaveAs,
            Open,
            ReloadUi,
            Reload,
            FocusCommand,
            TokenClear,
            TokenRec,
            TokenUpdate,
            TokenAssign,
            TokenRecall,
            TokenExec,
            TokenSequence,
            TokenCue
        ]
    );

    pub(super) fn init(cx: &mut App) {
        cx.bind_keys([KeyBinding::load_action("cmd-q", Quit, None, cx)]);

        cx.bind_keys([KeyBinding::load_action("secondary-s", Save, None, cx)]);
        cx.bind_keys([KeyBinding::load_action(
            "secondary-shift-s",
            SaveAs,
            None,
            cx,
        )]);
        cx.bind_keys([KeyBinding::load_action("secondary-o", Open, None, cx)]);

        cx.bind_keys([KeyBinding::load_action(
            "secondary-i",
            FocusCommand,
            None,
            cx,
        )]);

        /*
        // TEST "command wing" keybindings
        cx.bind_keys([KeyBinding::load_action("delete", TokenClear, None)]);
        cx.bind_keys([KeyBinding::load_action("home", TokenRec, None)]);
        cx.bind_keys([KeyBinding::load_action("end", TokenUpdate, None)]);
        cx.bind_keys([KeyBinding::load_action("pageup", TokenAssign, None)]);
        cx.bind_keys([KeyBinding::load_action("pagedown", TokenRecall, None)]);
        cx.bind_keys([KeyBinding::load_action("f13", TokenExec, None)]);
        cx.bind_keys([KeyBinding::load_action("f16", TokenSequence, None)]);
        cx.bind_keys([KeyBinding::load_action("f17", TokenCue, None)]);
        // TEST END
        */

        cx.on_action::<TokenClear>(|_, cx| {
            DemexUiState::append_to_command_input([Token::KeywordClear], cx)
        });
        cx.on_action::<TokenRec>(|_, cx| {
            DemexUiState::append_to_command_input([Token::KeywordRecord], cx)
        });
        cx.on_action::<TokenUpdate>(|_, cx| {
            DemexUiState::append_to_command_input([Token::KeywordUpdate], cx)
        });
        cx.on_action::<TokenAssign>(|_, cx| {
            DemexUiState::append_to_command_input([Token::KeywordAssign], cx)
        });
        cx.on_action::<TokenRecall>(|_, cx| {
            DemexUiState::append_to_command_input([Token::KeywordRecall], cx)
        });
        cx.on_action::<TokenExec>(|_, cx| {
            DemexUiState::append_to_command_input([Token::KeywordExecutor], cx)
        });
        cx.on_action::<TokenSequence>(|_, cx| {
            DemexUiState::append_to_command_input([Token::KeywordSequence], cx)
        });
        cx.on_action::<TokenCue>(|_, cx| {
            DemexUiState::append_to_command_input([Token::KeywordCue], cx)
        });

        cx.on_action::<Quit>(|_, cx| cx.quit());
        cx.on_action::<Save>(|_, cx| {
            log::debug!("Saving showfile");

            if DemexShowFileManager::current_file_path(cx)
                .read(cx)
                .is_some()
            {
                DemexShowFileManager::save(None, cx, |path, cx| {
                    cx.update_wm(|wm, cx| {
                        wm.push_success(format!("Saved to \"{}\"", path.display()), cx)
                    });
                });
            } else {
                cx.spawn(async |cx| {
                    let file = showfile::dialog::save_showfile_dialog(None).await;
                    let Some(file) = file else {
                        return;
                    };
                    let _ = cx.update(|cx| {
                        DemexShowFileManager::save(Some(file.path().into()), cx, |path, cx| {
                            cx.update_wm(|wm, cx| {
                                wm.push_success(format!("Saved to \"{}\"", path.display()), cx)
                            });
                        })
                    });
                })
                .detach();
            }
        });
        cx.on_action::<SaveAs>(|_, cx| {
            log::debug!("saving as");
            let current_filename = DemexShowFileManager::current_file_path(cx)
                .read(cx)
                .as_ref()
                .and_then(|buf| buf.file_name())
                .and_then(|name| name.to_str())
                .map(|name| name.to_string());

            cx.spawn(async |cx| {
                let file = showfile::dialog::save_showfile_dialog(current_filename).await;
                let Some(file) = file else {
                    return;
                };
                let _ = cx.update(|cx| {
                    DemexShowFileManager::save(Some(file.path().into()), cx, |path, cx| {
                        cx.update_wm(|wm, cx| {
                            wm.push_success(format!("Saved to \"{}\"", path.display()), cx)
                        });
                    })
                });
            })
            .detach();
        });
        cx.on_action::<Open>(|_, cx| {
            cx.spawn(async |cx| {
                let file = showfile::dialog::open_showfile_dialog().await;
                let Some(file) = file else {
                    return;
                };
                let _ = cx.update(|cx| {
                    WindowManager::inspect_error(
                        DemexShowFileManager::load_showfile(file.path(), cx),
                        "Failed to load showfile: ",
                        cx,
                    )
                });
            })
            .detach();
        });
        cx.on_action::<Reload>(|_, cx| {
            // TODO: prompt this
            let _ = WindowManager::inspect_error(
                DemexShowFileManager::reload(cx),
                "Failed to reload showfile: ",
                cx,
            );
        });
        cx.on_action::<ReloadUi>(|_, cx| {
            DemexEngineHandler::send(cx, FrontendStateQuery {}, |frontend_state, cx| {
                DemexUiState::update(cx, |ui_state, cx| {
                    ui_state.load_frontend_state(frontend_state, cx);
                });
            });
        });

        cx.on_action::<FocusCommand>(|_, cx| {
            log::debug!("focussing command input");
            DemexUiState::update_command_input_state(cx, |state, cx| {
                state.focus(cx);
            });
        });

        init_menus(cx);
    }

    pub fn init_menus(cx: &mut App) {
        cx.set_menus(vec![Menu {
            name: "demex".into(),
            disabled: false,
            items: vec![
                MenuItem::os_submenu("Services", SystemMenuType::Services),
                MenuItem::separator(),
                MenuItem::action("Quit", Quit),
            ],
        }]);
    }
}

#[derive(Default)]
pub struct DemexApp {}

impl DemexApp {
    pub fn run(self, args: DemexAppArgs) {
        gpui_kit::application()
            .with_assets(Assets)
            .run(move |cx: &mut gpui_kit::App| {
                cx.set_global(DemexSettings::load());
                cx.on_app_quit(|cx| {
                    cx.global::<DemexSettings>().save();
                    Task::ready(())
                })
                .detach();

                cx.set_global(DemexUiProfiler::default());

                gpui_kit::init(cx);
                ui2::init(cx).unwrap();

                actions::init(cx);

                let themes_dir = themes_dir();
                log::info!("Watching themes directory: {}", themes_dir.display());
                if let Err(err) = ThemeRegistry::watch_dir(themes_dir.clone(), cx, move |cx| {
                    let theme_reg = ThemeRegistry::global(cx);
                    log::debug!(
                        "Found {} themes ({})",
                        theme_reg.themes().len(),
                        theme_reg.themes().keys().join(", ")
                    );

                    let selected_theme = args
                        .theme
                        .as_ref()
                        .map(String::as_str)
                        .unwrap_or("Default Dark");

                    let theme = theme_reg
                        .themes()
                        .iter()
                        .find_map(|(name, theme)| {
                            if name == selected_theme {
                                Some(theme)
                            } else {
                                None
                            }
                        })
                        .cloned();

                    let Some(theme) = theme else {
                        log::warn!("{} theme not found", selected_theme);
                        return;
                    };

                    Theme::update(cx, |active_theme| active_theme.apply_config(&theme));
                }) {
                    log::warn!(
                        "Failed to watch themes directory ({}): {}",
                        themes_dir.display(),
                        err
                    );
                }

                let ui_config = DemexUiConfig {
                    touchscreen_mode: args.touchscreen_mode,
                };
                cx.set_global(ui_config);

                // initialize ui state ()
                DemexUiState::init(cx);

                let wm = WindowManager::new(cx).auto_quit(true);
                cx.set_global(wm);

                DemexShowFileManager::init(
                    args.fixture_types,
                    args.disable_autosave,
                    args.should_profile,
                    cx,
                )
                .expect("Failed to initialize show file manager");

                cx.spawn(async move |cx| {
                    WindowManager::add_dock_windows(
                        (0..(args.additional_viewports + 1))
                            .map(|idx| {
                                (
                                    None,
                                    cx.read_global(|this: &DemexSettings, _| {
                                        this.window_settings(idx).map(|bounds| bounds.into())
                                    }),
                                )
                            })
                            .collect::<Vec<_>>(),
                        cx,
                    )
                    .await;

                    cx.update(|cx| {
                        let load_default = args.showfile_path.is_none_or(|showfile| {
                            DemexShowFileManager::load_showfile(showfile, cx).is_err()
                        });

                        if load_default {
                            DemexShowFileManager::load_empty_show(cx);
                        }
                    });
                })
                .detach();

                cx.activate(true);

                DemexUiState::start_performance_thread(cx);
            });
    }
}
