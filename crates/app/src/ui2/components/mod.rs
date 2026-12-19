use gpui_kit::App;

pub mod number_input_grid;

pub mod context;

pub mod wave_editor;

pub mod effect_speed_editor;
pub mod runtime_phase_editor;

pub mod pan_tilt_editor;

pub mod table;

pub(super) fn init(cx: &mut App) {
    table::init(cx);
}
