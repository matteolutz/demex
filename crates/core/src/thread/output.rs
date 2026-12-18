use std::{
    sync::{Arc, mpsc},
    time,
};

use demex_dmx::{DemexDmxInputEvent, DemexDmxOutput, DemexDmxOutputTrait};
use parking_lot::Mutex;

use crate::{fixture::Patch, pipeline::DmxMultiverse, thread::DemexThreadDelegate};

/// The maximum output frames per second.
pub const MAX_OUTPUT_FPS: f64 = 30.0;

/// The minimum output frames per second.
/// When no universes are dirty, the output thread
/// will output at this rate.
pub const MIN_OUTPUT_FPS: f64 = 10.0;

pub struct OutputThread {
    multiverse: Arc<Mutex<DmxMultiverse>>,

    outputs: Vec<DemexDmxOutput>,
}

impl OutputThread {
    pub fn new(
        patch: &Patch,
        output_event_tx: mpsc::Sender<DemexDmxInputEvent>,
        multiverse: Arc<Mutex<DmxMultiverse>>,
    ) -> Self {
        let outputs = patch
            .output_configs()
            .iter()
            .map(|config| {
                DemexDmxOutput::from_config(
                    config.clone(),
                    output_event_tx.clone(),
                    demex_headless::id::DemexProtoDeviceId::Controller,
                )
            })
            .collect::<Vec<_>>();

        Self {
            multiverse,
            outputs,
        }
    }
}

impl DemexThreadDelegate for OutputThread {
    type ThreadMessage = ();

    fn name() -> &'static str {
        "demex-output"
    }

    fn fps() -> f64 {
        MAX_OUTPUT_FPS
    }

    fn update(&mut self, thread: &mut super::DemexThread<Self>) -> bool {
        for _ in thread.handle_messages() {}
        if thread.should_stop() {
            return true;
        }

        let multiverse = self.multiverse.lock().clone();

        let elapsed = thread.last_user_update().elapsed().as_secs_f64();
        let should_force = elapsed > (1.0 / MIN_OUTPUT_FPS);

        for (universe, data, is_dirty) in multiverse.universes() {
            if !is_dirty && !should_force {
                continue;
            }

            for output in self.outputs.iter_mut() {
                let _ = output.send(universe, data);
            }
        }

        if should_force || multiverse.num_dirty_universes() > 0 {
            *thread.last_user_update() = time::Instant::now();
        }

        false
    }
}
