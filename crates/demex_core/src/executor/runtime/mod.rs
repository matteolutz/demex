use crate::{
    AttributeValue, PresetPool, fixture::FixturePath, gdtf::Attribute, sequence::cue::CueIdx,
    timing::TimingHandler,
};

mod tracking;
use tracking::FixtureTrackingTable;

mod state;
use state::ExecutorState;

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
    pub fn start(&mut self, at: std::time::Instant) {
        self.state.start(at);
    }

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

    pub fn update(&mut self, preset_pool: &PresetPool, at: std::time::Instant) {
        let Ok(seq) = preset_pool.get_sequence(self.sequence_id) else {
            return;
        };

        self.state.update(seq, at);
        self.tracking.handle_done_cues(self.state.clear_done_cues());
    }

    pub fn attribute_value(
        &self,
        fixture_path: &FixturePath,
        attribute: &Attribute,
        preset_pool: &PresetPool,
        timing_handler: &TimingHandler,
    ) -> Option<AttributeValue> {
        let seq = preset_pool.get_sequence(self.sequence_id).ok()?;

        // TODO: check for cue out

        if !self.state.is_running() {
            return None;
        }

        let cues = self.tracking.cues_for(fixture_path, attribute)?;

        let mut value = AttributeValue::default();
        for cue_idx in cues {
            let Some(active_cue) = self.state.active_cue(cue_idx) else {
                continue;
            };

            let Some(cue_value) = active_cue.attribute_value(
                seq,
                fixture_path,
                attribute,
                preset_pool,
                timing_handler,
            ) else {
                continue;
            };

            value = value.mix(cue_value, active_cue.fade);
        }

        Some(value)
    }
}
