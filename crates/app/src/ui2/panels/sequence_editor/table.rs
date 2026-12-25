use std::{collections::HashMap, rc::Rc};

use demex_core::{
    Action, Object, PoolType,
    functions::set_function::ObjectSetPropertyArgs,
    sequence::{
        cue::{CueFadingFunction, CueIdx, CueOut, CueProperty},
        frontend::FrontendCue,
    },
};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme, Sizable,
        button::{Button, ButtonVariants},
        checkbox::Checkbox,
        menu::{DropdownMenu, PopupMenuItem},
    },
    *,
};
use strum::IntoEnumIterator;

use crate::{
    engine::{DemexEngineHandler, state::DemexUiState},
    ui2::{
        components::table::{Column, TableDelegate},
        config::AppConfigExt,
        window::{edit_cue_trigger::EditCueTriggerWindow, set_property::SetPropertyWindow},
        wm::{WindowManager, edit_window::WindowManagerExtension},
    },
};

pub(super) struct SequenceEditorTableData {
    pub sequence_id: u32,
    pub cues: Vec<FrontendCue>,
    pub cue_out: CueOut,
}

impl SequenceEditorTableData {
    pub fn num_cues(&self) -> usize {
        self.cues.len() + 1
    }

    pub fn is_cue_out(&self, cue_idx: usize) -> bool {
        cue_idx == self.cues.len()
    }
}

#[derive(Clone)]
pub enum SequenceEditorColumn {
    Id,
    Name,
    Insert,
    InFade,
    InDelay,
    SnapPercent,
    Block,
    MoveInBlack,
    Trigger,
    FadingFunction,
}

impl SequenceEditorColumn {
    fn property(&self) -> Option<CueProperty> {
        match self {
            SequenceEditorColumn::Id => None,
            SequenceEditorColumn::Name => Some(CueProperty::Name),
            SequenceEditorColumn::Insert => None,
            SequenceEditorColumn::InFade => Some(CueProperty::InFade),
            SequenceEditorColumn::InDelay => Some(CueProperty::InDelay),
            SequenceEditorColumn::SnapPercent => Some(CueProperty::SnapPercent),
            SequenceEditorColumn::Block => Some(CueProperty::Block),
            SequenceEditorColumn::MoveInBlack => Some(CueProperty::MoveInBlack),
            SequenceEditorColumn::Trigger => Some(CueProperty::Trigger),
            SequenceEditorColumn::FadingFunction => Some(CueProperty::FadingFunction),
        }
    }
}

pub struct SequenceEditorTable {
    data: Option<SequenceEditorTableData>,

    active_cues: HashMap<usize, std::time::Instant>,

    next_render: Option<Task<()>>,

    columns: Vec<Column<SequenceEditorColumn>>,
}

impl SequenceEditorTable {
    pub fn new(data: Option<SequenceEditorTableData>) -> Self {
        Self {
            data,
            active_cues: HashMap::new(),
            columns: vec![
                Column::new(SequenceEditorColumn::Id, "Id").with_min_width(60.0),
                Column::new(SequenceEditorColumn::Name, "Name").with_min_width(150.0),
                Column::new(SequenceEditorColumn::Insert, "").with_min_width(50.0),
                Column::new(SequenceEditorColumn::InFade, "In Fade").with_min_width(60.0),
                Column::new(SequenceEditorColumn::InDelay, "In Delay").with_min_width(60.0),
                Column::new(SequenceEditorColumn::SnapPercent, "Snap %").with_min_width(60.0),
                Column::new(SequenceEditorColumn::Block, "Block").with_min_width(60.0),
                Column::new(SequenceEditorColumn::MoveInBlack, "Move In Black")
                    .with_min_width(60.0),
                Column::new(SequenceEditorColumn::Trigger, "Trigger").with_min_width(80.0),
                Column::new(SequenceEditorColumn::FadingFunction, "Fading").with_min_width(80.0),
            ],
            next_render: None,
        }
    }

