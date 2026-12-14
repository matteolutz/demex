use crate::{
    AttributeValue, PresetPool,
    fixture::FixturePath,
    gdtf::Attribute,
    sequence::{
        Sequence,
        cue::{Cue, CueTrigger},
    },
    timing::TimingHandler,
};

#[derive(Debug, Clone, PartialEq)]
pub struct ActiveCue {
    /// The cue_idx
    pub cue_idx: usize,

    /// When this cue was activated
    pub activated_at: std::time::Instant,

    /// The fade factor for this cue
    /// This will be updated on every
    /// call to `.update()`
    pub fade: f32,

    /// A flag that is set, once this cue
    /// has faded to 100%. Calling .clear_done()
    /// will clear this flag.
    ///
    /// This is used to remove cues from the tracking
    pub marked_done: bool,
}

impl ActiveCue {
    pub fn new(cue_idx: usize, activated_at: std::time::Instant) -> Self {
        Self {
            cue_idx,
            activated_at,
            fade: 0.0,
            marked_done: false,
        }
    }

    pub fn cue_delta(&self, at: std::time::Instant) -> f32 {
        (at - self.activated_at).as_secs_f32().max(0.0)
    }

    pub fn update(&mut self, seq: &Sequence, at: std::time::Instant) {
        let Some(cue) = seq.cues().get(self.cue_idx) else {
            return;
        };

        let cue_delta = self.cue_delta(at);
        self.fade = if cue_delta <= cue.in_delay() {
            // we are still in the in-delay phase
            0.0
        } else {
            // get the delta after the in_delay...
            let fade_delta = cue_delta - cue.in_delay();
            // ...and divide it by the in fade time
            (fade_delta / cue.in_fade()).min(1.0)
        };

        if self.fade >= 1.0 {
            self.marked_done = true;
        }
    }

    pub fn done_at(&self, seq: &Sequence) -> Option<std::time::Instant> {
        seq.cues().get(self.cue_idx).map(|c| {
            self.activated_at + std::time::Duration::from_secs_f32(c.in_delay() + c.in_fade())
        })
    }

    /// Clear the `marked_done` flag and return, whether
    /// this cue was marked as done
    pub fn clear_done(&mut self) -> bool {
        let was_done = self.marked_done;
        self.marked_done = false;
        was_done
    }

    pub fn attribute_value(
        &self,
        seq: &Sequence,
        fixture_path: &FixturePath,
        attribute: &Attribute,
        preset_pool: &PresetPool,
        timing_handler: &TimingHandler,
    ) -> Option<AttributeValue> {
        let cue = seq.cues().get(self.cue_idx)?;

        cue.attribute_value_for_fixture(
            fixture_path,
            attribute,
            preset_pool,
            timing_handler,
            Some(self.activated_at),
        )
    }
}

#[derive(Default, Clone)]
pub enum ExecutorState {
    #[default]
    Stopped,

    Running {
        /// All cues of the sequence up to the last actived cue
        /// The last element in this vector is referred to as the "current cue"
        ///
        /// A cue with idx `0` should also be at position `0` in this vector,
        /// and so on...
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

    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running { .. })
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
                // remove all cues that come after or are `cue_idx`
                active_cues.retain(|c| c.cue_idx < cue_idx);

                // if we are "skipping" cues, also activate them
                if let Some(last_current_cue) = active_cues.last() {
                    for idx in last_current_cue.cue_idx + 1..cue_idx {
                        active_cues.push(ActiveCue::new(idx, at));
                    }
                }

