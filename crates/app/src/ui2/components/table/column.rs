use gpui_kit::{Pixels, SharedString, px};

#[derive(Clone)]
pub struct Column<I> {
    id: I,
    label: SharedString,
    min_width: Pixels,
}

impl<I> Column<I> {
    pub fn new(id: impl Into<I>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            min_width: px(100.0),
        }
    }

    pub fn id(&self) -> &I {
        &self.id
    }

    pub fn label(&self) -> &SharedString {
        &self.label
    }

    pub fn min_width(&self) -> Pixels {
        self.min_width
    }

    pub fn with_min_width(mut self, min_width: impl Into<Pixels>) -> Self {
        self.min_width = min_width.into();
        self
    }
}