    pub fn update_data(&mut self, data: Option<SequenceEditorTableData>) {
        self.data = data;
        self.active_cues.clear();
    }

    pub fn update_active_cues(&mut self, active_cues: Option<Vec<demex_core::ActiveCue>>) {
        if let Some(active_cues) = active_cues {
            self.active_cues = active_cues
                .into_iter()
                .map(|a| (a.cue_idx, a.activated_at))
                .collect();
        } else {
            self.active_cues.clear();
        }
    }

    pub fn cue_activated(&mut self, cue_idx: usize, at: std::time::Instant) {
        self.active_cues.insert(cue_idx, at);
    }

    pub fn cue_deactivated(&mut self, cue_idx: usize) {
        self.active_cues.remove(&cue_idx);
    }

    pub fn executor_stop(&mut self) {
        self.active_cues.clear();
    }

    fn set_property(
        (seq_id, cue_idx): (u32, Option<CueIdx>),
        key: CueProperty,
        value: impl ToString,
        cx: &mut App,
    ) {
        DemexEngineHandler::engine(cx).exec_ui(Action::ObjectSetProperty(ObjectSetPropertyArgs {
            object_range: match cue_idx {
                Some(cue_idx) => Object::cue(seq_id, cue_idx),
                None => Object::cue_out(seq_id),
            }
            .into(),
            key: key.to_string(),
            value: value.to_string(),
        }));
    }
}

impl TableDelegate for SequenceEditorTable {
    type RowId = usize;
    type ColId = SequenceEditorColumn;

    fn column_count(&self, _cx: &gpui_kit::App) -> usize {
        self.columns.len()
    }

    fn root_row_ids(&self, _cx: &App) -> impl Iterator<Item = Self::RowId> {
        self.data
            .as_ref()
            .map(|d| 0..d.num_cues())
            .into_iter()
            .flatten()
    }

    fn column(
        &self,
        col_ix: usize,
        _cx: &App,
    ) -> &crate::ui2::components::table::Column<Self::ColId> {
        &self.columns[col_ix]
    }
    //
    //     fn render_header(
    //         &mut self,
    //         _window: &mut gpui_kit::Window,
    //         cx: &mut Context<TableState<Self>>,
    //     ) -> gpui_kit::Stateful<gpui_kit::Div> {
    //         if !self.active_cues.is_empty() {
    //             let _ = self.next_render.take();
    //
    //             self.next_render = Some(cx.spawn(async |this, cx| {
    //                 cx.background_executor()
    //                     .timer(Duration::from_secs_f64(1.0 / 60.0))
    //                     .await;
    //
    //                 let _ = this.update(cx, |this, cx| {
    //                     this.refresh(cx);
    //                     cx.notify();
    //                 });
    //             }));
    //         }
    //
    //         div().id("header")
    //     }

    fn edit_selection(
        &mut self,
        selection: &crate::ui2::components::table::TableSelection<Self>,
        cx: &mut App,
    ) where
        Self: Sized,
    {
        let Some(data) = self.data.as_ref() else {
            return;
        };

        let Some(column) = selection
            .selected_column_ix()
            .and_then(|ix| self.columns.get(ix))
        else {
            return;
        };

        let Some(property) = column.id().property() else {
            return;
        };

        let objects = selection
            .row_ids()
            .iter()
            .map(|&row_id| {
                if data.is_cue_out(row_id) {
                    Object::SequenceCueOut(data.sequence_id)
                } else {
                    let cue = &data.cues[row_id];
                    Object::SequenceCue(data.sequence_id, cue.cue_idx)
                }
            })
            .collect::<Vec<_>>();

        WindowManager::open_edit_window::<SetPropertyWindow>(cx, move |window, cx| {
            SetPropertyWindow::new(objects, property, window, cx)
        });
    }

