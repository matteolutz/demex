use itertools::Itertools;
use serde::{Deserialize, Serialize};

use crate::{
    PresetPool, PresetPoolError,
    fixture::{FixtureId, FixturePath},
    fpath,
    selection::FixtureSelection,
};

#[derive(Debug, Copy, Clone)]
pub struct FixtureSelectorContext<'a> {
    current_fixture_selection: &'a Option<FixtureSelection>,
}

impl<'a> FixtureSelectorContext<'a> {
    pub fn new(current_fixture_selection: &'a Option<FixtureSelection>) -> Self {
        Self {
            current_fixture_selection,
        }
    }

    pub fn current_fixture(&self) -> Option<&FixtureSelection> {
        self.current_fixture_selection.as_ref()
    }
}

#[derive(Debug)]
pub enum FixtureSelectorError {
    PresetPoolError(PresetPoolError),
    FailedToFlatten(Box<FixtureSelectorError>),
    NoFixturesMatched,
    SomeFixturesFailedToMatch(usize),
    NoOffsetForFixture(FixturePath),
}

impl std::fmt::Display for FixtureSelectorError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::PresetPoolError(e) => write!(f, "PresetHandlerError: {}", e),
            Self::FailedToFlatten(e) => write!(f, "Failed to flatten fixture selector: {}", e),
            Self::NoFixturesMatched => write!(f, "No fixtures matched the given selector"),
            Self::SomeFixturesFailedToMatch(num_fixtures) => {
                write!(f, "{} fixtures failed to match", num_fixtures)
            }
            Self::NoOffsetForFixture(fixture_path) => {
                write!(f, "No offset found for fixture {}", fixture_path)
            }
        }
    }
}

impl std::error::Error for FixtureSelectorError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AtomicFixtureSelector {
    SingleFixture(FixtureId),
    SingleFixturePath(FixturePath),

    FixtureRange(FixtureId, FixtureId),
    FixturePathRange(FixturePath, FixtureId),

    FixtureGroup(u32),

    SelectorGroup(Box<FixtureSelector>),
    FixtureIdList(Vec<FixtureId>),

    CurrentFixturesSelected,

    None,
}

impl AtomicFixtureSelector {
    pub fn get_selection(
        &self,
        preset_pool: &PresetPool,
        context: FixtureSelectorContext,
    ) -> Result<FixtureSelection, FixtureSelectorError> {
        match self {
            &Self::SingleFixture(f) => Ok(vec![fpath!(f)].into()),
            &Self::SingleFixturePath(path) => Ok(vec![path].into()),
            // TODO: also allow for reversed ranges (e.g. 10 thru 1)
            &Self::FixtureRange(begin, end) => Ok((begin.as_u32()..end.as_u32() + 1)
                .map(|id| fpath!(FixtureId::new(id).unwrap()))
                .collect::<Vec<_>>()
                .into()),
            &Self::FixturePathRange(begin, end) => {
                let mut paths = vec![begin];

                for i in (begin.last().as_u32() + 1)..=end.as_u32() {
                    let mut path = begin.clone();
                    path.replace_last(FixtureId::new(i).unwrap());
                    paths.push(path);
                }

                Ok(paths.into())
            }
            Self::SelectorGroup(s) => s.get_selection(preset_pool, context),
            Self::FixtureGroup(id) => {
                let group = preset_pool
                    .get_group(*id)
                    .map_err(FixtureSelectorError::PresetPoolError)?;
                Ok(group.fixture_selection().clone())
            }
            Self::FixtureIdList(ids) => Ok(ids
                .clone()
                .into_iter()
                .map_into()
                .collect::<Vec<_>>()
                .into()),
            Self::CurrentFixturesSelected => {
                if let Some(selection) = context.current_fixture_selection {
                    Ok(selection.clone())
                } else {
                    Ok(vec![].into())
                }
            }
            Self::None => Ok(vec![].into()),
        }
    }

    pub fn is_flat(&self) -> bool {
        !matches!(self, Self::CurrentFixturesSelected)
    }

