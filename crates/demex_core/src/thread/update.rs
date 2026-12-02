use std::{
    collections::HashMap,
    sync::{Arc, mpsc},
    time,
};

use arc_swap::ArcSwap;
use demex_dmx::DemexDmxInputEvent;

use crate::{
    ActionIssuer, ActionQueue, ActionRunResult, ComponentHandle, DeferredActionRunArgs,
    ExecutorPool, FixtureSelectorContext, FrontendEvent, FrontendHandle,
    FrontendQueryHandlerPayload, PresetPool, UpdateCtx,
    engine::state::DemexEngineState,
    event::DemexEvent,
    fixture::{FixturePath, Patch},
    input::{DemexInputDeviceHandler, device::DemexInputDeviceConfig},
    master::MasterHandler,
    pipeline::{FixtureState, Pipeline, PipelineQueueEntry},
    pool::{PoolItem, PoolType},
    show::DemexShowRef,
    syntax::{Lexer, Parser},
    thread::{
        DemexThreadDelegate,
        output::{MAX_OUTPUT_FPS, MIN_OUTPUT_FRAME_TIME},
    },
    timing::TimingHandler,
    utils::profiling::Profiler,
};

const UPDATE_THREAD_ITS: f64 = MAX_OUTPUT_FPS * 2.0;

pub struct UpdateThread {
    frontend_handle: FrontendHandle,

    action_queue: ComponentHandle<ActionQueue>,

    // Pools
    preset_pool: PresetPool,
    updatable_handler: ExecutorPool,
    timing_handler: TimingHandler,

    master_handler: MasterHandler,
    patch: Arc<ArcSwap<Patch>>,

    value_queue_tx: mpsc::Sender<PipelineQueueEntry>,
    output_event_rx: mpsc::Receiver<DemexDmxInputEvent>,

    command_input: Arc<ArcSwap<String>>,

    update_ctx: UpdateCtx,

    input_device_handler: DemexInputDeviceHandler,

    last_output_send: Option<time::Instant>,

    pipeline: Pipeline,
    state: DemexEngineState,
}

impl UpdateThread {
    pub fn new(
        frontend_handle: FrontendHandle,

        action_queue: ComponentHandle<ActionQueue>,
        value_queue_tx: mpsc::Sender<PipelineQueueEntry>,
        output_event_rx: mpsc::Receiver<DemexDmxInputEvent>,
        command_input: Arc<ArcSwap<String>>,

        mut preset_pool: PresetPool,
        mut updatable_handler: ExecutorPool,
        mut timing_handler: TimingHandler,

        input_device_configs: Vec<DemexInputDeviceConfig>,
        patch: Arc<ArcSwap<Patch>>,
    ) -> (
        Self,
        HashMap<FixturePath, FixtureState>,
        HashMap<PoolType, Vec<PoolItem>>,
    ) {
        let mut pipeline = Pipeline::new(patch.load().fixtures());
        let fixture_states = pipeline.fixtures().clone();

        let mut master_handler = MasterHandler::new(&preset_pool);

        let mut update_ctx = UpdateCtx::new();
        let loaded_patch = patch.load();

        // TODO: input device init state
        let args = DeferredActionRunArgs {
            patch: &loaded_patch,
            pipeline: &mut pipeline,
            preset_pool: &mut preset_pool,
            executor_pool: &mut updatable_handler,
            timing_handler: &mut timing_handler,
            master_handler: &mut master_handler,
            fixture_selector_context: FixtureSelectorContext::new(&None),
            ctx: &mut update_ctx,
        }
        .into_action(time::Instant::now());

        let input_devices = input_device_configs
            .into_iter()
            .filter_map(|config| {
                config
                    .into_device(&args)
                    .inspect_err(|err| log::error!("Failed to init device: {}", err))
                    .ok()
            })
            .collect();
        let input_device_handler = DemexInputDeviceHandler::new(input_devices);

        let show = DemexShowRef {
            preset_pool: &preset_pool,
            executor_pool: &updatable_handler,
            timing_handler: &timing_handler,
            input_device_handler: &input_device_handler,
            master_handler: &master_handler,
            patch: &patch.load(),
        };
        let pools = PoolType::all()
            .into_iter()
            .filter_map(|pool_type| {
                show.get_pool(pool_type)
                    .get_all(pool_type)
                    .ok()
                    .map(|items| (pool_type, items))
            })
            .collect::<HashMap<_, _>>();

        let state = DemexEngineState::default();

        let s = Self {
            frontend_handle,
            action_queue,
            preset_pool,
            updatable_handler,
            timing_handler,
            master_handler,
            patch,

            value_queue_tx,
            output_event_rx,

            command_input,

            update_ctx,

            input_device_handler,

            last_output_send: None,

            pipeline,
            state,
        };

        (s, fixture_states, pools)
    }
}

