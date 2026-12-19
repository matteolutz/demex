use demex_core::{Speed, SpeedScale, SpeedSyncMode};
use gpui_kit::{base::IndexPath, component::select::SelectItem};
use itertools::Itertools;
use strum::IntoEnumIterator;

#[derive(Debug, Copy, Clone)]
pub struct SpeedSelectItem(Speed);

impl SpeedSelectItem {
    pub fn index_of(effect_speed: &Speed) -> IndexPath {
        IndexPath::new(
            Speed::iter()
                .find_position(|es| {
                    std::mem::discriminant(es) == std::mem::discriminant(effect_speed)
                })
                .unwrap()
                .0,
        )
    }
}

impl From<Speed> for SpeedSelectItem {
    fn from(speed: Speed) -> Self {
        SpeedSelectItem(speed)
    }
}

impl SelectItem for SpeedSelectItem {
    type Value = Speed;

    fn title(&self) -> gpui_kit::SharedString {
        match &self.0 {
            Speed::Bpm(_) => "BPM".into(),
            Speed::SpeedMaster { .. } => "Speedmaster".into(),
        }
    }

    fn value(&self) -> &Self::Value {
        &self.0
    }
}

#[derive(Debug, Copy, Clone)]
pub struct SpeedSyncModeSelectItem(SpeedSyncMode);

impl SpeedSyncModeSelectItem {
    pub fn index_of(sync_mode: &SpeedSyncMode) -> IndexPath {
        IndexPath::new(
            SpeedSyncMode::iter()
                .find_position(|sm| sm == sync_mode)
                .unwrap()
                .0,
        )
    }
}

impl From<SpeedSyncMode> for SpeedSyncModeSelectItem {
    fn from(value: SpeedSyncMode) -> Self {
        Self(value)
    }
}

impl SelectItem for SpeedSyncModeSelectItem {
    type Value = SpeedSyncMode;

    fn title(&self) -> gpui_kit::SharedString {
        format!("{:?}", self.0).into()
    }

    fn value(&self) -> &Self::Value {
        &self.0
    }
}

#[derive(Debug, Copy, Clone)]
pub struct SpeedScaleSelectItem(SpeedScale);

impl SpeedScaleSelectItem {
    pub fn index_of(speed_scale: &SpeedScale) -> IndexPath {
        IndexPath::new(
            SpeedScale::iter()
                .find_position(|speed_s| speed_s == speed_scale)
                .unwrap()
                .0,
        )
    }
}

impl From<SpeedScale> for SpeedScaleSelectItem {
    fn from(value: SpeedScale) -> Self {
        Self(value)
    }
}

impl SelectItem for SpeedScaleSelectItem {
    type Value = SpeedScale;

    fn title(&self) -> gpui_kit::SharedString {
        match self.0 {
            SpeedScale::Div128 => "/128",
            SpeedScale::Div64 => "/64",
            SpeedScale::Div32 => "/32",
            SpeedScale::Div16 => "/16",
            SpeedScale::Div8 => "/8",
            SpeedScale::Div4 => "/4",
            SpeedScale::Div2 => "/2",

            SpeedScale::One => "One",

            SpeedScale::Mul2 => "*2",
            SpeedScale::Mul4 => "*4",
            SpeedScale::Mul8 => "*8",
            SpeedScale::Mul16 => "*16",
            SpeedScale::Mul32 => "*32",
            SpeedScale::Mul64 => "*64",
            SpeedScale::Mul128 => "*128",
        }
        .into()
    }

    fn value(&self) -> &Self::Value {
        &self.0
    }
}
