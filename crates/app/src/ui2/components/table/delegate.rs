use std::hash::Hash;

use gpui_kit::{App, Window, prelude::*};

use crate::ui2::components::table::{Column, TableSelection};

pub trait TableDelegate {
    type RowId: Clone + Eq + Hash;

    fn column_count(&self, cx: &App) -> usize;
    fn column(&self, col_ix: usize, cx: &App) -> &Column;

    fn root_row_ids(&self, cx: &App) -> Vec<Self::RowId>;

    fn row_children(&self, _row_id: &Self::RowId, _cx: &App) -> Vec<Self::RowId> {
        Vec::new()
    }

    fn edit_selection(&self, _selection: &TableSelection<Self>, _cx: &App)
    where
        Self: Sized,
    {
    }

    fn delete_selection(&self, _selection: &TableSelection<Self>, _cx: &App)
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
