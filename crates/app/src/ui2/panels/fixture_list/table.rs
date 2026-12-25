use std::collections::BTreeSet;

use demex_core::{
    fixture::{FixturePath, FixturePathMatchLevel},
    gdtf::Attribute,
};
use gpui_kit::{base::StyledExt, component::ActiveTheme, prelude::FluentBuilder, *};
use itertools::Itertools;

use crate::{
    engine::state::DemexUiState,
    ui2::{
        components::table::{Column, TableDelegate},
        window::set_attribute::SetAttributeWindow,
        wm::{WindowManager, edit_window::WindowManagerExtension},
    },
};

#[derive(Copy, Clone)]
pub enum FixtureListColumn {
    Id,
    Patch,
    Name,
    FixtureType,
    Attribute(Attribute),
}

pub struct FixtureListTable {
    columns: Vec<Column<FixtureListColumn>>,
}

impl FixtureListTable {
    pub fn new(cx: &App) -> Self {
        let columns = Self::build_columns(cx);
        Self { columns }
    }

    pub fn rebuild_columns(&mut self, cx: &App) {
        self.columns = Self::build_columns(cx);
    }

    fn build_columns(cx: &App) -> Vec<Column<FixtureListColumn>> {
        let mut base_columns = vec![
            Column::new(FixtureListColumn::Id, "Id").with_min_width(100.0),
            Column::new(FixtureListColumn::Patch, "Patch").with_min_width(60.0),
            Column::new(FixtureListColumn::Name, "Name").with_min_width(150.0),
            Column::new(FixtureListColumn::FixtureType, "Fixture Type").with_min_width(150.0),
        ];

        let all_attributes = DemexUiState::patch(cx)
            .read(cx)
            .fixtures()
            .flat_map(|f| f.attributes())
            .collect::<BTreeSet<_>>();

        base_columns.extend(all_attributes.into_iter().map(|&attr| {
            Column::new(FixtureListColumn::Attribute(attr), attr.to_string()).with_min_width(100.0)
        }));

        base_columns
    }
}

impl TableDelegate for FixtureListTable {
    type RowId = FixturePath;
    type ColId = FixtureListColumn;

    fn row_height(&self, _window: &Window) -> Pixels {
        px(30.0)
    }

    fn column_count(&self, _cx: &gpui_kit::App) -> usize {
        self.columns.len()
    }

    fn column(&self, col_ix: usize, _cx: &gpui_kit::App) -> &Column<Self::ColId> {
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

    fn edit_selection(
        &mut self,
        selection: &crate::ui2::components::table::TableSelection<Self>,
        cx: &mut App,
    ) where
        Self: Sized,
    {
        let Some(selected_col) = selection
            .selected_column_ix()
            .and_then(|col_ix| self.columns.get(col_ix))
        else {
            return;
        };

        match selected_col.id() {
            &FixtureListColumn::Attribute(attribute) => {
                WindowManager::open_edit_window::<SetAttributeWindow>(cx, move |window, cx| {
                    SetAttributeWindow::new(attribute, window, cx)
                });
            }
            _ => {}
        }
    }

    fn render_cell(
        &self,
        row_ix: &Self::RowId,
        col_ix: usize,
        _window: &mut gpui_kit::Window,
        cx: &App,
    ) -> impl gpui_kit::IntoElement {
        let column = &self.columns[col_ix];

        let patch = DemexUiState::patch(cx).read(cx);
        let fixture = patch.fixture(row_ix).unwrap();

        let highlight = DemexUiState::highlight(cx).read(cx).as_ref();

        let is_highlighted = highlight.is_some_and(|hl| {
            hl.selection()
                .has_fixture_with_level(&fixture.path(), FixturePathMatchLevel::NotSibling)
        });

        let programmer_values = DemexUiState::programmer_values(cx)
            .read(cx)
            .get(&fixture.path())
            .unwrap();

        match column.id() {
            FixtureListColumn::Id => div()
                .text_sm()
                .child(fixture.path().to_string())
                .into_any_element(),
            FixtureListColumn::Patch => div()
                .text_sm()
                .child(fixture.base_address().to_string())
                .into_any_element(),
            FixtureListColumn::Name => div()
                .text_sm()
                .when(is_highlighted, |div| div.text_color(cx.theme().red))
                .child(fixture.name().to_string())
                .into_any_element(),
            FixtureListColumn::FixtureType => div()
                .text_sm()
                .child(
                    fixture
                        .gdtf_fixture_type_name(patch)
                        .unwrap_or_else(|| "(unknown)".to_string())
                        .clone(),
                )
                .into_any_element(),
            FixtureListColumn::Attribute(attribute) => {
                let attribute_value = programmer_values.get(&attribute);

                if let Some(attribute_value) = attribute_value {
                    let is_active = !attribute_value.is_home();
                    let is_tagged = is_active; // NOTE: for now

                    div()
                        .size_full()
                        .bg(cx.theme().secondary)
                        .when(is_tagged, |div| div.bg(cx.theme().danger))
                        .when(is_active, |div| {
                            div.text_color(cx.theme().warning).font_bold()
                        })
                        .text_sm()
                        .child(attribute_value.to_opaque_string())
                        .into_any_element()
                } else {
                    div()
                        .size_full()
                        // setting the bg with a color with alpha=1.0 will
                        // also make sure, to not show the selection background color
                        // on this cell, when the row is selected
                        .bg(cx.theme().background)
                        .into_any_element()
                }
            }
        }
    }
}
