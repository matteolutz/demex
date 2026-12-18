use crate::{
    FrontendQuery,
    effect::KeyframeEffectRuntime,
    preset::{FixturePresetData, FixturePresetId},
};

#[derive(Debug)]
pub struct KeyframeEffectQuery {
    pub preset_id: FixturePresetId,
}

impl FrontendQuery for KeyframeEffectQuery {
    type Response = Option<KeyframeEffectRuntime>;

    fn respond(self, payload: super::FrontendQueryHandlerPayload) -> Self::Response {
        let preset = payload.show.preset_pool.get_preset(self.preset_id).ok()?;

        match preset.data() {
            FixturePresetData::KeyframeEffect { runtime } => Some(runtime.clone()), // cloning is not ideal, but let's keep it for now
            _ => None,
        }
    }
}
