use crate::{
    AttributeValue, PresetPool,
    fixture::FixturePath,
    gdtf::Attribute,
    sequence::{Sequence, SequenceStopBehavior, cue::CueTrigger},
    timing::TimingHandler,
};

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub enum ActiveCueState {
    /// The default state, when the cue is activated
    /// A call to .clear_activated() will transition
    /// all cues in this state to `Fading`
    #[default]
    MarkedFading,

    /// The state a cue is in, while it is
    /// activated (fading), but was already
    /// cleared.
    Fading,

    /// A flag that is set, once this cue
    /// has faded to 100%. Calling .clear_done()
    /// will clear this flag.
    MarkedDone,

    /// After clearing the `MarkedDone` flag the
    /// active cue will go into this state
    Done,
}

impl ActiveCueState {
    fn is_fading(&self) -> bool {
        matches!(self, Self::MarkedFading | Self::Fading)
    }
}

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

    /// The state of this active cue
    pub state: ActiveCueState,
}

impl ActiveCue {
    pub fn new(cue_idx: usize, activated_at: std::time::Instant) -> Self {
        Self {
            cue_idx,
            activated_at,
            fade: 0.0,
            state: ActiveCueState::default(),
        }
    }

    pub fn cue_delta(&self, at: std::time::Instant) -> f32 {
        (at - self.activated_at).as_secs_f32().max(0.0)
    }

    pub fn update(&mut self, seq: &Sequence, at: std::time::Instant) {
        let Some(cue) = seq.cues().get(self.cue_idx) else {
            return;
        };

        if !self.state.is_fading() {
            return;
        }

        let cue_delta = self.cue_delta(at);
        self.fade = if cue_delta <= cue.in_delay() {
            // we are still in the in-delay phase
            0.0
        } else {
            // get the delta after the in_delay...
            let fade_delta = (cue_delta - cue.in_delay()).max(0.0);
            // ...and divide it by the in fade time...
            let lin_fade = (fade_delta / cue.in_fade()).min(1.0);
            // ...and apply the fading function
            cue.fading_function.apply(lin_fade)
        };

        if self.fade >= 1.0 {
            self.state = ActiveCueState::MarkedDone;
        }
    }

    pub fn done_at(&self, seq: &Sequence) -> Option<std::time::Instant> {
        seq.cues().get(self.cue_idx).map(|c| {
            self.activated_at + std::time::Duration::from_secs_f32(c.in_delay() + c.in_fade())
        })
    }

    pub fn is_fading(&self) -> bool {
        self.state.is_fading()
    }

    /// Clear the `MarkedFading` flag and return, whether
    /// this cue was marked as fading
    pub fn clear_activation(&mut self) -> bool {
        if matches!(self.state, ActiveCueState::MarkedFading) {
            self.state = ActiveCueState::Fading;
            true
        } else {
            false
        }
    }

