use demex_core::gdtf::Attribute;
use gpui_kit::Rgba;

pub fn additive_attribute_to_rgba(attr: Attribute, value: f32, use_white: bool) -> Option<Rgba> {
    match attr {
        // Base RGB
        Attribute::ColorAddR => Some(Rgba {
            r: value,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        }),
        Attribute::ColorAddG => Some(Rgba {
            r: 0.0,
            g: value,
            b: 0.0,
            a: 0.0,
        }),
        Attribute::ColorAddB => Some(Rgba {
            r: 0.0,
            g: 0.0,
            b: value,
            a: 0.0,
        }),

        // Secondary colors
        Attribute::ColorAddC => Some(Rgba {
            r: 0.0,
            g: value,
            b: value,
            a: 0.0,
        }),
        Attribute::ColorAddM => Some(Rgba {
            r: value,
            g: 0.0,
            b: value,
            a: 0.0,
        }),
        Attribute::ColorAddY => Some(Rgba {
            r: value,
            g: value,
            b: 0.0,
            a: 0.0,
        }),

        // Extended emitters (approximate!)
        Attribute::ColorAddRY => Some(Rgba {
            r: value,
            g: 0.5 * value,
            b: 0.0,
            a: 0.0,
        }), // amber
        Attribute::ColorAddGY => Some(Rgba {
            r: 0.5 * value,
            g: value,
            b: 0.0,
            a: 0.0,
        }), // lime
        Attribute::ColorAddGC => Some(Rgba {
            r: 0.0,
            g: value,
            b: 0.5 * value,
            a: 0.0,
        }),
        Attribute::ColorAddBC => Some(Rgba {
            r: 0.0,
            g: 0.5 * value,
            b: value,
            a: 0.0,
        }),
        Attribute::ColorAddBM => Some(Rgba {
            r: 0.5 * value,
            g: 0.0,
            b: value,
            a: 0.0,
        }),
        Attribute::ColorAddRM => Some(Rgba {
            r: value,
            g: 0.0,
            b: 0.5 * value,
            a: 0.0,
        }),

        // Whites
        Attribute::ColorAddW if use_white => Some(Rgba {
            r: value,
            g: value,
            b: value,
            a: 0.0,
        }),
        Attribute::ColorAddWW if use_white => Some(Rgba {
            r: value,
            g: 0.85 * value,
            b: 0.7 * value,
            a: 0.0,
        }),
        Attribute::ColorAddCW if use_white => Some(Rgba {
            r: 0.7 * value,
            g: 0.85 * value,
            b: value,
            a: 0.0,
        }),

        // UV (invisible → slight blue hint)
        Attribute::ColorAddUV => Some(Rgba {
            r: 0.2 * value,
            g: 0.0,
            b: 0.8 * value,
            a: 0.0,
        }),

        _ => None,
    }
}

pub fn subtractive_attribute_to_rgba_factor(attr: Attribute, value: f32) -> Option<Rgba> {
    match attr {
        Attribute::ColorSubR => Some(Rgba {
            r: 1.0 - value,
            g: 1.0,
            b: 1.0,
            a: 0.0,
        }),
        Attribute::ColorSubG => Some(Rgba {
            r: 1.0,
            g: 1.0 - value,
            b: 1.0,
            a: 0.0,
        }),
        Attribute::ColorSubB => Some(Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0 - value,
            a: 0.0,
        }),

        Attribute::ColorSubC => Some(Rgba {
            r: 1.0 - value,
            g: 1.0,
            b: 1.0,
            a: 0.0,
        }),
        Attribute::ColorSubM => Some(Rgba {
            r: 1.0,
            g: 1.0 - value,
            b: 1.0,
            a: 0.0,
        }),
        Attribute::ColorSubY => Some(Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0 - value,
            a: 0.0,
        }),

        _ => None,
    }
}
