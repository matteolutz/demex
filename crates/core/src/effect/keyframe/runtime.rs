use std::{f32, time};

use serde::{Deserialize, Serialize};

use crate::{
    AttributeValue, Phase, Speed, effect::KeyframeEffect, fixture::FixturePath, gdtf::Attribute,
    timing::TimingHandler,
};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct KeyframeEffectRuntime {
    effect: KeyframeEffect,

    #[serde(default)]
    speed: Speed,

    #[serde(default)]
    phase: Phase,
}

impl KeyframeEffectRuntime {
    pub fn new(effect: KeyframeEffect, speed: Speed, phase: Phase) -> Self {
        Self {
            effect,
            speed,
            phase,
        }
    }

    pub fn effect(&self) -> &KeyframeEffect {
        &self.effect
    }

    pub fn effect_mut(&mut self) -> &mut KeyframeEffect {
        &mut self.effect
    }

    pub fn speed(&self) -> &Speed {
        &self.speed
    }

    pub fn speed_mut(&mut self) -> &mut Speed {
        &mut self.speed
    }

    pub fn phase(&self) -> &Phase {
        &self.phase
    }

    pub fn phase_mut(&mut self) -> &mut Phase {
        &mut self.phase
    }

    pub fn get_attribute_value_with_started(
        &self,
        fixture_path: &FixturePath,
        attribute: &Attribute,
        fixture_offset: f32,
        timing_handler: &TimingHandler,
        started: time::Instant,
    ) -> Option<AttributeValue> {
        let phase_offset = self.phase.at(fixture_offset);
        let started_elapsed = started.elapsed().as_secs_f64();

        let phase = match &self.speed {
            Speed::SpeedMaster { id, scale, sync: _ } => {
                timing_handler
                    .get_speed_master_value(*id)
                    .map(|val| val.current_phase(*scale))
                    .unwrap_or(0.0)

                /*
                if let Ok(speed_master_value) = timing_handler.get_speed_master_value(*id) {
                    if sync.is_synced() {
                        if let Some(interval) = speed_master_value.interval() {
                            let mut mod_value = speed_master_value.secs_per_beat();
                            if *sync == SpeedSyncMode::SyncBeat {
                                mod_value *= 1.0 / scale.scale_value();
                            }

                            let delta = instant_diff_secs(effect_started, interval)
                                % mod_value as f64;

                            started_elapsed += delta;
                        }
                    }

                    speed_master_value.bpm() * scale.scale_value()
                } else {
                    0.0
                }*/
            }
            Speed::Bpm(bpm) => {
                let effective_bps = bpm / 60.0;
                let speed_multiplier = (2.0 * f32::consts::PI) * effective_bps;

                started_elapsed as f32 * speed_multiplier
            }
        };

        let channel_value =
            self.effect
                .value(fixture_path, attribute, phase - phase_offset.to_radians());

        channel_value
    }
}
