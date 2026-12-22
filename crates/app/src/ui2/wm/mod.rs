use std::{any::TypeId, collections::HashMap};

use gpui_kit::{
    base::Root,
    component::{WindowExt, notification::Notification},
    *,
};

use crate::{
    settings::{DemexSettings, DemexWindowSettings},
    ui2::{
        ext::AnyWindowHandleExt,
        wm::{
            app::WindowManagerAppExt,
            dock_window::{DockWindow, DockWindowConfig},
            window::{WindowDelegate, WindowWrapper},
        },
    },
};

const DEMEX_APP_ID: &str = "demex";

pub mod app;
pub mod dock_window;
pub mod edit_window;
pub mod window;

#[derive(Debug, Copy, Clone)]
pub struct SingletonWindow {
    pub handle: AnyWindowHandle,
    pub is_edited: bool,
}

impl SingletonWindow {
    pub fn new(handle: AnyWindowHandle) -> Self {
        Self {
            handle,
            is_edited: false,
        }
    }
}

pub struct WindowManager {
    /// The "main" windows of the application
    dock_windows: Vec<AnyWindowHandle>,

    /// Collection of all "singleton" windows
    /// (i.e. settings, ...)
    singleton_windows: HashMap<TypeId, SingletonWindow>,

    auto_quit: bool,
}

impl WindowManager {
    pub fn new(cx: &mut App) -> Self {
        cx.on_window_closed(|cx, _| {
            let all_dock_windows_closed =
                cx.update_wm(|wm, cx| !wm.dock_windows.iter().any(|h| h.is_open(cx)));

            if !all_dock_windows_closed || !cx.wm().auto_quit {
                return;
            }

            // close al singleton windows
            cx.update_wm(|wm, cx| {
                for window in wm.singleton_windows.values() {
                    let _ = window
                        .handle
                        .update(cx, |_, window, _| window.remove_window());
                }
            });

            // // check if singleton windows are open
            // // on_window_should_close is not being called on X11
            // cx.update_wm(|wm, cx| {
            //     wm.singleton_windows.retain(|_, w| w.handle.is_active(cx));
            // });

            //             cx.update_wm(|wm, cx| {
            //                 for (idx, window) in wm
            //                     .dock_windows
            //                     .iter()
            //                     .enumerate()
            //                     .filter(|(_, h)| h.is_active(cx))
            //                     .collect::<Vec<_>>()
            //                 {
            //                     let _ = window.update(cx, |_, window, cx| {
            //                         cx.update_global(|settings: &mut DemexSettings, cx| {
            //                             settings.update_window_bounds(idx, window.window_bounds());
            //
            //                             if let Some(display_id) = window.display(cx).map(|d| d.id()) {
            //                                 settings.update_window_display_id(idx, display_id);
            //                             }
            //                         });
            //                     });
            //                 }
            //             });

            cx.quit();
        })
        .detach();

        Self {
            dock_windows: Vec::new(),
            singleton_windows: HashMap::new(),
            auto_quit: false,
        }
    }

    /// When set to true, the application is quit when any dock ("main") window is closed
    pub fn auto_quit(mut self, auto_quit: bool) -> Self {
        self.auto_quit = auto_quit;
        self
    }