    fn render_cell(
        &self,
        &row_id: &Self::RowId,
        col_ix: usize,
        window: &mut gpui_kit::Window,
        cx: &App,
    ) -> impl gpui_kit::IntoElement {
        let Some(data) = self.data.as_ref() else {
            return div().into_any_element();
        };

        let column = &self.columns[col_ix];

        if data.is_cue_out(row_id) {
            // this is the "CueOut"
            return self
                .render_cue_out(&data, column, window, cx)
                .into_any_element();
        }

        let cue = &data.cues[row_id];

        let activated_at = self.active_cues.get(&row_id).copied();
        let current_fade = activated_at
            .map(|a| (a.elapsed().as_secs_f32() - cue.in_delay) / cue.in_fade)
            .map(|f| f.clamp(0.0, 1.0))
            .unwrap_or(0.0);

        let sequence_id = data.sequence_id;
        let cue_idx = cue.cue_idx;

        match column.id() {
            SequenceEditorColumn::Id => div()
                .flex()
                .items_center()
                .size_full()
                .child(cue_idx.to_string())
                .into_any_element(),
            SequenceEditorColumn::Name => div()
                .size_full()
                .relative()
                .flex()
                .items_center()
                .child(
                    div()
                        .bg(cx.theme().blue)
                        .absolute()
                        .top_0()
                        .left_0()
                        .h_full()
                        .w(DefiniteLength::Fraction(current_fade)),
                )
                .child(
                    Button::new("edit-name")
                        .on_click(move |_, _, cx| {
                            WindowManager::open_edit_window::<SetPropertyWindow>(
                                cx,
                                move |window, cx| {
                                    SetPropertyWindow::single(
                                        Object::SequenceCue(sequence_id, cue_idx),
                                        CueProperty::Name,
                                        window,
                                        cx,
                                    )
                                },
                            );
                        })
                        .text()
                        .label(cue.name.clone()),
                )
                .into_any_element(),
            SequenceEditorColumn::Insert => div()
                .size_full()
                .flex()
                .justify_center()
                .items_center()
                .child(
                    Button::new("insert")
                        .ghost()
                        .icon(IconName::ExternalLink)
                        .on_click(move |_, _, cx| {
                            cx.defer(move |cx| {
                                DemexUiState::update_command_input_state(cx, |state, cx| {
                                    state.append_pool_item(
                                        PoolType::SequenceCue(sequence_id),
                                        cue_idx.into(),
                                        cx,
                                    );
                                });
                            });
                        }),
                )
                .into_any_element(),
            SequenceEditorColumn::InFade => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Button::new("edit-in-fade")
                        .on_click(move |_, _, cx| {
                            WindowManager::open_edit_window::<SetPropertyWindow>(
                                cx,
                                move |window, cx| {
                                    SetPropertyWindow::single(
                                        Object::SequenceCue(sequence_id, cue_idx),
                                        CueProperty::InFade,
                                        window,
                                        cx,
                                    )
                                },
                            );
                        })
                        .text()
                        .label(format!("{:.2}s", cue.in_fade)),
                )
                .into_any_element(),
            SequenceEditorColumn::InDelay => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Button::new("edit-in-delay")
                        .on_click(move |_, _, cx| {
                            WindowManager::open_edit_window::<SetPropertyWindow>(
                                cx,
                                move |window, cx| {
                                    SetPropertyWindow::single(
                                        Object::SequenceCue(sequence_id, cue_idx),
                                        CueProperty::InDelay,
                                        window,
                                        cx,
                                    )
                                },
                            );
                        })
                        .text()
                        .label(format!("{:.2}s", cue.in_delay)),
                )
                .into_any_element(),
            SequenceEditorColumn::SnapPercent => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Button::new("edit-snap-percent")
                        .on_click(move |_, _, cx| {
                            WindowManager::open_edit_window::<SetPropertyWindow>(
                                cx,
                                move |window, cx| {
                                    SetPropertyWindow::single(
                                        Object::SequenceCue(sequence_id, cue_idx),
                                        CueProperty::SnapPercent,
                                        window,
                                        cx,
                                    )
                                },
                            );
                        })
                        .text()
                        .label(format!("{}%", cue.snap_percent * 100.0)),
                )
                .into_any_element(),
            SequenceEditorColumn::Block => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Checkbox::new("edit-block")
                        .with_size(cx.ui_config().ui_size())
                        .checked(cue.block)
                        .on_click(move |value, _, cx| {
                            Self::set_property(
                                (sequence_id, Some(cue_idx)),
                                CueProperty::Block,
                                value,
                                cx,
                            );
                        }),
                )
                .into_any_element(),
            SequenceEditorColumn::MoveInBlack => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Checkbox::new("edit-mib")
                        .with_size(cx.ui_config().ui_size())
                        .checked(cue.move_in_black)
                        .on_click(move |value, _, cx| {
                            Self::set_property(
                                (sequence_id, Some(cue_idx)),
                                CueProperty::MoveInBlack,
                                value,
                                cx,
                            );
                        }),
                )
                .into_any_element(),
            SequenceEditorColumn::Trigger => Button::new("edit-trigger")
                .ghost()
                .label(cue.trigger.to_pretty_string())
                .on_click(move |_, _, cx| {
                    WindowManager::open_edit_window::<EditCueTriggerWindow>(
                        cx,
                        move |window, cx| {
                            EditCueTriggerWindow::new(sequence_id, cue_idx, window, cx)
                        },
                    );
                })
                .into_any_element(),
            SequenceEditorColumn::FadingFunction => Button::new("edit-fading")
                .ghost()
                .label(format!("{}", cue.fading_function))
                .dropdown_menu({
                    move |mut menu, _, _| {
                        for ff in CueFadingFunction::iter() {
                            menu = menu.item(PopupMenuItem::Item {
                                icon: None,
                                label: ff.to_string().into(),
                                disabled: false,
                                checked: false,
                                action: None,
                                is_link: false,
                                danger: false,
                                handler: Some(Rc::new(move |_, _, cx| {
                                    Self::set_property(
                                        (sequence_id, Some(cue_idx)),
                                        CueProperty::FadingFunction,
                                        ff,
                                        cx,
                                    );
                                })),
                            })
                        }
                        menu
                    }
                })
                .into_any_element(),
        }
    }
}

