use std::{
    sync::{Arc, mpsc},
    time,
};

use arc_swap::ArcSwap;
use gdtf::fixture_type::FixtureType;
use itertools::Itertools;
use parking_lot::Mutex;

use crate::{
    Action, ActionIssuer, ActionQueue, ComponentHandle, EngineHandle, FrontendHandle,
    engine::state::DemexEngineState,
    fixture::{FixtureChannelFunctionKind, Patch, SerializablePatch},
    frontend::{
        ExecutorSequenceQuery, FixtureNameQuery, FrontendEvent, FrontendQueryDispatcher,
        FrontendQueryHandler, FrontendState, FrontendStateQuery, KeyframeEffectQuery,
        ObjectPropertyQuery, PoolItemQuery, SequenceCueQuery, SequenceQuery, ShowQuery,
        ThreadStatsQuery,
    },
    pipeline::DmxMultiverse,
    show::DemexShow,
    syntax::{Lexer, ParseError, Parser},
    thread::{
        DemexThread, DemexThreadHandle, debug::DebugThread, output::OutputThread,
        update::UpdateThread,
    },
    utils::thread::DemexThreadStatsHandler,
};

pub mod error;
pub mod state;

pub struct DemexEngine {
    debug_thread: Option<DemexThreadHandle<DebugThread>>,
    stats: ComponentHandle<DemexThreadStatsHandler>,

    patch: Arc<ArcSwap<Patch>>,
    state: ComponentHandle<DemexEngineState>,
    action_queue: ComponentHandle<ActionQueue>,

    command_input: Arc<ArcSwap<String>>,

    frontend_event_tx: mpsc::Sender<FrontendEvent>,

    update_thread: Option<DemexThreadHandle<UpdateThread>>,
    output_thread: Option<DemexThreadHandle<OutputThread>>,

    should_profile: bool,
}

impl DemexEngine {
    pub fn new(
        event_bus_tx: mpsc::Sender<FrontendEvent>,
        command_input: Arc<ArcSwap<String>>,
        start_debug: bool,
        should_profile: bool,
    ) -> Self {
        let stats = ComponentHandle::create_default();

        let s = Self {
            debug_thread: start_debug
                .then(|| DemexThread::start(DebugThread::default(), stats.clone())),
            stats,
            action_queue: ComponentHandle::create_default(),
            state: ComponentHandle::create_default(),
            frontend_event_tx: event_bus_tx,
            command_input,
            patch: Arc::new(ArcSwap::from_pointee(Patch::default())),
            update_thread: None,
            output_thread: None,
            should_profile,
        };

        s
    }
}

impl DemexEngine {
    pub fn load_show(&mut self, show: DemexShow, fixture_types: Vec<FixtureType>) -> EngineHandle {
        self.stop_threads();

        let patch = Self::build_patch(show.patch, fixture_types);
        self.patch.store(Arc::new(patch.clone()));

        let speedmaster_values = show.timing_handler.speed_master_values().clone();

        let (tx, rx) = mpsc::channel();
        let mut query_handler = FrontendQueryHandler::new(rx);
        let query_dispatcher = FrontendQueryDispatcher::new(tx);

        self.register_query_handlers(&mut query_handler);

        let frontend_handle = FrontendHandle {
            event_tx: self.frontend_event_tx.clone(),
            query_handler,
        };

        let multiverse = Arc::new(Mutex::new(DmxMultiverse::default()));
        let (output_event_tx, output_event_rx) = mpsc::channel();

        let (update_thread_delegate, fixture_states, pools) = UpdateThread::new(
            frontend_handle,
            self.action_queue.clone(),
            output_event_rx,
            self.command_input.clone(),
            show.preset_pool,
            show.executor_pool,
            show.timing_handler,
            multiverse.clone(),
            show.input_device_configs,
            self.patch.clone(),
            self.should_profile,
        );
        let update_thread = DemexThread::start(update_thread_delegate, self.stats());
        self.update_thread = Some(update_thread);

        let output_thread = DemexThread::start(
            OutputThread::new(&patch, output_event_tx, multiverse),
            self.stats(),
        );
        self.output_thread = Some(output_thread);

        let frontend_state = FrontendState {
            fixture_selection: self.state.read(|s| s.fixture_selection.clone()),
            fixture_states,
            speedmasters: speedmaster_values,
            pools,
            patch,
        };

        EngineHandle {
            dispatcher: query_dispatcher,
            state: frontend_state,
        }
    }

