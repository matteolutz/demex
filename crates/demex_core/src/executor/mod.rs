use std::collections::HashSet;

use serde::{Deserialize, Serialize};

mod fader_function;
pub use fader_function::*;

mod stomp;
pub use stomp::*;

mod runtime;
pub use runtime::*;

use crate::{
    FadedAttributeValue, PresetPool, UpdateCtx,
    event::DemexEvent,
    fixture::{FixtureError, FixturePath, Patch},
    gdtf::Attribute,
    implement_set_property,
    pipeline::{
        AttributeValuePriority, AttributeValueSource, AttributeValueSourceVariant, Pipeline,
    },
    pool::{PoolItem, PoolItemName, PoolType},
    sequence::runtime::SequenceRuntime,
    timing::TimingHandler,
};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Executor {
    id: u32,

    priority: AttributeValuePriority,

    #[serde(default)]
    stomp_protected: bool,

    #[serde(default, skip_serializing)]
    value: f32,

    runtime: SequenceRuntime,
    fader_function: ExecutorFaderFunction,
}

impl Executor {
    pub fn new(id: u32, runtime: SequenceRuntime, function: ExecutorFaderFunction) -> Self {
        Self {
            id,
            runtime,
            fader_function: function,
            priority: AttributeValuePriority::Ltp,
            value: 0.0,
            stomp_protected: false,
        }
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn stomp_protected(&self) -> bool {
        self.stomp_protected
    }

    pub fn display_name(&self, preset_pool: &PresetPool) -> String {
        let sequence_name = preset_pool
            .get_sequence(self.runtime.sequence_id())
            .map(|seq| seq.name());
        sequence_name.unwrap_or("[Deleted Sequence]").to_string()
    }

    pub fn priority(&self) -> AttributeValuePriority {
        self.priority
    }

    pub fn runtime(&self) -> &SequenceRuntime {
        &self.runtime
    }

    pub fn runtime_mut(&mut self) -> &mut SequenceRuntime {
        &mut self.runtime
    }

    pub fn fader_function(&self) -> &ExecutorFaderFunction {
        &self.fader_function
    }

    pub fn fader_function_mut(&mut self) -> &mut ExecutorFaderFunction {
        &mut self.fader_function
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn go(
        &mut self,
        ctx: &mut UpdateCtx,
        pipeline: &mut Pipeline,
        preset_pool: &PresetPool,
        time_offset: f32,
    ) {
        if !self.is_active() {
            self.start(ctx, pipeline, preset_pool, time_offset);
            return;
        }

        let (should_stop, events) = self.runtime.next_cue(preset_pool, time_offset);
        if let Some(events) = events {
            ctx.emit_all_executor(events, self.id);
        }

        if should_stop {
            self.stop(ctx, pipeline, preset_pool);
            return;
        }

        ctx.emit(DemexEvent::ExecutorGo(self.id))
    }

    fn set_fader_value(&mut self, ctx: &mut UpdateCtx, value: f32) {
        self.value = value;
        ctx.emit(DemexEvent::ExecutorFaderValueChanged {
            executor_id: self.id,
            value,
        });
    }

    pub fn set_value(
        &mut self,
        ctx: &mut UpdateCtx,
        value: f32,
        pipeline: &mut Pipeline,
        preset_pool: &PresetPool,
        time_offset: f32,
    ) {
        if value == 0.0 {
            self.stop(ctx, pipeline, preset_pool);
            return; // this will set the fader value to 0.0
        }

        if !self.is_active() {
            self.start(ctx, pipeline, preset_pool, time_offset);
            return; // this will set the fader value to 1.0
        }

        self.set_fader_value(ctx, value);
    }

    pub fn is_active(&self) -> bool {
        self.runtime.is_started()
    }

    pub fn fixtures(&self, preset_pool: &PresetPool) -> HashSet<FixturePath> {
        preset_pool
            .get_sequence(self.runtime.sequence_id())
            .ok()
            .map(|s| s.affected_fixtures(preset_pool))
            .unwrap_or_default()
    }

    pub fn start(
        &mut self,
        ctx: &mut UpdateCtx,
        pipeline: &mut Pipeline,
        preset_pool: &PresetPool,
        time_offset: f32,
    ) {
        self.set_fader_value(ctx, 1.0);
        let event = self.runtime.start(time_offset, preset_pool);

        // self.started_at = Some(time::Instant::now() - time::Duration::from_secs_f32(time_offset));

        for fixture_path in self.fixtures(preset_pool) {
            if let Ok(fixture_state) = pipeline.fixture_mut(&fixture_path) {
                fixture_state.push_value_source(AttributeValueSource::executor(self));
            }
        }

        ctx.emit(DemexEvent::ExecutorGo(self.id));
        if let Some(event) = event {
            ctx.emit_executor(event, self.id);
        }
    }

    pub fn cue_out(&mut self, time_offset: f32) {
        self.runtime.cue_out(time_offset);
    }

    pub fn stop(&mut self, ctx: &mut UpdateCtx, pipeline: &mut Pipeline, preset_pool: &PresetPool) {
        self.set_fader_value(ctx, 0.0);
        self.runtime.stop();

        for fixture_path in self.fixtures(preset_pool) {
            if let Ok(fixture_state) = pipeline.fixture_mut(&fixture_path) {
                fixture_state.remove_value_source(AttributeValueSourceVariant::Executor {
                    executor_id: self.id,
                });
            }
        }

        ctx.emit(DemexEvent::ExecutorStop(self.id));
    }

    pub fn attribute_value(
        &self,
        fixture_path: &FixturePath,
        attribute: &Attribute,
        preset_pool: &PresetPool,
        _timing_handler: &TimingHandler,
    ) -> Result<FadedAttributeValue, FixtureError> {
        if !self.is_active() {
            return Err(FixtureError::GdtfAttributeValueNotFound(*attribute));
        }

        // don't check for affected fixtures here, because it is expensive
        // if the fixture isn't affected by the sequence, it will return an error
        // when trying to get the attribute value anyway

        let _speed_multiplier = if self.fader_function == ExecutorFaderFunction::Speed {
            self.value
        } else {
            1.0
        };

        self.runtime
            .attribute_value(fixture_path, attribute, preset_pool)
            .map(|value| match &self.fader_function {
                ExecutorFaderFunction::FadeAll => value.multiply(self.value),
                ExecutorFaderFunction::Intensity => {
                    if matches!(attribute, Attribute::Dimmer) {
                        value.multiply(self.value)
                    } else {
                        value
                    }
                }
                ExecutorFaderFunction::FadeFeatures(features) => {
                    if attribute
                        .feature_type()
                        .is_some_and(|ft| features.contains(&ft))
                    {
                        value.multiply(self.value)
                    } else {
                        value
                    }
                }
                _ => value,
            })
            .ok_or(FixtureError::GdtfAttributeValueNotFound(*attribute))
    }

    pub fn update(
        &mut self,
        ctx: &mut UpdateCtx,
        patch: &Patch,
        pipeline: &mut Pipeline,
        preset_pool: &PresetPool,
        timing_handler: &TimingHandler,
    ) {
        let (should_stop, events) = self.runtime.update(
            if self.fader_function == ExecutorFaderFunction::Speed {
                self.value
            } else {
                1.0
            },
            patch,
            preset_pool,
            timing_handler,
        );

        if let Some(events) = events {
            ctx.emit_all_executor(events, self.id);
        }

        if should_stop {
            self.stop(ctx, pipeline, preset_pool);
        }
    }
}

#[derive(strum_macros::EnumString, strum_macros::Display)]
pub enum DemexExecutorProperty {
    Priority,
    FaderFunction,
    StompProtected,
}

implement_set_property! {
    for Executor with DemexExecutorProperty,

    FaderFunction => fader_function as ExecutorFaderFunction,
    Priority => priority as AttributeValuePriority,
    StompProtected => stomp_protected as bool
}

impl From<&Executor> for PoolItem {
    fn from(value: &Executor) -> Self {
        PoolItem {
            id: value.id,
            name: PoolItemName::reference(PoolType::Sequence, value.runtime.sequence_id()),
            colors: None,
            flags: 0,
        }
    }
}
