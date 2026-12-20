use std::hash::Hash;

use gpui_kit::{App, Pixels, Window, prelude::*, px};

use crate::ui2::components::table::{Column, TableSelection};

pub trait TableDelegate {
    type RowId: std::fmt::Debug + Clone + Eq + Hash;
    type ColId: Clone;

    fn row_height(&self, _window: &Window) -> Pixels {
        // window.line_height()
        px(40.0)
    }

    fn column_count(&self, cx: &App) -> usize;
    fn column(&self, col_ix: usize, cx: &App) -> &Column<Self::ColId>;

    fn root_row_ids(&self, cx: &App) -> impl Iterator<Item = Self::RowId>;

    fn row_children(&self, _row_id: &Self::RowId, _cx: &App) -> impl Iterator<Item = Self::RowId> {
        std::iter::empty()
    }

    fn edit_selection(&mut self, _selection: &TableSelection<Self>, _cx: &mut App)
    where
        Self: Sized,
    {
    }

    fn delete_selection(&mut self, _selection: &TableSelection<Self>, _cx: &mut App)
    where
        Self: Sized,
    {
    }

    fn render_cell(
        &self,
        row_id: &Self::RowId,
        col_ix: usize,
        window: &mut Window,
        cx: &App,
    ) -> impl IntoElement
    where
        Self: Sized;
}
