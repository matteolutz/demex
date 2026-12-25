use std::collections::HashMap;

use crate::{
    PoolItemDescriptor, PresetPool,
    executor::{Executor, ExecutorFaderFunction, ExecutorRuntime, StompSource},
    timing::TimingHandler,
};
use serde::{Deserialize, Serialize};

use crate::{
    Component, UpdateCtx,
    event::DemexEvent,
    fixture::Patch,
    pipeline::Pipeline,
    pool::{Pool, PoolError, PoolHelper, PoolType},
};

mod error;
pub use error::*;

impl Component for ExecutorPool {}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct ExecutorPool {
    executors: HashMap<u32, Executor>,

    #[serde(default, skip_serializing, skip_deserializing)]
    stomps: Vec<StompSource>,
}

impl ExecutorPool {
    pub fn sequence_deleteable(&mut self, sequence_id: u32) -> bool {
        !(self
            .executors
            .iter()
            .any(|(_, executor)| sequence_id == executor.runtime().sequence_id))
    }

    pub fn last_stomp_source(&self) -> Option<StompSource> {
        self.stomps.last().cloned()
    }
}

// Executors
impl ExecutorPool {
    pub fn create_executor(
        &mut self,
        ctx: &mut UpdateCtx,
        id: u32,
        sequence_id: u32,
    ) -> Result<(), ExecutorPoolError> {
        if self.executors.contains_key(&id) {
            return Err(ExecutorPoolError::UpdatableAlreadyExists(id));
        }

        self.executors.insert(
            id,
            Executor::new(
                id,
                ExecutorRuntime::new(sequence_id),
                ExecutorFaderFunction::default(),
            ),
        );
        ctx.emit(DemexEvent::PoolItemAdded(
            PoolType::Executor.into_descriptor(id),
        ));

        Ok(())
    }

    pub fn executor(&self, id: u32) -> Result<&Executor, ExecutorPoolError> {
        self.executors
            .get(&id)
            .ok_or(ExecutorPoolError::UpdatableNotFound(id))
    }

    pub fn executors_for_sequence(&self, sequence_id: u32) -> impl Iterator<Item = &Executor> {
        self.executors
            .values()
            .filter(move |exec| exec.runtime().sequence_id == sequence_id)
    }

    pub fn executor_mut(&mut self, id: u32) -> Result<&mut Executor, ExecutorPoolError> {
        self.executors
            .get_mut(&id)
            .ok_or(ExecutorPoolError::UpdatableNotFound(id))
    }

    pub fn executors(&self) -> &HashMap<u32, Executor> {
        &self.executors
    }

    pub fn executors_stop_all(
        &mut self,
        ctx: &mut UpdateCtx,
        pipeline: &mut Pipeline,
        preset_pool: &PresetPool,
    ) {
        for fader in self.executors.values_mut() {
            fader.stop(ctx, pipeline, preset_pool);
        }
    }

    pub fn executor_ids(&self) -> Vec<u32> {
        self.executors.keys().cloned().collect()
    }

    pub fn update_executors(
        &mut self,
        ctx: &mut UpdateCtx,
        patch: &Patch,
        pipeline: &mut Pipeline,
        preset_pool: &PresetPool,
        timing_handler: &TimingHandler,
    ) {
        let now = std::time::Instant::now();

        for executor in self.executors.values_mut() {
            executor.update(ctx, patch, pipeline, preset_pool, timing_handler, now)
        }
    }

    pub fn delete_executor(
        &mut self,
        ctx: &mut UpdateCtx,
        id: u32,
        preset_pool: &mut PresetPool,
    ) -> Result<(), ExecutorPoolError> {
        let executor = self
            .executors
            .remove(&id)
            .ok_or(ExecutorPoolError::UpdatableNotFound(id))?;

        ctx.emit(DemexEvent::PoolItemsDeleted {
            pool_type: PoolType::Executor,
            from_id: id,
            to_id: id,
        });

        let sequence_id = executor.runtime().sequence_id;
        if self.sequence_deleteable(sequence_id) {
            preset_pool
                .delete_sequence(ctx, sequence_id)
                .map_err(ExecutorPoolError::PresetPoolError)?;
        }

        Ok(())
    }

    pub fn next_executor_id(&self) -> u32 {
        self.executors.keys().max().unwrap_or(&0) + 1
    }

    pub fn executor_go_to_out(
        &mut self,
        id: u32,
        at: std::time::Instant,
    ) -> Result<(), ExecutorPoolError> {
        self.executor_mut(id)?.go_to_out(at);
        Ok(())
    }

    pub fn stop_executor(
        &mut self,
        ctx: &mut UpdateCtx,
        id: u32,
        pipeline: &mut Pipeline,
        preset_pool: &PresetPool,
    ) -> Result<(), ExecutorPoolError> {
        self.executor_mut(id)?.stop(ctx, pipeline, preset_pool);
        Ok(())
    }

    pub fn executor_go(
        &mut self,
        ctx: &mut UpdateCtx,
        id: u32,
        pipeline: &mut Pipeline,
        preset_pool: &PresetPool,
        at: std::time::Instant,
    ) -> Result<(), ExecutorPoolError> {
        self.executor_mut(id)?.go(ctx, pipeline, preset_pool, at);
        Ok(())
    }

    pub fn executor_start(
        &mut self,
        ctx: &mut UpdateCtx,
        id: u32,
        pipeline: &mut Pipeline,
        preset_pool: &PresetPool,
        at: std::time::Instant,
    ) -> Result<(), ExecutorPoolError> {
        self.executor_mut(id)?.start(ctx, pipeline, preset_pool, at);
        Ok(())
    }

    pub fn executor_set_stomped(&mut self, id: u32, stomped: bool) {
        if stomped {
            self.executor_stomp(id);
        } else {
            self.executor_unstomp(id);
        }
    }

    pub fn executor_stomp(&mut self, id: u32) {
        self.executor_unstomp(id);
        self.stomps.push(StompSource::Executor(id));
    }

    pub fn executor_unstomp(&mut self, id: u32) {
        self.stomps.retain(|v| match v {
            StompSource::Executor(v) => *v != id,
        });
    }
}

impl Pool for ExecutorPool {
    fn get(
        &self,
        PoolItemDescriptor { pool_type, id }: PoolItemDescriptor,
    ) -> Result<crate::pool::PoolItem, crate::pool::PoolError> {
        self.ensure_pool_type(PoolType::Executor, pool_type)?;
        let executor = self
            .executors
            .get(&id)
            .ok_or(PoolError::PoolItemNotFound(pool_type, id))?;
        Ok(executor.into())
    }

    fn get_all(
        &self,
        pool_type: PoolType,
    ) -> Result<Vec<crate::pool::PoolItem>, crate::pool::PoolError> {
        self.ensure_pool_type(PoolType::Executor, pool_type)?;

        let executors = self.executors.values().map(|e| e.into()).collect();
        Ok(executors)
    }

    fn set_name(
        &mut self,
        _item: PoolItemDescriptor,
        _name: String,
    ) -> Result<(), crate::pool::PoolError> {
        todo!()
    }
}