    // Singleton windows
    pub fn open_singleton_window<D: WindowDelegate>(cx: &mut App, data: D::InitData) {
        let type_id = TypeId::of::<D>();

        if let Some(window) = cx.wm().singleton_windows.get(&type_id) {
            log::debug!("type name: {:?}", window.handle.root_entity_type_name());

            let window_delegate = window
                .handle
                .read(cx, |view: Entity<WindowWrapper<D>>, _| view)
                .unwrap();

            if window_delegate.read(cx).matches_data(&data) {
                cx.update_wm(|wm, cx| {
                    let _ = wm
                        .singleton_windows
                        .get(&type_id)
                        .unwrap()
                        .handle
                        .update(cx, |_, window, _| window.activate_window());
                });
                return;
            }

            // window does not match data, we need to close it
            // and reopen it

            cx.update_wm(|wm, cx| wm.request_close_singleton_window::<D>(cx, false));

            // the removal of the window handle from the singleton_windows map
            // is being deferred to avoid double writes. This means we also need to
            // defer the opening of the new window until after the window handle
            // has been removed from the singleton_windows map
            cx.defer(move |cx| {
                Self::open_singleton_window::<D>(cx, data);
            });
            return;
        }

        let window_task = WindowWrapper::open(cx, |window, cx| {
            window.on_window_should_close(cx, move |_, cx| {
                cx.update_wm(|wm, cx| wm.request_close_singleton_window::<D>(cx, false))
            });

            D::create(window, cx, data)
        });

        cx.spawn(async move |cx| -> gpui_kit::Result<()> {
            let window_handle = window_task.await?;

            cx.update(|cx| {
                cx.update_wm(|wm, _| {
                    wm.singleton_windows
                        .insert(type_id, SingletonWindow::new(window_handle.into()))
                });
            });

            Ok(())
        })
        .detach_and_log_err(cx);
    }

    pub fn set_singleton_window_edited<D: WindowDelegate>(&mut self, cx: &mut App, edited: bool) {
        let type_id = TypeId::of::<D>();
        self.singleton_windows.entry(type_id).and_modify(|sw| {
            let _ = cx.update_window(sw.handle.into(), |_, window, _| {
                window.set_window_edited(edited);
            });
            sw.is_edited = edited;
        });
    }

    pub fn is_singleton_window_edited<D: WindowDelegate>(&self) -> bool {
        let type_id = TypeId::of::<D>();
        self.singleton_windows
            .get(&type_id)
            .map(|sw| sw.is_edited)
            .unwrap_or(false)
    }

    pub fn request_close_singleton_window<D: WindowDelegate>(
        &mut self,
        cx: &mut App,
        discard_changes: bool,
    ) -> bool {
        log::debug!("handle close was called!!!");
        let type_id = TypeId::of::<D>();

        let Some(&singleton_window) = self.singleton_windows.get(&type_id) else {
            // we don't know the window, so close it
            return true;
        };

        let close_window = move |cx: &mut App| {
            cx.defer(move |cx| {
                cx.update_wm(|wm, _| wm.singleton_windows.remove(&type_id));
                singleton_window
                    .handle
                    .clone()
                    .update(cx, |_, window, _| window.remove_window())
                    .expect("should update window");
            });
        };

        if !singleton_window.is_edited || discard_changes {
            close_window(cx);
            return false;
        }

        if singleton_window.is_edited {
            let display_save_button = D::should_have_save_button(cx);

            cx.defer(move |cx| {
                let answer = singleton_window
                    .handle
                    .update(cx, |root, window, cx| {
                        let delegate = root
                            .downcast::<WindowWrapper<D>>()
                            .expect("Root view should be a WindowWrapper");

                        let window_title =
                            delegate.read_with(cx, |d, cx| d.window_title(window, cx).into());

                        let prompt_buttons_save = &[
                            PromptButton::ok("Save"),
                            PromptButton::new("Discard"),
                            PromptButton::cancel("Keep Editing"),
                        ];
                        let prompt_buttons = &[
                            PromptButton::new("Discard"),
                            PromptButton::cancel("Keep Editing"),
                        ];

                        window.prompt(
                            PromptLevel::Warning,
                            format!("{} has unsaved changes", window_title).as_str(),
                            Some("What do you want to do with the changes?"),
                            if display_save_button {
                                prompt_buttons_save
                            } else {
                                prompt_buttons
                            },
                            cx,
                        )
                    })
                    .expect("should update window");

                cx.spawn(async move |cx| {
                    let Ok(ix) = answer.await else { return };

                    singleton_window
                        .handle
                        .update(cx, move |view, window, cx| {
                            let wrapper: Entity<WindowWrapper<D>> = view
                                .downcast()
                                .expect("Root view should be a WindowWrapper");

                            match ix {
                                0 if display_save_button => {
                                    wrapper.update(cx, |wrapper, cx| {
                                        wrapper.handle_window_save(window, cx);
                                    });
                                    close_window(cx);
                                }
                                0 if !display_save_button => {
                                    wrapper.update(cx, |wrapper, cx| {
                                        wrapper.handle_window_discard(window, cx);
                                    });
                                    close_window(cx);
                                }
                                1 if display_save_button => {
                                    wrapper.update(cx, |wrapper, cx| {
                                        wrapper.handle_window_discard(window, cx);
                                    });
                                    close_window(cx);
                                }
                                2 => {}
                                _ => {}
                            }
                        })
                        .expect("should update window");
                })
                .detach();
            });
        }

        false
    }

