use serde::{Deserialize, Serialize};

use crate::{
    ExecutorPool, PresetPool,
    fixture::{Patch, SerializablePatch},
    input::{DemexInputDeviceHandler, device::DemexInputDeviceConfig},
    master::MasterHandler,
    pool::{Pool, PoolType},
    timing::TimingHandler,
};

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct DemexShow {
    #[serde(rename = "preset_handler")]
    pub preset_pool: PresetPool,

    #[serde(rename = "updatable_handler")]
    pub executor_pool: ExecutorPool,
    pub timing_handler: TimingHandler,
    pub input_device_configs: Vec<DemexInputDeviceConfig>,

    pub patch: SerializablePatch,
}

#[derive(Debug, Copy, Clone)]
pub struct DemexShowRef<'a> {
    pub preset_pool: &'a PresetPool,
    pub executor_pool: &'a ExecutorPool,
    pub timing_handler: &'a TimingHandler,
    pub input_device_handler: &'a DemexInputDeviceHandler,
    pub master_handler: &'a MasterHandler,
    pub patch: &'a Patch,
}

impl<'a> DemexShowRef<'a> {
    pub fn clone_into_show(self) -> DemexShow {
        DemexShow {
            preset_pool: self.preset_pool.clone(),
            executor_pool: self.executor_pool.clone(),
            timing_handler: self.timing_handler.clone(),
            input_device_configs: self
                .input_device_handler
                .device_configs()
                .cloned()
                .collect(),
            patch: self.patch.patch.clone(),
        }
    }

    pub fn get_pool(&self, pool_type: PoolType) -> &dyn Pool {
        match pool_type {
            PoolType::Executor => self.executor_pool,
            PoolType::Preset(_)
            | PoolType::Sequence
            | PoolType::SequenceCue(_)
            | PoolType::Group
            | PoolType::Macro => self.preset_pool,
        }
    }
}
