use serde::{Deserialize, Serialize};

use crate::{
    ActionRunArgs, ActionRunError, ActionRunResult, PresetPoolError,
    effect::{KeyframeEffectPreset, KeyframeEffectRuntime},
    event::DemexEvent,
    functions::FunctionDelegate,
    preset::{FixturePresetData, FixturePresetId},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyframeEffectUpdateArgs {
    pub preset_id: FixturePresetId,
    pub new_runtime: KeyframeEffectRuntime,
}

impl FunctionDelegate for KeyframeEffectUpdateArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let preset = args
            .preset_pool
            .get_preset_mut(self.preset_id)
            .map_err(ActionRunError::PresetPoolError)?;

        match preset.data_mut() {
            FixturePresetData::KeyframeEffect { runtime } => {
                *runtime = self.new_runtime.clone();
                args.ctx
                    .emit(DemexEvent::KeyframeEffectUpdate(self.preset_id));

                Ok(ActionRunResult::Default)
            }
            _ => Err(ActionRunError::PresetPoolError(
                PresetPoolError::FeaturePresetNotFound(self.preset_id),
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyframeEffectApplyPresetArgs {
    pub preset_id: FixturePresetId,
    pub effect_preset: KeyframeEffectPreset,
}

impl FunctionDelegate for KeyframeEffectApplyPresetArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        if self.effect_preset.feature_group() != self.preset_id.feature_group {
            return Err(ActionRunError::PresetPoolError(
                PresetPoolError::FeatureGroupMismatch(
                    self.effect_preset.feature_group(),
                    self.preset_id.feature_group,
                ),
            ));
        }

        let preset = args
            .preset_pool
            .get_preset_mut(self.preset_id)
            .map_err(ActionRunError::PresetPoolError)?;

        match preset.data_mut() {
            FixturePresetData::KeyframeEffect { runtime } => {
                runtime
                    .effect_mut()
                    .apply_preset(self.effect_preset.clone());
                args.ctx
                    .emit(DemexEvent::KeyframeEffectUpdate(self.preset_id));

                Ok(ActionRunResult::Default)
            }
            _ => Err(ActionRunError::PresetPoolError(
                PresetPoolError::FeaturePresetNotFound(self.preset_id),
            )),
        }
    }
}
