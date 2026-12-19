use demex_core::{
    fixture::{FixturePath, FixturePathMatchLevel},
    gdtf::Attribute,
};
use gpui_kit::{component::ActiveTheme, prelude::FluentBuilder, *};
use itertools::Itertools;

use crate::{
    engine::state::DemexUiState,
    ui2::components::table::{Column, TableDelegate},
};

pub struct FixtureListTable {
    columns: Vec<Column>,
}

impl Default for FixtureListTable {
    fn default() -> Self {
        Self {
            columns: vec![
                Column::new("id", "Id").with_min_width(100.0),
                Column::new("patch", "Patch").with_min_width(60.0),
                Column::new("name", "Name").with_min_width(150.0),
                Column::new("fixture_type", "Fixture Type").with_min_width(150.0),
                Column::new("dimmer", "Dimmer").with_min_width(100.0),
            ],
        }
    }
}

impl TableDelegate for FixtureListTable {
    type RowId = FixturePath;

    fn row_height(&self, _window: &Window) -> Pixels {
        px(30.0)
    }

    fn column_count(&self, _cx: &gpui_kit::App) -> usize {
        self.columns.len()
    }

    fn column(&self, col_ix: usize, _cx: &gpui_kit::App) -> &Column {
        &self.columns[col_ix]
    }

    fn root_row_ids(&self, cx: &App) -> impl Iterator<Item = Self::RowId> {
        log::debug!("called root row ids");
        DemexUiState::patch(cx)
            .read(cx)
            .root_fixtures()
            .map(|f| f.path())
            .sorted()
    }

    fn row_children(&self, row_id: &Self::RowId, cx: &App) -> impl Iterator<Item = Self::RowId> {
        DemexUiState::patch(cx)
            .read(cx)
            .direct_child_fixtures(*row_id)
            .map(|f| f.path())
            .sorted()
    }

    // fn perform_sort(
    //     &mut self,
    //     col_ix: usize,
    //     sort: gpui_kit::component::table::ColumnSort,
    //     _window: &mut gpui_kit::Window,
    //     _cx: &mut gpui_kit::Context<gpui_kit::component::table::TableState<Self>>,
    // ) {
    //     self._perform_sort(col_ix, sort);
    // }

    fn render_cell(
        &self,
        row_ix: &Self::RowId,
        col_ix: usize,
        _window: &mut gpui_kit::Window,
        cx: &App,
    ) -> impl gpui_kit::IntoElement {
        let column = &self.columns[col_ix];
        // let entry = &self.data[row_ix];

        let patch = DemexUiState::patch(cx).read(cx);
        let fixture = patch.fixture(row_ix).unwrap();

        let highlight = DemexUiState::highlight(cx).read(cx).as_ref();

        let is_highlighted = highlight.is_some_and(|hl| {
            hl.selection()
                .has_fixture_with_level(&fixture.path(), FixturePathMatchLevel::NotSibling)
        });

        let fixture_values = DemexUiState::fixture_values(cx)
            .read(cx)
            .get(&fixture.path())
            .unwrap();

        match column.id().as_ref() {
            "id" => div()
                .text_sm()
                .child(fixture.path().to_string())
                .into_any_element(),
            "patch" => div()
                .text_sm()
                .child(fixture.base_address().to_string())
                .into_any_element(),
            "name" => div()
                .text_sm()
                .when(is_highlighted, |div| div.text_color(cx.theme().red))
                .child(fixture.name().to_string())
                .into_any_element(),
            "fixture_type" => div()
                .text_sm()
                .child(
                    fixture
                        .gdtf_fixture_type_name(patch)
                        .unwrap_or_else(|| "(unknown)".to_string())
                        .clone(),
                )
                .into_any_element(),
            "dimmer" => {
                let dimmer_value = fixture_values.get(&Attribute::Dimmer);
                let is_home = dimmer_value.as_ref().is_some_and(|val| val.is_home());

                div()
                    .text_sm()
                    .when(!is_home, |div| div.text_color(cx.theme().yellow))
                    .child(
                        dimmer_value
                            .map(|val| val.to_opaque_string())
                            .unwrap_or_else(|| "-".to_string()),
                    )
                    .into_any_element()
            }
            _ => unreachable!(),
        }
    }
}
