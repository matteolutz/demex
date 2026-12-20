use std::ops::Range;

use gpui_kit::{
    assets::IconName,
    base::{ElementExt, StyledExt, h_flex},
    component::{ActiveTheme, Colorize, Icon, Sizable, Size, scroll::ScrollableElement},
    prelude::FluentBuilder,
    *,
};

mod column;
mod delegate;
mod selection;
mod state;

pub use column::*;
pub use delegate::*;
pub use state::*;

pub use selection::*;

mod action {
    use gpui_kit::{App, KeyBinding, actions};

    use crate::ui2::ext::KeyBindingExt;

    actions!(
        root,
        [
            ClearSelection,
            EditSelection,
            DeleteSelection,
            ToggleExpandSelection,
            NextColumn,
            PrevColumn,
            NextRow,
            PrevRow,
            ExtendSelectionNext,
            ExtendSelectionPrev,
            SelectAll,
        ]
    );

    pub const KEY_CONTEXT: &str = "Table";

    pub fn init(cx: &mut App) {
        cx.bind_keys([
            KeyBinding::load_action("escape", ClearSelection, Some(KEY_CONTEXT), cx),
            KeyBinding::load_action("enter", EditSelection, Some(KEY_CONTEXT), cx),
            KeyBinding::load_action("delete", DeleteSelection, Some(KEY_CONTEXT), cx),
            KeyBinding::load_action("backspace", DeleteSelection, Some(KEY_CONTEXT), cx),
            KeyBinding::load_action("tab", ToggleExpandSelection, Some(KEY_CONTEXT), cx),
            KeyBinding::load_action("right", NextColumn, Some(KEY_CONTEXT), cx),
            KeyBinding::load_action("left", PrevColumn, Some(KEY_CONTEXT), cx),
            KeyBinding::load_action("down", NextRow, Some(KEY_CONTEXT), cx),
            KeyBinding::load_action("up", PrevRow, Some(KEY_CONTEXT), cx),
            KeyBinding::load_action("secondary-down", ExtendSelectionNext, Some(KEY_CONTEXT), cx),
            KeyBinding::load_action("secondary-up", ExtendSelectionPrev, Some(KEY_CONTEXT), cx),
            KeyBinding::load_action("secondary-a", SelectAll, Some(KEY_CONTEXT), cx),
        ]);
    }
}

pub(super) fn init(cx: &mut App) {
    action::init(cx);
}

#[derive(IntoElement)]
pub struct Table<D: TableDelegate + 'static> {
    state: Entity<TableState<D>>,
}

impl<D: TableDelegate + 'static> Table<D> {
    pub fn new(state: &Entity<TableState<D>>) -> Self {
        Self {
            state: state.clone(),
        }
    }
}

impl<D: TableDelegate + 'static> RenderOnce for Table<D> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (header, body) = self.state.update(cx, |state, cx| {
            (
                state.render_header(window, cx).into_any_element(),
                state.render_body(window, cx).into_any_element(),
            )
        });

        let focus_handle = &self.state.read(cx).focus_handle;

        div()
            .id("table")
            .track_focus(focus_handle)
            .key_context(action::KEY_CONTEXT)
            .overflow_x_scrollbar()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(cx.theme().table)
            .on_prepaint({
                let state = self.state.clone();
                move |bounds, _, cx| {
                    state.update(cx, |state, cx| {
                        if state.bounds != bounds {
                            state.bounds = bounds;
                            state.reset_column_widths(cx)
                        }
                    })
                }
            })
            .on_action::<action::ClearSelection>({
                let state = self.state.clone();
                move |_, _window, cx| {
                    state.update(cx, |state, cx| state.clear_selection(cx));
                }
            })
            .on_action::<action::ToggleExpandSelection>({
                let state = self.state.clone();
                move |_, _window, cx| {
                    state.update(cx, |state, cx| state.toggle_expand_selected_rows(cx));
                }
            })
            .on_action::<action::SelectAll>({
                let state = self.state.clone();
                move |_, _window, cx| {
                    state.update(cx, |state, cx| {
                        state.select_all(None, cx);
                    });
                }
            })
            .on_action::<action::NextColumn>({
                let state = self.state.clone();
                move |_, _window, cx| {
                    state.update(cx, |state, cx| {
                        let ix = state.selected_column_ix(cx).unwrap_or(0) + 1;
                        state.set_selected_column_ix(ix, cx);
                    });
                }
            })
            .on_action::<action::PrevColumn>({
                let state = self.state.clone();
                move |_, _window, cx| {
                    state.update(cx, |state, cx| {
                        let ix = state.selected_column_ix(cx).unwrap_or(0).saturating_sub(1);
                        state.set_selected_column_ix(ix, cx);
                    });
                }
            })
            .on_action::<action::NextRow>({
                let state = self.state.clone();
                move |_, _window, cx| {
                    state.update(cx, |state, cx| state.move_selection_by(1, false, cx));
                }
            })
            .on_action::<action::PrevRow>({
                let state = self.state.clone();
                move |_, _window, cx| {
                    state.update(cx, |state, cx| state.move_selection_by(-1, false, cx));
                }
            })
            .on_action::<action::ExtendSelectionNext>({
                let state = self.state.clone();
                move |_, _window, cx| {
                    state.update(cx, |state, cx| state.move_selection_by(1, true, cx));
                }
            })
            .on_action::<action::ExtendSelectionPrev>({
                let state = self.state.clone();
                move |_, _window, cx| {
                    state.update(cx, |state, cx| state.move_selection_by(-1, true, cx));
                }
            })
            .on_action::<action::EditSelection>({
                let state = self.state.clone();
                move |_, _window, cx| {
                    state.update(cx, |state, cx| state.edit_selection(cx));
                }
            })
            .on_action::<action::DeleteSelection>({
                let state = self.state.clone();
                move |_, _window, cx| {
                    state.update(cx, |state, cx| state.delete_selection(cx));
                }
            })
            .child(header)
            .child(body)
    }
}

