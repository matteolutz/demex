use crate::{
    Action, ExecutorPoolError, FixtureSelectionWithGroup, FixtureSelectorError, Object,
    ObjectError, ObjectRange, PresetPoolError,
    fixture::{FixtureError, Patch},
    gdtf::Attribute,
    input::{
        control::{DemexInputDeviceControlAssignment, DemexInputDeviceControlUnassignment},
        error::DemexInputDeviceError,
    },
    timing::error::TimingHandlerError,
};

#[derive(Debug)]
pub enum ActionRunError {
    FixtureError(FixtureError),
    PresetPoolError(PresetPoolError),
    ExecutorPoolError(ExecutorPoolError),
    TimingHandlerError(TimingHandlerError),
    InputDeviceError(DemexInputDeviceError),
    FixtureSelectorError(FixtureSelectorError),
    ExecutorIsRunning(u32),
    SequenceDeleteDependencies(u32),
    UnimplementedAction(Action),

    ActionNotImplementedForObject(String, Object),
    ActionNotImplementedForObjectRange(String, ObjectRange),

    NoFixtureSelected,

    ObjectError(ObjectError),

    Todo(String),
}

impl std::fmt::Display for ActionRunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ActionRunError::FixtureError(e) => write!(f, "Fixture error: {}", e),
            ActionRunError::PresetPoolError(e) => write!(f, "Preset handler error: {}", e),
            ActionRunError::ExecutorPoolError(e) => {
                write!(f, "Updatable handler error: {}", e)
            }
            ActionRunError::TimingHandlerError(e) => write!(f, "Timing handler error: {}", e),
            ActionRunError::InputDeviceError(e) => write!(f, "Input device error: {}", e),
            ActionRunError::FixtureSelectorError(e) => write!(f, "Fixture selector error: {}", e),
            ActionRunError::UnimplementedAction(action) => {
                write!(f, "Unimplemented action: {:?}", action)
            }
            ActionRunError::ExecutorIsRunning(executor_id) => {
                write!(
                    f,
                    "Executor with id {} is running. Please stop it before trying to modify it",
                    executor_id
                )
            }
            ActionRunError::SequenceDeleteDependencies(seq_id) => {
                write!(
                    f,
                    "Sequence with id {} can't be deleted, because there are other objects (executors, faders) referencing it. Delete these first",
                    seq_id
                )
            }
            ActionRunError::ActionNotImplementedForObject(action, object) => {
                write!(
                    f,
                    "Action {:?} is not implemented for object {:?}",
                    action, object
                )
            }
            ActionRunError::ActionNotImplementedForObjectRange(action, object_range) => {
                write!(
                    f,
                    "Action {:?} is not implemented for object range {:?}",
                    action, object_range
                )
            }
            ActionRunError::NoFixtureSelected => {
                write!(f, "No fixture selected")
            }
            ActionRunError::ObjectError(e) => write!(f, "Object error: {}", e),
            ActionRunError::Todo(s) => write!(f, "To do: {}", s),
        }
    }
}

impl std::error::Error for ActionRunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }
}

#[derive(Debug, Clone, Default)]
pub enum ActionRunResult {
    #[default]
    Default,

    Info(String),
    Warn(String),

    UpdateFixtureSelection(Option<FixtureSelectionWithGroup>),
    UpdateHighlight(Option<FixtureSelectionWithGroup>),
    UpdatePatch(Patch),

    Assign(DemexInputDeviceControlAssignment),
    AssignMultiple(Vec<DemexInputDeviceControlAssignment>),
    Unassign(DemexInputDeviceControlUnassignment),

    GroupFixturesChanges(u32),
    GroupAdded(u32),
    GroupsRemoved(Vec<u32>),

    VisibleEncoderAttributesChanged(Vec<Attribute>),

    Lock,

    Save,
}

impl ActionRunResult {
    pub fn new() -> Self {
        Self::Default
    }
}