    // Dock windows
    pub fn add_dock_windows(
        configs: Vec<(Option<DockWindowConfig>, Option<DemexWindowSettings>)>,
        cx: &AsyncApp,
    ) -> gpui_kit::Task<()> {
        cx.spawn(async move |cx| {
            for (config_idx, config) in configs.into_iter().enumerate() {
                let window_idx = cx.read_global(|this: &Self, _| this.dock_windows.len());
                let is_main = window_idx == 0 && config_idx == 0;

                let (config, settings) = config;

                let (window_handle, _) = cx
                    .update(|cx| {
                        gpui_kit::open_window(
                            DockWindowConfig::gpui_window_options(settings),
                            cx,
                            move |window, cx| {
                                window.set_window_title(
                                    format!("demex - {}", window_idx + 1).as_str(),
                                );
                                window.on_window_should_close(cx, move |window, cx| {
                                    let bounds = window.window_bounds();
                                    cx.update_global(|settings: &mut DemexSettings, cx| {
                                        settings.update_window_bounds(window_idx, bounds);

                                        if let Some(display_id) = window.display(cx).map(|d| d.id())
                                        {
                                            settings
                                                .update_window_display_id(window_idx, display_id);
                                        }
                                    });
                                    true
                                });

                                cx.new(|cx| DockWindow::new(config, is_main, window, cx))
                            },
                        )
                    })
                    .await
                    .expect("Failed to open dock window");

                cx.update(|cx| {
                    cx.update_wm(|wm, _| {
                        wm.dock_windows.push(window_handle);
                    });
                });
            }
        })
    }

    pub fn reset_dock_window_configs(&mut self, cx: &mut App) {
        for &handle in self.dock_windows.iter() {
            let _ = Self::update_dock_window(handle, cx, |dock_window, window, cx| {
                dock_window.reset_config(window, cx);
            });
        }
    }

    pub fn update_dock_window_configs(
        &mut self,
        cx: &mut App,
        configs: impl IntoIterator<Item = DockWindowConfig>,
    ) {
        let mut configs = configs.into_iter();

        for &handle in self.dock_windows.iter() {
            let config = configs.next();

            let _ = Self::update_dock_window(handle, cx, |dock_window, window, cx| {
                if let Some(config) = config {
                    dock_window.update_config(config, window, cx);
                } else {
                    dock_window.reset_config(window, cx);
                }
            });
        }
    }

    fn dock_window_entity(handle: AnyWindowHandle, cx: &App) -> Option<Entity<DockWindow>> {
        let root_entity = handle.read(cx, |view: Entity<Root>, _| view).ok()?;
        root_entity
            .read(cx)
            .view()
            .clone()
            .downcast::<DockWindow>()
            .ok()
    }

