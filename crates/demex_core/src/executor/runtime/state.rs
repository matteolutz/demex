use crate::sequence::{Sequence, cue::CueIdx};

pub struct ActiveCue {
    pub cue_idx: usize,
    pub activated_at: std::time::Instant,
}

impl ActiveCue {
    pub fn new(cue_idx: usize, activated_at: std::time::Instant) -> Self {
        Self {
            cue_idx,
            activated_at,
        }
    }
}

#[derive(Default)]
pub enum ExecutorState {
    #[default]
    Stopped,

    Running {
        /// All currently active cues in the sequence, in order of activation
        /// The last element in this vector is referred to as the "current cue"
        ///
        /// All cues except the current cue will be removed from this vector
        /// when they are done with their fade in-delay and in-fade.
        active_cues: Vec<ActiveCue>,
    },

    CueOut {
        /// When the cue out started
        cue_out_started: std::time::Instant,
    },
}

impl ExecutorState {
    pub fn is_stopped(&self) -> bool {
        matches!(self, Self::Stopped)
    }

    pub fn start(&mut self, at: std::time::Instant) {
        *self = Self::Running {
            active_cues: vec![ActiveCue::new(0, at)],
        };
    }

    pub fn go_to(&mut self, cue_idx: usize, at: std::time::Instant) {
        match self {
            Self::Stopped | Self::CueOut { .. } => {
                *self = Self::Running {
                    active_cues: vec![ActiveCue::new(cue_idx, at)],
                };
            }
            Self::Running { active_cues } => {
                active_cues.retain(|c| c.cue_idx <= cue_idx);
                active_cues.push(ActiveCue::new(cue_idx, at));
            }
        }
    }

    /// This function is called when a new cue is being recorded into the sequence and
    /// thus invalidting the cue indices of all cues after it. This function will update
    /// the active cue indices accordingly.
    pub fn handle_cue_insert(&mut self, cue_idx: usize, at: std::time::Instant) {
        let Self::Running { active_cues } = self else {
            return;
        };

        // this shouldn't happen but if it does, we just ignore it
        if active_cues.is_empty() {
            return;
        }

        let Some(old_cue_idx_pos) = active_cues.iter().position(|a| a.cue_idx == cue_idx) else {
            // all active cues are before the inserted cue, so we do nothing
            return;
        };

        for active_cue in active_cues.iter_mut().skip(old_cue_idx_pos) {
            active_cue.cue_idx += 1;
        }
        active_cues.insert(old_cue_idx_pos, ActiveCue::new(cue_idx, at));
    }

    pub fn current_cue_idx(&self) -> Option<usize> {
        match self {
            Self::Running { active_cues } => active_cues.last().map(|c| c.cue_idx),
            _ => None,
        }
    }
}
