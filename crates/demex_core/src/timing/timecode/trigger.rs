use serde::{Deserialize, Serialize};

use crate::{ExecutorPool, PresetPool, UpdateCtx};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TimecodeTriggerType {
    ExecutorGo(u32),
    ExecutorCueOut(u32),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TimecodeTrigger {
    pub trigger_type: TimecodeTriggerType,
    pub millis: u64,
}

impl PartialOrd for TimecodeTrigger {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.millis.partial_cmp(&other.millis)
    }
}

impl Ord for TimecodeTrigger {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.millis.cmp(&other.millis)
    }
}

impl TimecodeTrigger {
    pub fn trigger(
        &self,
        ctx: &mut UpdateCtx,
        trigger_millis: u64,
        _preset_pool: &PresetPool,
        executor_pool: &mut ExecutorPool,
    ) {
        let seconds_offset = (trigger_millis - self.millis) as f32 / 1000.0;

        match self.trigger_type {
            TimecodeTriggerType::ExecutorGo(executor_id) => {
                let _ = executor_pool.executor_go(
                    ctx,
                    executor_id,
                    todo!("&mut Pipeline would be needed here"),
                    _preset_pool,
                    seconds_offset,
                );
            }
            TimecodeTriggerType::ExecutorCueOut(executor_id) => {
                let _ = executor_pool.executor_cue_out(executor_id, seconds_offset);
            }
        }
    }
}