    fn read_dock_window<'a>(handle: AnyWindowHandle, cx: &'a App) -> Option<&'a DockWindow> {
        Self::dock_window_entity(handle, cx).map(|v| v.read(cx))
    }

    pub fn update_dock_window<R>(
        handle: AnyWindowHandle,
        cx: &mut App,
        update: impl FnOnce(&mut DockWindow, &mut Window, &mut Context<DockWindow>) -> R,
    ) -> gpui_kit::Result<R> {
        let dock_window = Self::dock_window_entity(handle, cx)
            .ok_or_else(|| anyhow::anyhow!("Dock window entity not found"))?;
        handle.update(cx, |_, window, cx| {
            dock_window.update(cx, |dock_window, cx| update(dock_window, window, cx))
        })
    }

    pub fn main_dock_window<'a>(&'a self, cx: &'a App) -> (AnyWindowHandle, &'a DockWindow) {
        let handle = self.dock_windows[0];
        (
            handle,
            Self::read_dock_window(handle, cx).expect("Main dock window should exist"),
        )
    }

    pub fn dock_window_for<'a>(window: AnyWindowHandle, cx: &'a App) -> Option<Entity<DockWindow>> {
        Self::dock_window_entity(window, cx)
    }

    pub fn main_dock_window_handle_mut(&mut self) -> &mut AnyWindowHandle {
        &mut self.dock_windows[0]
    }

    pub fn update_main_dock_window<'a, R>(
        &mut self,
        cx: &'a mut App,
        update: impl FnOnce(&mut DockWindow, &mut Window, &mut Context<DockWindow>) -> R,
    ) -> gpui_kit::Result<R> {
        let handle = self.dock_windows[0];
        Self::update_dock_window(handle, cx, update)
    }

    pub fn dock_windows<'a>(
        &'a self,
        cx: &'a App,
    ) -> impl Iterator<Item = (AnyWindowHandle, &'a DockWindow)> {
        self.dock_windows.iter().map(|&handle| {
            (
                handle,
                Self::read_dock_window(handle, cx).expect("Dock window should exist"),
            )
        })
    }

    pub fn dock_window_configs<'a>(
        &'a self,
        cx: &'a App,
    ) -> impl Iterator<Item = DockWindowConfig> {
        self.dock_windows(cx).map(|(_, dw)| dw.dump_config(cx))
    }

    pub fn focus_panel(&mut self, panel_name: &str, cx: &mut App) -> bool {
        self.dock_windows
            .iter()
            .find(|&&handle| {
                Self::update_dock_window(handle, cx, |dw, window, cx| {
                    dw.focus_panel(panel_name, window, cx)
                })
                .is_ok()
            })
            .is_some()
    }
}

impl WindowManager {
    pub fn push_notifcation(&mut self, notification: impl Into<Notification>, cx: &mut App) {
        let wh = self.main_dock_window_handle_mut().clone();
        let notification = notification.into();

        cx.defer(move |cx| {
            wh.update(cx, |_, window, cx| {
                window.push_notification(notification, cx);
            })
            .inspect_err(|err| log::error!("{}", err))
            .expect("Should push notification");
        });
    }

    pub fn push_success(&mut self, success: impl Into<SharedString>, cx: &mut App) {
        self.push_notifcation(Notification::success(success), cx);
    }

    pub fn push_error(&mut self, error: impl Into<SharedString>, cx: &mut App) {
        self.push_notifcation(Notification::error(error), cx);
    }

    pub fn inspect_error<R, E: std::fmt::Display>(
        result: Result<R, E>,
        prefix: &str,
        cx: &mut App,
    ) -> Result<R, E> {
        result.inspect_err(|err| {
            let err = format!("{}{}", prefix, err);
            cx.defer(|cx| cx.update_wm(|wm, cx| wm.push_error(err, cx)));
        })
    }

    pub fn handle_error<E: std::fmt::Display>(prefix: &str) -> impl Fn(&E, &mut App) {
        move |err, cx| {
            let err = format!("{}{}", prefix, err);
            cx.defer(|cx| cx.update_wm(|wm, cx| wm.push_error(err, cx)));
        }
    }
}

impl Global for WindowManager {}