impl DemexThreadDelegate for UpdateThread {
    type ThreadMessage = ();

    fn name() -> &'static str {
        "demex-update"
    }

    fn its() -> f64 {
        UPDATE_THREAD_ITS
    }

    fn update(&mut self, thread: &mut super::DemexThread<Self>) -> bool {
        let mut profiler = Profiler::default();

        for _ in thread.handle_messages() {}
        if thread.should_stop() {
            return true;
        }

        let mut patch = self.patch.load();

        profiler.start("action handling");
        // Handle queued actions
        // TODO: maybe limit amount of actions per frame
        for action in self.action_queue.lock_write().inner_mut().drain(..) {
            let args = DeferredActionRunArgs {
                pipeline: &mut self.pipeline,
                preset_pool: &mut self.preset_pool,
                fixture_selector_context: FixtureSelectorContext::new(
                    &self.state.fixture_selection,
                ),
                executor_pool: &mut self.updatable_handler,
                timing_handler: &mut self.timing_handler,
                master_handler: &mut self.master_handler,
                patch: &patch,
                ctx: &mut self.update_ctx,
            };

            match action.run(args) {
                Ok(result) => {
                    if action.issuer != ActionIssuer::Ui {
                        log::debug!("Action run result: {:?}", result);
                    }

                    match result {
                        ActionRunResult::UpdateFixtureSelection(selection) => {
                            self.state.fixture_selection =
                                selection.clone().map(|sel| sel.selection);
                            let _ = self.frontend_handle.send(FrontendEvent::DemexEvent(
                                DemexEvent::FixtureSelectionChanged(selection),
                            ));
                        }
                        ActionRunResult::UpdateHighlight(highlight) => {
                            let _ = self.frontend_handle.send(FrontendEvent::DemexEvent(
                                DemexEvent::HighlightChanged(highlight),
                            ));
                        }
                        ActionRunResult::UpdatePatch(new_patch) => {
                            self.patch.store(Arc::new(new_patch.clone()));
                            patch = self.patch.load();

                            // make the fixture state handler generate default states for the new fixtures
                            self.pipeline.insert_new_fixtures(&patch);

                            let _ = self
                                .frontend_handle
                                .send(FrontendEvent::PatchUpdate(new_patch));
                        }
                        ActionRunResult::Assign(assignment) => {
                            if let Err(err) = self.input_device_handler.assign(assignment) {
                                let _ = self
                                    .frontend_handle
                                    .send(FrontendEvent::Error(err.to_string()));
                            }
                        }
                        ActionRunResult::AssignMultiple(assignments) => {
                            for assignment in assignments {
                                if let Err(err) = self.input_device_handler.assign(assignment) {
                                    let _ = self
                                        .frontend_handle
                                        .send(FrontendEvent::Error(err.to_string()));
                                }
                            }
                        }
                        ActionRunResult::Unassign(unassignment) => {
                            if let Err(err) = self.input_device_handler.unassign(unassignment) {
                                let _ = self
                                    .frontend_handle
                                    .send(FrontendEvent::Error(err.to_string()));
                            }
                        }
                        ActionRunResult::GroupFixturesChanges(_)
                        | ActionRunResult::GroupAdded(_)
                        | ActionRunResult::GroupsRemoved(_) => {
                            self.master_handler.invalidate_cache(&self.preset_pool);
                        }
                        ActionRunResult::VisibleEncoderAttributesChanged(encoder_attributes) => {
                            self.state.visible_encoder_attributes = encoder_attributes;
                        }
                        ActionRunResult::Info(info) => {
                            let _ = self.frontend_handle.send(FrontendEvent::Info(info));
                        }
                        ActionRunResult::Warn(warn) => {
                            let _ = self.frontend_handle.send(FrontendEvent::Warn(warn));
                        }
                        ActionRunResult::Lock => {
                            let _ = self.frontend_handle.send(FrontendEvent::Lock);
                        }
                        ActionRunResult::Save => {
                            let _ = self.frontend_handle.send(FrontendEvent::Save);
                        }

                        ActionRunResult::Default => {}
                    }
                }
                Err(err) => {
                    let _ = self
                        .frontend_handle
                        .send(FrontendEvent::Error(err.to_string()));
                    log::warn!("Failed to run action: {}", err);
                }
            }
        }

        profiler.start("dmx input events");
        for event in self.output_event_rx.try_iter() {
            match event {
                DemexDmxInputEvent::Timecode {
                    packet,
                    timecode_slot,
                } => {
                    self.timing_handler
                        .handle_timecode_packet(timecode_slot, packet);
                }
            }
        }

        profiler.start("timecode update");
        self.timing_handler.update_running_timecodes(
            &mut self.update_ctx,
            &self.preset_pool,
            &mut self.updatable_handler,
        );

        profiler.start("speed master update");
        self.timing_handler.update_speedmasters();

        profiler.start("output values update");
        let mut updated_output_values = HashMap::new();
        let _ = self
            .pipeline
            .update_output_values(
                &patch,
                &self.preset_pool,
                &self.updatable_handler,
                &self.timing_handler,
                &mut updated_output_values,
            )
            .inspect_err(|err| log::error!("Failed to update fixture handler: {}", err));

        profiler.start("output values submit");
        // the update thread is running much faster than the output thread.
        // so we only need to submit output values at the same rate as the output thread.
        if self.last_output_send.is_none()
            || self.last_output_send.unwrap().elapsed().as_secs_f64() >= MIN_OUTPUT_FRAME_TIME
        {
            self.last_output_send = Some(time::Instant::now());

            let _ = self
                .pipeline
                .submit_output_values(
                    &self.value_queue_tx,
                    &patch,
                    &self.preset_pool,
                    &self.timing_handler,
                    &mut self.master_handler,
                )
                .inspect_err(|err| log::error!("Failed to submit output values: {}", err));
        }

        profiler.start("executors update");
        self.updatable_handler.update_executors(
            &mut self.update_ctx,
            &patch,
            &mut self.pipeline,
            &self.preset_pool,
            &self.timing_handler,
        );

        profiler.start("input device handler update");
        let _ = self
            .input_device_handler
            .update(
                &mut self.update_ctx,
                &patch,
                FixtureSelectorContext::new(&mut self.state.fixture_selection),
                &mut self.action_queue.lock_write(),
                |str_to_append| {
                    // optimistically update the command input.
                    // The frontend will take some time to process the `AppendToCommandInput` event.
                    // We also update the command input locally to avoid e.g. double insertion of fader ids
                    self.command_input.swap(Arc::new(str_to_append.clone()));

                    let _ = self
                        .frontend_handle
                        .send(FrontendEvent::AppendToCommandInput(str_to_append));
                },
                || {
                    let command_input = self.command_input.load();
                    let tokens = Lexer::new(&command_input).tokenize().ok()?;
                    Parser::new(&tokens).parse().err()
                },
                &self.state.visible_encoder_attributes,
            )
            .inspect_err(|err| log::warn!("Failed to update input device handler: {}", err));

        profiler.start("ui update");
        self.frontend_handle
            .send_many(self.update_ctx.drain_events());

        if !updated_output_values.is_empty() {
            let _ = self
                .frontend_handle
                .send(FrontendEvent::FixtureValuesUpdate(updated_output_values));
        }

        // handle ui requests
        let handler_payload = FrontendQueryHandlerPayload {
            patch: &patch,
            stats: thread.stats(),
            show: DemexShowRef {
                preset_pool: &self.preset_pool,
                executor_pool: &self.updatable_handler,
                timing_handler: &self.timing_handler,
                input_device_handler: &self.input_device_handler,
                master_handler: &self.master_handler,
                patch: &patch,
            },
            state: &self.state,
        };
        self.frontend_handle.handle_all_queries(handler_payload);

        // send tick state
        // let tick_state = DemexEngineTickState {};
        // let _ = event_bus_tx.send(FrontendEvent::TickStateUpdate(tick_state));

        /*
        let result = profiler.end();
        log::info!("Profiling result: {}", result);
        */

        false
    }
}
