use crate::{FixtureSelectorError, PresetPoolError};

#[derive(Debug)]
pub enum ExecutorPoolError {
    UpdatableAlreadyExists(u32),
    UpdatableNotFound(u32),
    PresetPoolError(PresetPoolError),
    FixtureSelectorError(FixtureSelectorError),
    ExecutorIsNotASequence(u32),
}

impl std::fmt::Display for ExecutorPoolError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ExecutorPoolError::UpdatableAlreadyExists(id) => {
                write!(f, "Updatable with id {} already exists", id)
            }
            ExecutorPoolError::UpdatableNotFound(id) => {
                write!(f, "Updatable id {} not found", id)
            }
            ExecutorPoolError::FixtureSelectorError(err) => {
                write!(f, "Fixture selector error: {}", err)
            }
            ExecutorPoolError::PresetPoolError(err) => {
                write!(f, "Preset handler error: {}", err)
            }
            ExecutorPoolError::ExecutorIsNotASequence(id) => {
                write!(f, "Executor with id {} is not a sequence", id)
            }
        }
    }
}

impl std::error::Error for ExecutorPoolError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }
}
