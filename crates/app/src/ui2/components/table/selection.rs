use crate::ui2::components::table::TableDelegate;

pub enum TableSelection<D: TableDelegate> {
    Rows(Vec<D::RowId>),

    Columns {
        column_ix: usize,
        rows: Vec<D::RowId>,
    },
}

impl<D: TableDelegate> std::fmt::Debug for TableSelection<D> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rows(rows) => f
                .debug_tuple("Rows")
                .field(
                    &rows
                        .iter()
                        .map(|id| format!("{:?}", id))
                        .collect::<Vec<_>>(),
                )
                .finish(),
            Self::Columns { column_ix, rows } => f
                .debug_struct("Columns")
                .field("column_ix", column_ix)
                .field(
                    "rows",
                    &rows
                        .iter()
                        .map(|id| format!("{:?}", id))
                        .collect::<Vec<_>>(),
                )
                .finish(),
        }
    }
}

impl<D: TableDelegate> Clone for TableSelection<D> {
    fn clone(&self) -> Self {
        match self {
            Self::Rows(arg0) => Self::Rows(arg0.clone()),
            Self::Columns { column_ix, rows } => Self::Columns {
                column_ix: column_ix.clone(),
                rows: rows.clone(),
            },
        }
    }
}

impl<D: TableDelegate> Default for TableSelection<D> {
    fn default() -> Self {
        Self::empty()
    }
}

impl<D: TableDelegate> TableSelection<D> {
    pub fn empty() -> Self {
        Self::Rows(Vec::new())
    }

    pub fn row_ids(&self) -> &[D::RowId] {
        match self {
            TableSelection::Rows(rows) => rows,
            TableSelection::Columns { rows, .. } => rows,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.row_ids().is_empty()
    }

    pub fn contains(&self, row_id: &D::RowId) -> bool {
        self.row_ids().contains(row_id)
    }

    pub fn is_cell_selected(&self, row_id: &D::RowId, col_ix: usize) -> bool {
        match self {
            TableSelection::Rows(rows) => rows.contains(row_id),
            TableSelection::Columns { rows, column_ix } => {
                rows.contains(row_id) && *column_ix == col_ix
            }
        }
    }

    pub fn last(&self) -> Option<&D::RowId> {
        self.row_ids().last()
    }

    pub fn retain(&mut self, f: impl FnMut(&D::RowId) -> bool) {
        match self {
            TableSelection::Rows(rows) => {
                rows.retain(f);
            }
            TableSelection::Columns { rows, .. } => {
                rows.retain(f);
            }
        }
    }

    pub fn push_row(&mut self, row_id: D::RowId) {
        match self {
            TableSelection::Rows(rows) => rows.push(row_id),
            TableSelection::Columns { rows, .. } => rows.push(row_id),
        }
    }

    pub fn remove_row(&mut self, row_id: &D::RowId) {
        let Some(index) = self.row_ids().iter().position(|id| id == row_id) else {
            return;
        };

        match self {
            TableSelection::Rows(rows) => {
                rows.remove(index);
            }
            TableSelection::Columns { rows, .. } => {
                rows.remove(index);
            }
        }
    }

    pub fn toggle_row(&mut self, row_id: D::RowId) {
        if self.contains(&row_id) {
            self.remove_row(&row_id);
        } else {
            self.push_row(row_id);
        }
    }

    pub fn set_selected_rows(&mut self, rows: impl IntoIterator<Item = D::RowId>) {
        match self {
            TableSelection::Rows(current_rows)
            | TableSelection::Columns {
                rows: current_rows, ..
            } => {
                *current_rows = rows.into_iter().collect();
            }
        }
    }

    pub fn selected_column_ix(&self) -> Option<usize> {
        match self {
            Self::Columns { column_ix, .. } => Some(*column_ix),
            Self::Rows(_) => None,
        }
    }

    pub fn set_selected_column_ix(&mut self, col_ix: usize) {
        match self {
            Self::Columns { column_ix, .. } => *column_ix = col_ix,
            Self::Rows(rows) => {
                *self = Self::Columns {
                    column_ix: col_ix,
                    rows: rows.clone(),
                }
            }
        }
    }

    pub fn with_selected_column_ix(self, col_ix: usize) -> Self {
        match self {
            Self::Columns { rows, .. } => Self::Columns {
                column_ix: col_ix,
                rows,
            },
            Self::Rows(rows) => Self::Columns {
                column_ix: col_ix,
                rows,
            },
        }
    }

    pub fn clear(&mut self) {
        *self = Self::empty();
    }
}

impl<D, I> From<I> for TableSelection<D>
where
    D: TableDelegate,
    I: IntoIterator<Item = D::RowId>,
{
    fn from(row_ids: I) -> Self {
        Self::Rows(row_ids.into_iter().collect())
    }
}