    pub fn try_as_group_id(&self) -> Option<u32> {
        match self {
            Self::FixtureGroup(id) => Some(*id),
            _ => None,
        }
    }
}

impl std::fmt::Display for AtomicFixtureSelector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CurrentFixturesSelected => write!(f, "~"),
            Self::FixtureGroup(group_id) => write!(f, "Group {}", group_id),
            Self::FixtureIdList(id_list) => write!(f, "{:?}", id_list),
            Self::FixtureRange(from, to) => write!(f, "{} thru {}", from, to),
            Self::FixturePathRange(begin, end) => {
                write!(f, "{} thru {}", begin, end)
            }
            Self::SelectorGroup(selector) => write!(f, "({})", selector),
            Self::SingleFixture(id) => write!(f, "{}", id),
            Self::SingleFixturePath(path) => write!(f, "{}", path),
            Self::None => write!(f, "None"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum FixtureSelector {
    Atomic(AtomicFixtureSelector),
    Additive(AtomicFixtureSelector, Box<FixtureSelector>),
    Subtractive(AtomicFixtureSelector, Box<FixtureSelector>),
    Modulus(AtomicFixtureSelector, u32, bool),
}

impl Default for FixtureSelector {
    fn default() -> Self {
        Self::Atomic(AtomicFixtureSelector::None)
    }
}

impl FixtureSelector {
    pub fn current_fixtures_selected() -> Self {
        Self::Atomic(AtomicFixtureSelector::CurrentFixturesSelected)
    }

    pub fn group(id: u32) -> Self {
        Self::Atomic(AtomicFixtureSelector::FixtureGroup(id))
    }
}

impl FixtureSelector {
    pub fn get_selection(
        &self,
        preset_pool: &PresetPool,
        context: FixtureSelectorContext,
    ) -> Result<FixtureSelection, FixtureSelectorError> {
        match self {
            Self::Atomic(f) => f.get_selection(preset_pool, context),
            Self::Additive(a, b) => {
                let mut fixtures = a.get_selection(preset_pool, context.clone())?;
                fixtures.extend_from(&b.get_selection(preset_pool, context)?);
                Ok(fixtures)
            }
            Self::Subtractive(a, b) => {
                let mut fixtures = a.get_selection(preset_pool, context.clone())?;
                let fixtures_b = b.get_selection(preset_pool, context)?;
                fixtures.subtract(&fixtures_b);
                Ok(fixtures)
            }
            Self::Modulus(fixture_selector, d, invert) => {
                let selection = fixture_selector.get_selection(preset_pool, context)?;

                let mut new_selection = vec![];
                for fixture_path in selection.fixtures() {
                    let fixture_idx = selection
                        .offset_idx(fixture_path)
                        .ok_or_else(|| FixtureSelectorError::NoOffsetForFixture(*fixture_path))?;

                    if (fixture_idx as u32 % d == 0) == *invert {
                        continue;
                    }

                    new_selection.push(fixture_path);
                }

                Ok(new_selection
                    .into_iter()
                    .copied()
                    .collect::<Vec<_>>()
                    .into())
            }
        }
    }

    pub fn is_flat(&self) -> bool {
        match self {
            Self::Atomic(f) => f.is_flat(),
            Self::Additive(a, b) => a.is_flat() && b.is_flat(),
            Self::Subtractive(a, b) => a.is_flat() && b.is_flat(),
            Self::Modulus(fixture_selector, _, _) => fixture_selector.is_flat(),
        }
    }

    pub fn try_as_group_id(&self) -> Option<u32> {
        match self {
            Self::Atomic(a) => a.try_as_group_id(),
            _ => None,
        }
    }
}

impl std::fmt::Display for FixtureSelector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Additive(a, b) => write!(f, "{} + {}", a, b),
            Self::Atomic(a) => write!(f, "{}", a),
            Self::Subtractive(a, b) => write!(f, "{} - {}", a, b),
            Self::Modulus(a, d, invert) => {
                write!(f, "{} %{} {}", a, if *invert { "!" } else { "" }, d)
            }
        }
    }
}