    fn build_patch(patch: SerializablePatch, fixture_types: Vec<FixtureType>) -> Patch {
        let start = time::Instant::now();
        log::debug!("Building patch...");

        let patch = patch.into_patch(fixture_types);

        log::debug!("Patch built in {:?}", start.elapsed());
        log::debug!("Built {} fixtures", patch.fixtures().count());

        if cfg!(debug_assertions) {
            log::debug!(
                "DMX Map: {:#?}",
                patch.dmx_map.iter().sorted_by_key(|(address, _)| *address)
            );

            for fixture in patch.fixtures() {
                log::debug!("{} {}", fixture.path(), fixture.name());
                for (attr, cf) in fixture.channel_functions() {
                    log::debug!(
                        "\t{} (initial={:?}, highlight={:?}) {}",
                        attr,
                        cf.initial,
                        cf.highlight,
                        match cf.kind() {
                            FixtureChannelFunctionKind::Physical {
                                addresses,
                                dmx_channel_ix,
                            } => format!(
                                "{} ({})",
                                addresses
                                    .iter()
                                    .map(|addr| format!("{}.{}", addr.universe, addr.channel))
                                    .join(", "),
                                dmx_channel_ix
                            ),
                            FixtureChannelFunctionKind::Virtual { .. } => "Virtual".to_string(),
                        }
                    );
                }
                log::debug!("");
            }
        }

        patch
    }

    fn stop_threads(&mut self) {
        if let Some(update_thread) = self.update_thread.take() {
            update_thread
                .stop_and_join()
                .expect("Should stop update thread");
        }

        if let Some(output_thread) = self.output_thread.take() {
            output_thread
                .stop_and_join()
                .expect("Should stop output thread");
        }
    }

    pub fn stop(mut self) {
        self.stop_threads();
        if let Some(debug_thread) = self.debug_thread.take() {
            debug_thread
                .stop_and_join()
                .expect("Should stop debug thread");
        }
    }

    fn register_query_handlers(&self, handler: &mut FrontendQueryHandler) {
        handler.register::<FixtureNameQuery>();
        handler.register::<FrontendStateQuery>();
        handler.register::<ThreadStatsQuery>();
        handler.register::<ShowQuery>();

        handler.register::<PoolItemQuery>();
        handler.register::<ObjectPropertyQuery>();

        handler.register::<SequenceQuery>();
        handler.register::<SequenceCueQuery>();
        handler.register::<ExecutorSequenceQuery>();

        handler.register::<KeyframeEffectQuery>();
    }

    pub fn parse_command(&self, command: &str) -> Result<Action, ParseError> {
        let mut lexer = Lexer::new(command);
        let tokens = lexer.tokenize().map_err(ParseError::TokenizationError)?;

        let mut parser = Parser::new(&tokens);
        parser.parse()
    }

    pub fn exec_command(&self, command: &str) -> Result<(), Box<dyn std::error::Error>> {
        let now = std::time::Instant::now();

        let action = self.parse_command(command)?;

        self.action_queue()
            .write(|action_queue| action_queue.enqueue_at(action, now, ActionIssuer::Command));

        Ok(())
    }

    pub fn exec_ui(&self, action: Action) {
        self.action_queue()
            .write(|action_queue| action_queue.enqueue_now(action, ActionIssuer::Ui));
    }

    #[inline]
    pub fn action_queue(&self) -> ComponentHandle<ActionQueue> {
        self.action_queue.clone()
    }

    #[inline]
    pub fn state(&self) -> ComponentHandle<DemexEngineState> {
        self.state.clone()
    }

    #[inline]
    pub fn stats(&self) -> ComponentHandle<DemexThreadStatsHandler> {
        self.stats.clone()
    }

    #[inline]
    pub fn read_patch(&self) -> Arc<Patch> {
        self.patch.load_full()
    }
}
