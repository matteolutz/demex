mod event;
use std::collections::HashMap;

pub use event::*;

mod query;
pub use query::*;

mod handle;
pub use handle::*;

use crate::{
    FixtureSelection,
    fixture::{FixturePath, Patch},
    pipeline::FixtureState,
    pool::{PoolItem, PoolType},
    timing::speed_master::SpeedMasterValue,
};

#[derive(Debug)]
pub struct FrontendState {
    pub fixture_selection: Option<FixtureSelection>,
    pub fixture_states: HashMap<FixturePath, FixtureState>,
    pub pools: HashMap<PoolType, Vec<PoolItem>>,
    pub speedmasters: HashMap<u32, SpeedMasterValue>,
    pub patch: Patch,
}
