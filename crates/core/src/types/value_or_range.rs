use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ValueOrRange<T> {
    Single(T),
    Thru(T, T),
}

impl<T> ValueOrRange<T> {
    pub fn first(&self) -> &T {
        match self {
            Self::Single(first) | Self::Thru(first, _) => first,
        }
    }
}

impl<T> From<T> for ValueOrRange<T> {
    fn from(value: T) -> Self {
        ValueOrRange::Single(value)
    }
}

impl<T> From<(T, T)> for ValueOrRange<T> {
    fn from((from, to): (T, T)) -> Self {
        ValueOrRange::Thru(from, to)
    }
}

impl<T: Copy> From<ValueOrRange<T>> for (T, T) {
    fn from(value: ValueOrRange<T>) -> Self {
        match value {
            ValueOrRange::Single(single) => (single, single),
            ValueOrRange::Thru(from, to) => (from, to),
        }
    }
}

impl<T: Copy> From<ValueOrRange<T>> for RangeInclusive<T> {
    fn from(value: ValueOrRange<T>) -> Self {
        match value {
            ValueOrRange::Single(single) => single..=single,
            ValueOrRange::Thru(from, to) => from..=to,
        }
    }
}
