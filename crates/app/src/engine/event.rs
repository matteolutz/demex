/*
 *
 * This file has been modified from its original version.
 * Original: https://github.com/BaukeWestendorp/radiant
 * License: Apache 2.0 - https://github.com/BaukeWestendorp/radiant/blob/main/LICENCE
 *
 */

use gpui_kit::{
    AsyncApp, Entity, EventEmitter, Task, component::notification::Notification, prelude::*,
};
use std::{sync::mpsc, time::Duration};

use demex_core::{FrontendEvent, event::DemexEvent};

use crate::{engine::state::DemexUiState, ui2::wm::app::WindowManagerAsyncAppExt};

pub struct DemexEventHandler {
    _tasks: Vec<Task<()>>,
}

impl EventEmitter<DemexEvent> for DemexEventHandler {}

impl DemexEventHandler {
    pub fn new(event_rx: mpsc::Receiver<FrontendEvent>, cx: &mut gpui_kit::Context<Self>) -> Self {
        let _tasks = vec![cx.spawn(async move |event_handler, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;

                let Some(event_handler) = event_handler.upgrade() else {
                    continue;
                };

                for event in event_rx.try_iter() {
                    Self::handle_comm_event(&event_handler, event, cx);
                }
            }
        })];

        Self { _tasks }
    }
}

impl DemexEventHandler {
    fn handle_comm_event(event_handler: &Entity<Self>, event: FrontendEvent, cx: &mut AsyncApp) {
        match event {
            FrontendEvent::DemexEvent(event) => Self::handle_event(event_handler, event, cx),
            FrontendEvent::AppendToCommandInput(str_to_append) => {
                cx.update(|cx| {
                    DemexUiState::update_command_input_state(cx, |input_state, cx| {
                        input_state.append(str_to_append, cx)
                    });
                });
            }
            FrontendEvent::Info(info) => {
                let _ = cx.update_wm(|wm, cx| wm.push_notifcation(Notification::info(info), cx));
            }
            FrontendEvent::Warn(warn) => {
                let _ = cx.update_wm(|wm, cx| wm.push_notifcation(Notification::warning(warn), cx));
            }
            FrontendEvent::Error(err) => {
                let _ = cx.update_wm(|wm, cx| wm.push_notifcation(Notification::error(err), cx));
            }
            FrontendEvent::PatchUpdate(patch) => {
                let _ = cx.update_global(|ui_state: &mut DemexUiState, cx| {
                    ui_state.update_patch(patch, cx);
                });
            }
            FrontendEvent::Tick(tick_state) => {
                cx.update_global(|ui_state: &mut DemexUiState, cx| {
                    ui_state.update_from_tick(tick_state, cx);
                });
            }
            FrontendEvent::FixtureValuesUpdate(fixture_values) => {
                cx.update_global(|ui_state: &mut DemexUiState, cx| {
                    ui_state.update_fixture_values(fixture_values, cx);
                });
            }
            FrontendEvent::ProgrammerValuesUpdate(programmer_values) => {
                cx.update_global(|ui_state: &mut DemexUiState, cx| {
                    ui_state.update_programmer_values(programmer_values, cx);
                });
            }
            _ => todo!("Lock and Save"),
        }
    }

    fn handle_event(event_handler: &Entity<Self>, event: DemexEvent, cx: &mut AsyncApp) {
        cx.update_global(|ui_state: &mut DemexUiState, cx| {
            ui_state.update_from_event(event.clone(), cx);
        });

        cx.update_entity(&event_handler, |_, cx| cx.emit(event));
    }
}