impl SequenceEditorTable {
    fn render_cue_out(
        &self,
        data: &SequenceEditorTableData,
        column: &Column<SequenceEditorColumn>,
        _window: &mut Window,
        _cx: &App,
    ) -> impl IntoElement {
        let cue_out = &data.cue_out;
        let sequence_id = data.sequence_id;

        match column.id() {
            SequenceEditorColumn::Name => div()
                .flex()
                .items_center()
                .size_full()
                .child("CueOut")
                .into_any_element(),
            SequenceEditorColumn::InFade => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Button::new("edit-in-fade")
                        .on_click(move |_, _, cx| {
                            WindowManager::open_edit_window::<SetPropertyWindow>(
                                cx,
                                move |window, cx| {
                                    SetPropertyWindow::single(
                                        Object::SequenceCueOut(sequence_id),
                                        CueProperty::InFade,
                                        window,
                                        cx,
                                    )
                                },
                            );
                        })
                        .text()
                        .label(format!("{:.2}s", cue_out.fade)),
                )
                .into_any_element(),
            SequenceEditorColumn::FadingFunction => Button::new("edit-fading")
                .ghost()
                .label(format!("{}", cue_out.fading_function))
                .dropdown_menu({
                    move |mut menu, _, _| {
                        for ff in CueFadingFunction::iter() {
                            menu = menu.item(PopupMenuItem::Item {
                                icon: None,
                                label: ff.to_string().into(),
                                disabled: false,
                                checked: false,
                                action: None,
                                is_link: false,
                                danger: false,
                                handler: Some(Rc::new(move |_, _, cx| {
                                    Self::set_property(
                                        (sequence_id, None),
                                        CueProperty::FadingFunction,
                                        ff,
                                        cx,
                                    );
                                })),
                            })
                        }
                        menu
                    }
                })
                .into_any_element(),
            _ => div()
                .flex()
                .items_center()
                .size_full()
                .child("-")
                .into_any_element(),
        }
    }
}