    /// Clear the `MarkedDone` flag and return, whether
    /// this cue was marked as done
    pub fn clear_done(&mut self) -> bool {
        if matches!(self.state, ActiveCueState::MarkedDone) {
            self.state = ActiveCueState::Done;
            true
        } else {
            false
        }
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

#[derive(Debug)]
pub enum NextCueIdx {
    /// The next cue is the first cue again, because we are wrapping around
    Wrap,
    /// The next cue is a cue with the given idx
    Cue(usize),
    /// The next cue is `CueOut`, because we reached the end of the sequence
    CueOut,
}

pub struct NextCue {
    /// The idx of the next cue.
    /// A `None` value means `CueOut`
    pub cue_idx: NextCueIdx,

    /// The trigger of this cue.
    /// For cues this is just the `cue.trigger`
    /// For the `CueOut` we decide on this based
    /// on the `SequenceStopBehavior`
    pub trigger: CueTrigger,
}

impl NextCue {
    fn from_cue_idx(seq: &Sequence, cue_idx: usize, should_wrap: bool) -> Self {
        if let Some(cue) = seq.cues().get(cue_idx) {
            let is_wrap = should_wrap && cue_idx == 0;
            Self {
                cue_idx: if is_wrap {
                    NextCueIdx::Wrap
                } else {
                    NextCueIdx::Cue(cue_idx)
                },
                trigger: cue.trigger,
            }
        } else {
            // the cue doesn't exist, so we've reached the end
            // the next cue would be `CueOut`, so we check the stop behviour
            // to see, if we should fall through to `CueOut` automatically
            // or manually.
            Self {
                cue_idx: NextCueIdx::CueOut,
                trigger: if seq.cues().is_empty()
                    || matches!(seq.stop_behavior, SequenceStopBehavior::AutoStop)
                {
                    CueTrigger::Follow
                } else {
                    CueTrigger::Manual
                },
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct CueOutState {
    activated_at: std::time::Instant,
    fade: f32,
}

impl CueOutState {
    pub fn new(activated_at: std::time::Instant) -> Self {
        Self {
            activated_at,
            fade: 0.0,
        }
    }

    pub fn update(&mut self, seq: &Sequence, at: std::time::Instant) {
        let delta = (at - self.activated_at).as_secs_f32();
        let lin_fade = (delta / seq.cue_out.fade).clamp(0.0, 1.0);
        self.fade = seq.cue_out.fading_function.apply(lin_fade);
    }

    pub fn is_done(&self) -> bool {
        self.fade >= 1.0
    }
}

#[derive(Debug, Clone)]
pub struct WrappingState {
    activated_at: std::time::Instant,
    fade: f32,
}

impl WrappingState {
    pub fn new(activated_at: std::time::Instant) -> Self {
        Self {
            activated_at,
            fade: 0.0,
        }
    }

    pub fn update(&mut self, seq: &Sequence, at: std::time::Instant) {
        let Some(cue) = seq.cues().first() else {
            return;
        };

        let delta = ((at - self.activated_at).as_secs_f32() - cue.in_delay).max(0.0);
        let lin_fade = (delta / cue.in_fade).clamp(0.0, 1.0);
        self.fade = cue.fading_function.apply(lin_fade);
    }

    pub fn is_done(&self) -> bool {
        self.fade >= 1.0
    }

    pub fn mix_wrapping_value(
        &self,
        value: AttributeValue,
        seq: &Sequence,
        fixture_path: &FixturePath,
        attribute: &Attribute,
        preset_pool: &PresetPool,
        timing_handler: &TimingHandler,
    ) -> AttributeValue {
        if let Some(cue_value) = seq.cues().first().and_then(|c| {
            c.attribute_value_for_fixture(
                fixture_path,
                attribute,
                preset_pool,
                timing_handler,
                Some(self.activated_at),
            )
        }) {
            value.mix(cue_value, self.fade)
        } else {
            value
        }
    }
}

#[derive(Debug, Default, Clone)]
pub enum ExecutorState {
    #[default]
    Stopped,

    /*
     * TODO: maybe factor out `cue_out` and `wrapping` into
     * separate states, which also have the `active_cues` vector
     * so we make impossible states impossible to represent.
     */
    Running {
        /// All cues of the sequence up to the last actived cue
        /// The last element in this vector is referred to as the "current cue"
        ///
        /// A cue with idx `0` should also be at position `0` in this vector,
        /// and so on...
        active_cues: Vec<ActiveCue>,

        /// When we did a GoTo Out, this will be set to Some(_)
        cue_out: Option<CueOutState>,

        /// When the sequence wraps around, this will be set to Some(_)
        /// while we are fading into the first cue again. Once the fade is complete,
        /// we will go back to the `Running` state with the first cue as the current cue.
        ///
        /// The reason for this is, that we need to keep the tracked values of all the
        /// previous cues alive for the fade (to prevent fading the first cue from Home values)
        wrapping: Option<WrappingState>,
    },
}

impl ExecutorState {
    pub fn is_stopped(&self) -> bool {
        matches!(self, Self::Stopped)
    }

    pub fn is_wrapping(&self) -> bool {
        matches!(
            self,
            Self::Running {
                wrapping: Some(_),
                ..
            }
        )
    }

    pub fn start(&mut self, at: std::time::Instant) {
        *self = Self::Running {
            active_cues: vec![ActiveCue::new(0, at)],
            cue_out: None,
            wrapping: None,
        };
    }

    pub fn stop(&mut self) {
        *self = Self::Stopped;
    }

    pub fn go_to(&mut self, cue_idx: usize, at: std::time::Instant) {
        match self {
            Self::Stopped => {
                *self = Self::Running {
                    active_cues: (0..=cue_idx).map(|idx| ActiveCue::new(idx, at)).collect(),
                    cue_out: None,
                    wrapping: None,
                };
            }
            Self::Running { active_cues, .. } => {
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

    pub fn go_to_out(&mut self, at: std::time::Instant) {
        let Self::Running { cue_out, .. } = self else {
            return;
        };

        *cue_out = Some(CueOutState::new(at));
    }

    fn go_wrap(&mut self, at: std::time::Instant) {
        let Self::Running { wrapping, .. } = self else {
            return;
        };

        *wrapping = Some(WrappingState::new(at));
    }

    fn go_to_next_cue(&mut self, cue_idx: NextCueIdx, at: std::time::Instant) {
        match cue_idx {
            NextCueIdx::Cue(cue_idx) => self.go_to(cue_idx, at),
            NextCueIdx::CueOut => self.go_to_out(at),
            NextCueIdx::Wrap => self.go_wrap(at),
        }
    }

    pub fn go(&mut self, seq: &Sequence, at: std::time::Instant) {
        let next_cue = self.next_cue(seq);
        self.go_to_next_cue(next_cue.cue_idx, at);
    }

    pub fn update(&mut self, seq: &Sequence, at: std::time::Instant) {
        match self {
            Self::Running {
                active_cues,
                cue_out,
                wrapping,
                ..
            } => {
                for a in active_cues.iter_mut() {
                    a.update(seq, at);
                }

                if let Some(cue_out) = cue_out {
                    cue_out.update(seq, at);

                    if cue_out.is_done() {
                        *self = Self::Stopped;
                    }
                } else if let Some(wrapping) = wrapping {
                    wrapping.update(seq, at);

                    if wrapping.is_done() {
                        let mut a = ActiveCue::new(0, wrapping.activated_at);
                        a.update(seq, at);

                        *self = Self::Running {
                            active_cues: vec![a],
                            cue_out: None,
                            wrapping: None,
                        };
                    }
                } else {
                    self.check_for_next_cue(seq, at);
                }
            }
            _ => {}
        }
    }

    fn check_for_next_cue(&mut self, seq: &Sequence, at: std::time::Instant) {
        let Some((current_cue, next_cue)) = self.current_and_next_cue(seq) else {
            return;
        };

        match next_cue.trigger {
            CueTrigger::Time(time) if current_cue.cue_delta(at) >= time => {
                self.go_to_next_cue(
                    next_cue.cue_idx,
                    current_cue.activated_at + std::time::Duration::from_secs_f32(time),
                );
            }
            CueTrigger::Follow => {
                let curr_done_at = current_cue.done_at(seq).unwrap_or(at);
                if curr_done_at <= at {
                    self.go_to_next_cue(next_cue.cue_idx, curr_done_at);
                }
            }
            _ => {} // no nothing
        };
    }

    /// Returns an iterator over all cues, that set were flagged `MarkedFading`
    /// in a previous call to `.update()` and also clears this flag
    pub fn clear_activated_cues(
        &mut self,
    ) -> impl Iterator<Item = (usize, std::time::Instant)> + '_ {
        self.active_cues_mut()
            .map(|cues| {
                cues.iter_mut().filter_map(|a| {
                    if a.clear_activation() {
                        Some((a.cue_idx, a.activated_at))
                    } else {
                        None
                    }
                })
            })
            .into_iter()
            .flatten()
    }

    /// Returns an iterator over all cues, that set were flagged `MarkedDone`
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
        let Self::Running { active_cues, .. } = self else {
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
            Self::Running { active_cues, .. } => Some(active_cues),
            _ => None,
        }
    }

    pub fn active_cues(&self) -> Option<&[ActiveCue]> {
        match self {
            Self::Running { active_cues, .. } => Some(active_cues),
            _ => None,
        }
    }

    pub fn current_cue(&self) -> Option<&ActiveCue> {
        match self {
            Self::Running { active_cues, .. } => active_cues.last(),
            _ => None,
        }
    }

    pub fn next_cue(&self, seq: &Sequence) -> NextCue {
        let Some(current_cue) = self.active_cues().and_then(|a| a.last()) else {
            return NextCue::from_cue_idx(seq, 0, false);
        };

        // if we are wrapping, we need to advance by 2 cues, because the first cue
        // is implicitly active, but not in the active_cues vector yet. So we need to skip it.
        let advance = if self.is_wrapping() { 2 } else { 1 };

        match seq.stop_behavior {
            SequenceStopBehavior::Restart => NextCue::from_cue_idx(
                seq,
                (current_cue.cue_idx + advance) % seq.cues().len(),
                true,
            ),
            _ => NextCue::from_cue_idx(seq, current_cue.cue_idx + advance, false),
        }
    }

    pub fn current_and_next_cue<'a, 'b>(
        &'a self,
        seq: &'b Sequence,
    ) -> Option<(&'a ActiveCue, NextCue)> {
        match self {
            Self::Running { active_cues, .. } => active_cues.last().map(|curr| {
                let next_cue = self.next_cue(seq);
                (curr, next_cue)
            }),
            _ => None,
        }
    }

    pub fn active_cue(&self, cue_idx: usize) -> Option<&ActiveCue> {
        self.active_cues()?.get(cue_idx)
    }

    /// When we are in the state `CueOut`, we return the fade of the CueOut
    /// Otherwise None
    pub fn cue_out_fade(&self) -> Option<f32> {
        match self {
            Self::Running { cue_out, .. } => cue_out.as_ref().map(|c| c.fade),
            _ => None,
        }
    }

    pub fn wrapping(&self) -> Option<&WrappingState> {
        match self {
            Self::Running { wrapping, .. } => wrapping.as_ref(),
            _ => None,
        }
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
                ExecutorState::Running { ref active_cues, .. }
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
