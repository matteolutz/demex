mod tracking;
use tracking::FixtureTrackingTable;

use crate::{PresetPool, executor::runtime::state::ExecutorState, sequence::cue::CueIdx};

mod state;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct ExecutorRuntime {
    /// Id of the sequence that this runtime is for
    sequence_id: u32,

    /// The tracking table for the sequence
    #[serde(skip)]
    tracking: FixtureTrackingTable,

    /// The current state of the executor
    #[serde(skip)]
    state: ExecutorState,
}

impl ExecutorRuntime {
    pub fn go_to(&mut self, cue_idx: CueIdx, preset_pool: &PresetPool, at: std::time::Instant) {
        let Ok(seq) = preset_pool.get_sequence(self.sequence_id) else {
            return;
        };

        let Ok(current_cue_idx) = seq.find_cue_idx(cue_idx) else {
            return;
        };

        self.state.go_to(current_cue_idx, at);
        self.tracking.rebuild(current_cue_idx, seq);
    }
}
