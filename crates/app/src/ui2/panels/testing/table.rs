use demex_core::fixture::FixturePath;
use gpui_kit::IntoElement;

use crate::{
    engine::state::DemexUiState,
    ui2::components::table::{Column, TableDelegate},
};

pub struct TestingTable {
    columns: Vec<Column>,
}

impl Default for TestingTable {
    fn default() -> Self {
        Self {
            columns: vec![
                Column::new("fid", "Fixture ID"),
                Column::new("name", "Name"),
            ],
        }
    }
}

impl TableDelegate for TestingTable {
    type RowId = FixturePath;

    fn column_count(&self, _cx: &gpui_kit::App) -> usize {
        self.columns.len()
    }

    fn column(&self, col_ix: usize, _cx: &gpui_kit::App) -> &crate::ui2::components::table::Column {
        &self.columns[col_ix]
    }

    fn root_row_ids(&self, cx: &gpui_kit::App) -> Vec<Self::RowId> {
        DemexUiState::patch(cx)
            .read(cx)
            .fixtures()
            .filter(|fixture| fixture.path().is_root_fixture())
            .map(|fixture| fixture.path())
            .collect()
    }

    fn row_children(&self, row_id: &Self::RowId, cx: &gpui_kit::App) -> Vec<Self::RowId> {
        DemexUiState::patch(cx)
            .read(cx)
            .fixtures()
            .filter(|fixture| fixture.path().starts_with(row_id))
            .map(|fixture| fixture.path())
            .collect()
    }

    fn render_cell(
        &self,
        row_id: &Self::RowId,
        col_ix: usize,
        _window: &mut gpui_kit::Window,
        cx: &gpui_kit::App,
    ) -> impl gpui_kit::prelude::IntoElement
    where
        Self: Sized,
    {
        let col = &self.columns[col_ix];
        let fixture = DemexUiState::patch(cx).read(cx).fixture(row_id).unwrap();

        match col.id().as_str() {
            "fid" => row_id.to_string().into_any_element(),
            "name" => fixture.name().to_string().into_any_element(),
            _ => unreachable!(),
        }
    }
}
