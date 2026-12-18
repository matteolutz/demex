use std::collections::HashMap;

use crate::AttributeValue;

#[derive(Debug, Clone, Default)]
pub enum TimecodeState {
    #[default]
    Stopped,

    Running {
        timecode_values: HashMap<u32, HashMap<String, AttributeValue>>,
    },
}

impl TimecodeState {
    pub fn is_running(&self) -> bool {
        matches!(self, TimecodeState::Running { .. })
    }
}
