use serde::{Deserialize, Serialize};

use crate::{Action, implement_set_property, pool::PoolItem};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Macro {
    id: u32,

    name: String,

    action: Box<Action>,
}

impl Macro {
    pub fn new(id: u32, name: Option<String>, action: Box<Action>) -> Self {
        Macro {
            id,
            name: name.unwrap_or(format!("Macro {}", id)),
            action,
        }
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn name_mut(&mut self) -> &mut String {
        &mut self.name
    }

    pub fn action(&self) -> &Action {
        &self.action
    }
}

#[derive(strum_macros::EnumString, strum_macros::Display)]
pub enum MMacroProperty {
    Name,
}

implement_set_property! {
    for Macro with MMacroProperty,

    Name => name as String
}

impl From<&Macro> for PoolItem {
    fn from(value: &Macro) -> Self {
        PoolItem {
            id: value.id,
            name: value.name.clone().into(),
            colors: None,
            flags: 0,
        }
    }
}
