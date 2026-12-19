use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Copy, Clone, Default, PartialEq, Eq, strum::EnumIter)]
pub enum SpeedScale {
    Div128,
    Div64,
    Div32,
    Div16,
    Div8,
    Div4,
    Div2,

    #[default]
    One,

    Mul2,
    Mul4,
    Mul8,
    Mul16,
    Mul32,
    Mul64,
    Mul128,
}

impl SpeedScale {
    pub fn scale_value(&self) -> f32 {
        match self {
            SpeedScale::Div128 => 1.0 / 128.0,
            SpeedScale::Div64 => 1.0 / 64.0,
            SpeedScale::Div32 => 1.0 / 32.0,
            SpeedScale::Div16 => 1.0 / 16.0,
            SpeedScale::Div8 => 1.0 / 8.0,
            SpeedScale::Div4 => 1.0 / 4.0,
            SpeedScale::Div2 => 1.0 / 2.0,
            SpeedScale::One => 1.0,
            SpeedScale::Mul2 => 2.0,
            SpeedScale::Mul4 => 4.0,
            SpeedScale::Mul8 => 8.0,
            SpeedScale::Mul16 => 16.0,
            SpeedScale::Mul32 => 32.0,
            SpeedScale::Mul64 => 64.0,
            SpeedScale::Mul128 => 128.0,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Copy, Clone, Default, PartialEq, Eq, strum::EnumIter)]
pub enum SpeedSyncMode {
    #[default]
    None,

    SyncBeatFrac,
    SyncBeat,
}

impl SpeedSyncMode {
    pub fn is_synced(&self) -> bool {
        !matches!(self, SpeedSyncMode::None)
    }
}

#[derive(Debug, Serialize, Deserialize, Copy, Clone, PartialEq, strum::EnumIter)]
pub enum Speed {
    Bpm(f32),
    SpeedMaster {
        id: u32,
        scale: SpeedScale,
        sync: SpeedSyncMode,
    },
}

impl Default for Speed {
    fn default() -> Self {
        Speed::Bpm(120.0)
    }
}