                // insert `cue_idx` at the very end.
                active_cues.push(ActiveCue::new(cue_idx, at));
            }
        }
    }

    pub fn update(&mut self, seq: &Sequence, at: std::time::Instant) {
        match self {
            Self::Running { active_cues } => {
                for a in active_cues.iter_mut() {
                    a.update(seq, at);
                }

                // check for next cue
                if let Some((current_cue, next_cue)) = self.current_and_next_cue(seq) {
                    match next_cue.trigger() {
                        &CueTrigger::Time(time) if current_cue.cue_delta(at) >= time => {
                            self.go_to(
                                current_cue.cue_idx + 1,
                                current_cue.activated_at + std::time::Duration::from_secs_f32(time),
                            );
                        }
                        CueTrigger::Follow => {
                            let curr_done_at = current_cue.done_at(seq).unwrap_or(at);
                            if curr_done_at <= at {
                                self.go_to(current_cue.cue_idx + 1, curr_done_at);
                            }
                        }
                        _ => {} // no nothing
                    };
                };
            }
            _ => {}
        }
    }

    /// Returns an iterator over all cues, that set were flagged `marked_done`
    /// in a previous call to `.update()` and also clears this flag
    pub fn clear_done_cues(&mut self) -> impl Iterator<Item = usize> + '_ {
        self.active_cues_mut()
            .map(|cues| {
                cues.iter_mut().filter_map(|a| {
                    if a.clear_done() {
                        Some(a.cue_idx)
                    } else {
                        None
                    }
                })
            })
            .into_iter()
            .flatten()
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

    fn active_cues_mut(&mut self) -> Option<&mut [ActiveCue]> {
        match self {
            Self::Running { active_cues } => Some(active_cues),
            _ => None,
        }
    }

    pub fn active_cues(&self) -> Option<&[ActiveCue]> {
        match self {
            Self::Running { active_cues } => Some(active_cues),
            _ => None,
        }
    }

    pub fn current_cue(&self) -> Option<&ActiveCue> {
        match self {
            Self::Running { active_cues } => active_cues.last(),
            _ => None,
        }
    }

    pub fn current_and_next_cue<'a, 'b>(
        &'a self,
        seq: &'b Sequence,
    ) -> Option<(&'a ActiveCue, &'b Cue)> {
        match self {
            Self::Running { active_cues } => active_cues.last().and_then(|curr| {
                let next_cue = seq.cues().get(curr.cue_idx + 1)?;
                Some((curr, next_cue))
            }),
            _ => None,
        }
    }

    pub fn active_cue(&self, cue_idx: usize) -> Option<&ActiveCue> {
        self.active_cues()?.get(cue_idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn active_cue_indices(s: &ExecutorState) -> Vec<usize> {
        let active_cues = s.active_cues();
        assert!(active_cues.is_some());

        active_cues
            .unwrap()
            .into_iter()
            .map(|a| a.cue_idx)
            .collect()
    }

    #[test]
    fn test_start() {
        let mut s = ExecutorState::default();
        let now = std::time::Instant::now();

        // test starting multiple times
        for _ in 0..2 {
            s.start(now);
            assert!(matches!(s,
                ExecutorState::Running { ref active_cues }
                if active_cues.len() == 1
                && active_cues.first().unwrap() == &ActiveCue::new(0, now)))
        }
    }

    #[test]
    fn test_start_goto() {
        let mut s = ExecutorState::default();
        s.start(std::time::Instant::now());
        s.go_to(1, std::time::Instant::now());

        assert_eq!(active_cue_indices(&s), &[0, 1]);
    }

    #[test]
    fn test_start_goto_with_skip() {
        let mut s = ExecutorState::default();
        s.start(std::time::Instant::now());
        s.go_to(3, std::time::Instant::now());

        assert_eq!(active_cue_indices(&s), &[0, 1, 2, 3]);
    }

    #[test]
    fn test_start_goto_back() {
        let mut s = ExecutorState::default();
        s.start(std::time::Instant::now());
        s.go_to(2, std::time::Instant::now());

        assert_eq!(active_cue_indices(&s), &[0, 1, 2]);

        let now = std::time::Instant::now();
        s.go_to(1, now);

        assert_eq!(active_cue_indices(&s), &[0, 1]);
        assert_eq!(
            s.active_cues()
                .and_then(|c| c.last())
                .map(|a| a.activated_at),
            Some(now)
        );
    }

    #[test]
    fn test_start_goto_insert() {
        let mut s = ExecutorState::default();
        s.start(std::time::Instant::now());

        let cue_1_at = std::time::Instant::now();
        s.go_to(1, cue_1_at);

        assert_eq!(active_cue_indices(&s), &[0, 1]);

        let new_cue_1_at = std::time::Instant::now();
        s.handle_cue_insert(1, new_cue_1_at);

        assert_eq!(active_cue_indices(&s), &[0, 1, 2]);

        assert_eq!(
            s.active_cues()
                .and_then(|c| c.get(1))
                .map(|a| a.activated_at),
            Some(new_cue_1_at)
        );
        assert_eq!(
            s.active_cues()
                .and_then(|c| c.get(2))
                .map(|a| a.activated_at),
            Some(cue_1_at)
        );
    }
}