impl<D: TableDelegate + 'static> TableState<D> {
    fn row_height(&self, window: &Window) -> Pixels {
        self.delegate().row_height(window)
    }

    fn column_width(&self, col_ix: usize) -> Pixels {
        self.column_widths[col_ix]
    }

    fn is_last_column(&self, col_ix: usize, cx: &Context<Self>) -> bool {
        col_ix == self.delegate().column_count(cx) - 1
    }

    pub fn render_header(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let height = self.row_height(window);
        let column_count = self.delegate().column_count(cx);

        let headers = (0..column_count)
            .map(|col_ix| self.render_header_cell(col_ix, cx).into_any_element())
            .collect::<Vec<_>>();

        h_flex()
            .id("table-head")
            // .w_full()
            .min_w_full() // NOTE: x-scroll
            .min_h(height)
            .max_h(height)
            .bg(cx.theme().table_head)
            .children(headers)
    }

    fn render_header_cell(&self, col_ix: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let label = self.delegate().column(col_ix, cx).label().to_owned();

        div()
            .id(ElementId::named_usize("table-header-cell", col_ix))
            .w(self.column_width(col_ix))
            .h_full()
            .px_1()
            .flex_shrink_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .bg(cx.theme().table_head)
            .border_b_1()
            .when(!self.is_last_column(col_ix, cx), |e| e.border_r_1())
            .border_color(cx.theme().table_row_border)
            /*.hover(|e| e.bg(cx.theme().table_head.hover()))
            .active(|e| e.bg(cx.theme().table_head.active()))*/
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.select_all(Some(col_ix), cx);
                }),
            )
            .font_semibold()
            .text_sm()
            .child(label)
    }

    pub fn render_body(&self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let visible_rows = self.visible_rows(cx);
        let row_count = visible_rows.len();

        uniform_list(
            "table-list",
            row_count,
            cx.processor(move |this, range: Range<usize>, window, cx| {
                range
                    .map(|row_ix| {
                        let (row_id, depth) = &visible_rows[row_ix];
                        this.render_row(*depth, row_id, row_ix, row_count, window, cx)
                            .into_any_element()
                    })
                    .collect()
            }),
        )
        .flex()
        .flex_col()
        // .size_full()
        .h_full()
        .min_w_full() // NOTE: x-scroll
        .with_sizing_behavior(ListSizingBehavior::Infer)
        .track_scroll(&self.vertical_scroll_handle)
    }

    fn render_row(
        &self,
        depth: usize,
        row_id: &D::RowId,
        row_ix: usize,
        total_rows: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let row_height = self.row_height(window);
        let column_count = self.delegate().column_count(cx);

        let is_row_selected = self.selection_contains(row_id, cx);
        let bg = if is_row_selected {
            cx.theme().table_active.darken(0.5)
        } else if row_ix % 2 == 0 {
            cx.theme().table
        } else {
            cx.theme().table_even
        };

        let cells = (0..column_count)
            .map(|col_ix| self.render_cell(row_id, col_ix, depth, window, cx))
            .collect::<Vec<_>>();

        h_flex()
            .id(ElementId::named_usize("table-row", row_ix))
            .w_full()
            .min_h(row_height)
            .max_h(row_height)
            .bg(bg)
            .when(row_ix + 1 < total_rows, |e| {
                e.border_b_1().border_color(cx.theme().table_row_border)
            })
            .when(is_row_selected, |e| {
                e.border_color(cx.theme().table_active_border.darken(0.5))
            })
            /* .hover(|e| e.bg(bg.hover()))
            .active(|e| e.bg(bg.active()))*/
            .children(cells)
    }

    fn render_cell(
        &self,
        row_id: &D::RowId,
        col_ix: usize,
        depth: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_selected_cell = self.is_cell_selected(row_id, col_ix, cx);
        // let is_above_selected = self.is_cell_above_selected(row_id, col_ix, cx);
        // let is_below_selected = self.is_cell_below_selected(row_id, col_ix, cx);

        let base = div()
            .relative()
            .w(self.column_width(col_ix))
            .h_full()
            .flex_shrink_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .flex()
            .items_center()
            .when(!self.is_last_column(col_ix, cx), |e| {
                e.border_r_1().border_color(cx.theme().table_row_border)
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener({
                    let row_id = row_id.clone();
                    move |this, event: &MouseDownEvent, _, cx| {
                        this.on_cell_mouse_down(
                            row_id.clone(),
                            col_ix,
                            event.modifiers.secondary(cx),
                            event.position,
                            cx,
                        );
                    }
                }),
            )
            .on_mouse_move(cx.listener({
                let row_id = row_id.clone();
                move |this, event: &MouseMoveEvent, _, cx| {
                    this.on_cell_mouse_move(row_id.clone(), event.modifiers.secondary(cx), cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this, _event, _, cx| {
                    this.on_cell_mouse_up(cx);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(move |this, _event, _, cx| {
                    this.on_cell_mouse_up_out(cx);
                }),
            );

        let content = self.render_cell_content(row_id, col_ix, depth, window, cx);

        base.child(content)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .when(is_selected_cell, |e| {
                        e.bg(cx.theme().table_active).child(
                            div()
                                .absolute()
                                .inset_0()
                                .border_1()
                                // .when(is_above_selected, |e| e.border_t_0())
                                // .when(is_below_selected, |e| e.border_b_0())
                                .border_color(cx.theme().table_active_border),
                        )
                    }),
            )
    }

    fn render_cell_content(
        &self,
        row_id: &D::RowId,
        col_ix: usize,
        depth: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let base = self
            .delegate()
            .render_cell(row_id, col_ix, window, cx)
            .into_any_element();

        if !self.is_tree() || col_ix != 0 {
            return base;
        }

        self.render_tree_cell(base, row_id, depth, window, cx)
    }

    fn render_tree_cell(
        &self,
        base: AnyElement,
        row_id: &D::RowId,
        depth: usize,
        _window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let is_collapsible = self.is_collapsible(row_id);
        let is_expanded = self.is_expanded(row_id);

        let prefix = self
            .render_tree_prefix(row_id, depth, is_collapsible, is_expanded, cx)
            .into_any_element();

        h_flex()
            .h_full()
            .when(depth == 0, |e| e.font_weight(FontWeight::BOLD))
            .when(depth > 0, |e| e.text_color(cx.theme().secondary_foreground))
            .child(prefix)
            .child(base)
            .into_any_element()
    }

    fn render_tree_prefix(
        &self,
        row_id: &D::RowId,
        depth: usize,
        is_collapsible: bool,
        is_expanded: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut items = Vec::with_capacity(depth + 1);
        let indent = px(20.0);

        for level in 0..=depth {
            let item = if level == 0 && is_collapsible {
                self.render_expand_button(row_id.clone(), is_expanded, indent, cx)
                    .into_any_element()
            } else {
                div().w(indent).h_full().into_any_element()
            };

            items.push(item);
        }

        h_flex().flex_row_reverse().children(items)
    }

    fn render_expand_button(
        &self,
        row_id: D::RowId,
        expanded: bool,
        size: Pixels,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let icon = if expanded {
            Icon::new(IconName::ChevronDown).with_size(Size::XSmall)
        } else {
            Icon::new(IconName::ChevronRight).with_size(Size::XSmall)
        };

        h_flex()
            .id("expand-button")
            .w(size)
            .h_full()
            .justify_center()
            .block_mouse_except_scroll()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.rows.toggle_expanded(row_id.clone());
                cx.notify();
            }))
            .child(icon)
    }
}
