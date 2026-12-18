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
        let at = std::time::Instant::now()
            - std::time::Duration::from_millis(trigger_millis - self.millis);

        match self.trigger_type {
            TimecodeTriggerType::ExecutorGo(executor_id) => {
                let _ = executor_pool.executor_go(
                    ctx,
                    executor_id,
                    todo!("&mut Pipeline would be needed here"),
                    _preset_pool,
                    at,
                );
            }
            TimecodeTriggerType::ExecutorCueOut(executor_id) => {
                let _ = executor_pool.executor_go_to_out(executor_id, at);
            }
        }
    }
}
