use serde::{Deserialize, Serialize};

use crate::{
    ClampedValue,
    effect::{Keyframe, KeyframeCurve, KeyframeData, KeyframeEffectLayer},
    gdtf::Attribute,
};

#[derive(
    Debug,
    Default,
    Copy,
    Clone,
    Serialize,
    Deserialize,
    PartialEq,
    Eq,
    strum::EnumIter,
    strum::Display,
)]
pub enum PanTiltSingleOriginEffectPresetType {
    #[default]
    Ellipse,

    Figure8,
    Rect,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanTiltSingleOriginEffectPreset {
    /// Origin point for the effect (0.0..=1.0)
    pub origin: [ClampedValue; 2],

    /// Size of the effect (0.0..=1.0)
    pub size: [ClampedValue; 2],

    /// Rotation of the effect (in deg)
    pub rotation: f32,

    /// Move type of the effect
    pub move_type: PanTiltSingleOriginEffectPresetType,
}

impl Default for PanTiltSingleOriginEffectPreset {
    fn default() -> Self {
        Self {
            origin: [0.5.into(), 0.5.into()],
            size: [0.5.into(), 0.5.into()],
            rotation: Default::default(),
            move_type: Default::default(),
        }
    }
}

impl PanTiltSingleOriginEffectPreset {
    pub fn build_layers(&self) -> Vec<KeyframeEffectLayer> {
        match self.move_type {
            PanTiltSingleOriginEffectPresetType::Ellipse => {
                let pan_min: ClampedValue = self.origin[0] - (self.size[0] / 2.0);
                let pan_max: ClampedValue = self.origin[0] + (self.size[0] / 2.0);

                let tilt_max: ClampedValue = self.origin[1] + (self.size[1] / 2.0);
                let tilt_min: ClampedValue = self.origin[1] - (self.size[1] / 2.0);

                let tilt_layer = KeyframeEffectLayer {
                    keyframes: vec![
                        Keyframe {
                            starting_point: 0.0,
                            data: KeyframeData::Global([(Attribute::Tilt, tilt_max)].into()),
                            curve: KeyframeCurve::EaseInOut,
                        },
                        Keyframe {
                            starting_point: 0.5,
                            data: KeyframeData::Global([(Attribute::Tilt, tilt_min)].into()),
                            curve: KeyframeCurve::EaseInOut,
                        },
                        Keyframe {
                            starting_point: 1.0,
                            data: KeyframeData::Global([(Attribute::Tilt, tilt_max)].into()),
                            curve: KeyframeCurve::EaseInOut,
                        },
                    ],
                    phase_multiplier: 1.0,
                    phase_offset: 0.0,
                };

                let pan_layer = KeyframeEffectLayer {
                    keyframes: vec![
                        Keyframe {
                            starting_point: 0.0,
                            data: KeyframeData::Global([(Attribute::Pan, pan_min)].into()),
                            curve: KeyframeCurve::EaseInOut,
                        },
                        Keyframe {
                            starting_point: 0.5,
                            data: KeyframeData::Global([(Attribute::Pan, pan_max)].into()),
                            curve: KeyframeCurve::EaseInOut,
                        },
                        Keyframe {
                            starting_point: 1.0,
                            data: KeyframeData::Global([(Attribute::Pan, pan_min)].into()),
                            curve: KeyframeCurve::EaseInOut,
                        },
                    ],
                    phase_multiplier: 1.0,
                    phase_offset: 90.0,
                };

                vec![tilt_layer, pan_layer]
            }
            PanTiltSingleOriginEffectPresetType::Rect => {
                let pan_min: ClampedValue = self.origin[0] - (self.size[0] / 2.0);
                let pan_max: ClampedValue = self.origin[0] + (self.size[0] / 2.0);

                let tilt_max: ClampedValue = self.origin[1] + (self.size[1] / 2.0);
                let tilt_min: ClampedValue = self.origin[1] - (self.size[1] / 2.0);

                let tilt_layer = KeyframeEffectLayer::new(vec![
                    Keyframe {
                        starting_point: 0.0,
                        data: KeyframeData::Global(
                            [(Attribute::Tilt, tilt_min), (Attribute::Pan, pan_min)].into(),
                        ),
                        curve: KeyframeCurve::Linear,
                    },
                    Keyframe {
                        starting_point: 0.25,
                        data: KeyframeData::Global(
                            [(Attribute::Tilt, tilt_min), (Attribute::Pan, pan_max)].into(),
                        ),
                        curve: KeyframeCurve::Linear,
                    },
                    Keyframe {
                        starting_point: 0.5,
                        data: KeyframeData::Global(
                            [(Attribute::Tilt, tilt_max), (Attribute::Pan, pan_max)].into(),
                        ),
                        curve: KeyframeCurve::Linear,
                    },
                    Keyframe {
                        starting_point: 0.75,
                        data: KeyframeData::Global(
                            [(Attribute::Tilt, tilt_max), (Attribute::Pan, pan_min)].into(),
                        ),
                        curve: KeyframeCurve::Linear,
                    },
                    Keyframe {
                        starting_point: 1.0,
                        data: KeyframeData::Global(
                            [(Attribute::Tilt, tilt_min), (Attribute::Pan, pan_min)].into(),
                        ),
                        curve: KeyframeCurve::Snap,
                    },
                ]);

                vec![tilt_layer]
            }
            // TODO: figure 8
            PanTiltSingleOriginEffectPresetType::Figure8 => {
                let pan_min: ClampedValue = self.origin[0] - (self.size[0] / 2.0);
                let pan_max: ClampedValue = self.origin[0] + (self.size[0] / 2.0);

                let tilt_max: ClampedValue = self.origin[1] + (self.size[1] / 2.0);
                let tilt_min: ClampedValue = self.origin[1] - (self.size[1] / 2.0);

                let tilt_layer = KeyframeEffectLayer {
                    keyframes: vec![
                        Keyframe {
                            starting_point: 0.0,
                            data: KeyframeData::Global([(Attribute::Tilt, tilt_min)].into()),
                            curve: KeyframeCurve::EaseInOut,
                        },
                        Keyframe {
                            starting_point: 0.5,
                            data: KeyframeData::Global([(Attribute::Tilt, tilt_max)].into()),
                            curve: KeyframeCurve::EaseInOut,
                        },
                        Keyframe {
                            starting_point: 1.0,
                            data: KeyframeData::Global([(Attribute::Tilt, tilt_min)].into()),
                            curve: KeyframeCurve::EaseInOut,
                        },
                    ],
                    phase_multiplier: 2.0,
                    phase_offset: 90.0,
                };

                let pan_layer = KeyframeEffectLayer {
                    keyframes: vec![
                        Keyframe {
                            starting_point: 0.0,
                            data: KeyframeData::Global([(Attribute::Pan, pan_min)].into()),
                            curve: KeyframeCurve::EaseInOut,
                        },
                        Keyframe {
                            starting_point: 0.5,
                            data: KeyframeData::Global([(Attribute::Pan, pan_max)].into()),
                            curve: KeyframeCurve::EaseInOut,
                        },
                        Keyframe {
                            starting_point: 1.0,
                            data: KeyframeData::Global([(Attribute::Pan, pan_min)].into()),
                            curve: KeyframeCurve::EaseInOut,
                        },
                    ],
                    phase_multiplier: 1.0,
                    phase_offset: 90.0,
                };

                vec![tilt_layer, pan_layer]
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32;

    use crate::{
        effect::{KeyframeEffectLayer, KeyframeEffectPreset, PanTiltSingleOriginEffectPresetType},
        fpath,
        gdtf::Attribute,
    };

    use super::PanTiltSingleOriginEffectPreset;

    fn print_layer(layer: &KeyframeEffectLayer, attribute: &Attribute) {
        println!("---------");
        println!("Attribute: {}", attribute);
        let steps = 20;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let phase = t * 2.0 * f32::consts::PI;

            println!(
                "t = {}: {:?}",
                t,
                layer.value(&fpath!(1, 1), attribute, phase)
            );
        }
        println!("---------");
    }

    #[test]
    fn test_rect_a() {
        let preset = KeyframeEffectPreset::PanTiltSingleOrigin(PanTiltSingleOriginEffectPreset {
            origin: [0.5.into(), 0.5.into()],
            size: [1.0.into(), 1.0.into()],
            rotation: 0.0,
            move_type: PanTiltSingleOriginEffectPresetType::Rect,
        });

        let layers = preset.build_layers();
        let layer = &layers[0];

        print_layer(layer, &Attribute::Pan);
        print_layer(layer, &Attribute::Tilt);
    }

    #[test]
    fn test_ellipse_a() {
        let preset = KeyframeEffectPreset::PanTiltSingleOrigin(PanTiltSingleOriginEffectPreset {
            origin: [0.5.into(), 0.5.into()],
            size: [1.0.into(), 1.0.into()],
            rotation: 0.0,
            move_type: PanTiltSingleOriginEffectPresetType::Ellipse,
        });

        let layers = preset.build_layers();
        let tilt_layer = &layers[0];
        let pan_layer = &layers[1];

        print_layer(pan_layer, &Attribute::Pan);
        print_layer(tilt_layer, &Attribute::Tilt);
    }
}
