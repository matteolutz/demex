use crate::{
    AttributeValue, PresetPool,
    event::{DemexExecutorUpdateEvent, ExecutorUpdateCtx},
    fixture::FixturePath,
    gdtf::Attribute,
    sequence::{Sequence, cue::CueIdx},
    timing::TimingHandler,
};

mod tracking;
use itertools::{Itertools, Position};
use tracking::FixtureTrackingTable;

mod state;
pub use state::ActiveCue;
use state::ExecutorState;

/*
 * TODO: Create sort of a double buffering system for the tracking table,
 * so when going to a cue that is before the current cue, we rebuild the tracking
 * table for the new cue on the back buffer, and then fade between the values of
 * the two tracking tables. Once the fade is complete, we can swap the back buffer
 * to the front buffer and continue from there.
 */
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ExecutorRuntime {
    /// Id of the sequence that this runtime is for
    pub(crate) sequence_id: u32,

    /// The tracking table for the sequence
    #[serde(skip)]
    tracking: FixtureTrackingTable,

    /// The current state of the executor
    #[serde(skip)]
    state: ExecutorState,
}

impl ExecutorRuntime {
    pub fn new(sequence_id: u32) -> Self {
        Self {
            sequence_id,
            tracking: FixtureTrackingTable::default(),
            state: ExecutorState::default(),
        }
    }
}

impl ExecutorRuntime {
    pub fn is_active(&self) -> bool {
        !self.state.is_stopped()
    }

    fn rebuild_tracking(&mut self, seq: &Sequence) {
        if let Some(current_cue) = self.state.current_cue() {
            self.tracking.rebuild(current_cue.cue_idx, seq);
        }
    }

    pub fn start(&mut self, preset_pool: &PresetPool, at: std::time::Instant) {
        let Some(seq) = preset_pool.get_sequence(self.sequence_id).ok() else {
            return;
        };

        self.state.start(at);
        self.rebuild_tracking(seq);
    }

    pub fn stop(&mut self) {
        self.state.stop();
        self.tracking.clear();
    }

    pub fn go_to(&mut self, cue_idx: CueIdx, preset_pool: &PresetPool, at: std::time::Instant) {
        let Ok(seq) = preset_pool.get_sequence(self.sequence_id) else {
            return;
        };

        let Ok(current_cue_idx) = seq.find_cue_idx(cue_idx) else {
            return;
        };

        self.state.go_to(current_cue_idx, at);
        self.rebuild_tracking(seq);
    }

    pub fn go(&mut self, preset_pool: &PresetPool, at: std::time::Instant) {
        let Ok(seq) = preset_pool.get_sequence(self.sequence_id) else {
            return;
        };

        self.state.go(seq, at);
        self.rebuild_tracking(seq);
    }

    pub fn go_to_out(&mut self, at: std::time::Instant) {
        self.state.go_to_out(at);
    }

    fn emit_activated_cues(&mut self, mut ctx: ExecutorUpdateCtx) {
        for (cue_idx, cue_actived) in self.state.clear_activated_cues() {
            ctx.emit(DemexExecutorUpdateEvent::CueActivate(cue_idx, cue_actived));
        }
    }

    pub fn update(
        &mut self,
        ctx: ExecutorUpdateCtx,
        preset_pool: &PresetPool,
        at: std::time::Instant,
    ) {
        let Ok(seq) = preset_pool.get_sequence(self.sequence_id) else {
            return;
        };

        self.state.update(seq, at);

        // handle any activated cues
        self.emit_activated_cues(ctx);

        self.tracking.handle_done_cues(self.state.clear_done_cues());

        // if the cached cue_idx in the tracking table hasn't changed, we won't rebuild the table
        self.rebuild_tracking(seq);
    }

    pub fn attribute_value(
        &self,
        fixture_path: &FixturePath,
        attribute: &Attribute,
        preset_pool: &PresetPool,
        timing_handler: &TimingHandler,
    ) -> Option<AttributeValue> {
        if self.state.is_stopped() {
            return None;
        }

        let seq = preset_pool.get_sequence(self.sequence_id).ok()?;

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

        // if we are in wrapping, mix in the wrapping value for each attribute
        if let Some(wrapping) = self.state.wrapping() {
            value = wrapping.mix_wrapping_value(
                value,
                seq,
                fixture_path,
                attribute,
                preset_pool,
                timing_handler,
            );
        }

        // if we are in CueOut, fade into a `Home` value for each
        // attribute
        if let Some(cue_out_fade) = self.state.cue_out_fade() {
            value = value.mix(AttributeValue::default(), cue_out_fade);
        }

        Some(value)
    }

    pub fn active_fading_cues(&self) -> impl Iterator<Item = &ActiveCue> + '_ {
        self.state
            .active_cues()
            .map(|cues| {
                cues.into_iter()
                    .with_position()
                    .filter(|(pos, a)| {
                        matches!(pos, Position::Last | Position::Only) || a.is_fading()
                    })
                    .map(|(_, a)| a)
            })
            .into_iter()
            .flatten()
    }
}
