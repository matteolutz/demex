use serde::{Deserialize, Serialize};

use crate::{ActionRunArgs, ActionRunError, ActionRunResult, HomeableObject, Object, ObjectRange};

use super::FunctionDelegate;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteArgs {
    pub object_range: ObjectRange,
}

impl FunctionDelegate for DeleteArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        match &self.object_range.as_tuple() {
            (Object::Preset(preset_id_from), Object::Preset(preset_id_to)) => {
                // TODO: what happens with data referring to this preset?

                let count = args
                    .preset_pool
                    .delete_preset_range(args.ctx, *preset_id_from, *preset_id_to)
                    .map_err(ActionRunError::PresetPoolError)?;

                let result = if self.object_range.is_single() {
                    ActionRunResult::new()
                } else {
                    ActionRunResult::Info(format!("Deleted {} presets", count))
                };

                Ok(result)
            }
            (Object::Sequence(id_from), Object::Sequence(id_to)) => {
                for id in *id_from..=*id_to {
                    if !args.executor_pool.sequence_deleteable(id) {
                        return Err(ActionRunError::SequenceDeleteDependencies(id));
                    }
                }

                for id in *id_from..=*id_to {
                    args.preset_pool
                        .delete_sequence(args.ctx, id)
                        .map_err(ActionRunError::PresetPoolError)?;
                }

                let result = if id_from == id_to {
                    ActionRunResult::new()
                } else {
                    ActionRunResult::Info(format!("Deleted {} sequences", id_to - id_from + 1))
                };

                Ok(result)
            }
            (
                Object::SequenceCue(sequence_id_from, cue_idx_from),
                Object::SequenceCue(sequence_id_to, cue_idx_to),
            ) => {
                if sequence_id_from != sequence_id_to {
                    return Err(ActionRunError::ActionNotImplementedForObjectRange(
                        "Delete".to_owned(),
                        self.object_range.clone(),
                    ));
                }

                args.preset_pool
                    .delete_sequence_cues(args.ctx, *sequence_id_from, *cue_idx_from, *cue_idx_to)
                    .map_err(ActionRunError::PresetPoolError)?;

                if cue_idx_from == cue_idx_to {
                    Ok(ActionRunResult::new())
                } else {
                    Ok(ActionRunResult::Info(format!(
                        "Deleted cue {} to {} in sequence {}",
                        cue_idx_from, cue_idx_to, sequence_id_from
                    )))
                }
            }
            (
                Object::ExecutorCue(executor_id_from, cue_idx_from),
                Object::ExecutorCue(executor_id_to, cue_idx_to),
            ) => {
                if executor_id_from != executor_id_to {
                    return Err(ActionRunError::ActionNotImplementedForObjectRange(
                        "Delete".to_owned(),
                        self.object_range.clone(),
                    ));
                }

                let sequence_id = args
                    .executor_pool
                    .executor(*executor_id_from)
                    .map(|executor| executor.runtime().sequence_id())
                    .map_err(ActionRunError::ExecutorPoolError)?;

                args.preset_pool
                    .delete_sequence_cues(args.ctx, sequence_id, *cue_idx_from, *cue_idx_to)
                    .map_err(ActionRunError::PresetPoolError)?;

                if cue_idx_from == cue_idx_to {
                    Ok(ActionRunResult::new())
                } else {
                    Ok(ActionRunResult::Info(format!(
                        "Deleted cue {} to {} in sequence {}",
                        cue_idx_from, cue_idx_to, sequence_id
                    )))
                }
            }
            (Object::Macro(macro_from), Object::Macro(macro_to)) => {
                for id in *macro_from..=*macro_to {
                    args.preset_pool
                        .delete_macro(args.ctx, id)
                        .map_err(ActionRunError::PresetPoolError)?;
                }

                let result = if macro_from == macro_to {
                    ActionRunResult::new()
                } else {
                    ActionRunResult::Info(format!("Deleted {} macros", macro_to - macro_from + 1))
                };

                Ok(result)
            }
            (
                Object::HomeableObject(homeable_object_from),
                Object::HomeableObject(homeable_object_to),
            ) => match (homeable_object_from, homeable_object_to) {
                (
                    HomeableObject::FixtureSelector(fixture_selector_from),
                    HomeableObject::FixtureSelector(fixture_selector_to),
                ) => {
                    let group_id_from = fixture_selector_from.try_as_group_id().ok_or(
                        ActionRunError::ActionNotImplementedForObject(
                            "Delete".to_owned(),
                            self.object_range.from().clone(),
                        ),
                    )?;

                    let group_id_to = fixture_selector_to.try_as_group_id().ok_or(
                        ActionRunError::ActionNotImplementedForObject(
                            "Delete".to_owned(),
                            self.object_range.to().clone(),
                        ),
                    )?;

                    for id in group_id_from..=group_id_to {
                        args.preset_pool
                            .delete_group(args.ctx, id)
                            .map_err(ActionRunError::PresetPoolError)?;
                    }

                    /*
                    let result = if group_id_from == group_id_to {
                        ActionRunResult::new()
                    } else {
                        ActionRunResult::Info(format!(
                            "Deleted {} groups",
                            group_id_from - group_id_to + 1
                        ))
                    };
                    */

                    Ok(ActionRunResult::GroupsRemoved(
                        (group_id_from..=group_id_to).collect(),
                    ))
                }
                (HomeableObject::Executor(id_from), HomeableObject::Executor(id_to)) => {
                    for id in *id_from..=*id_to {
                        if args
                            .executor_pool
                            .executor(id)
                            .is_ok_and(|exec| exec.is_active())
                        {
                            return Err(ActionRunError::ExecutorIsRunning(id));
                        }
                    }

                    for id in *id_from..=*id_to {
                        args.executor_pool
                            .delete_executor(args.ctx, id, args.preset_pool)
                            .map_err(ActionRunError::ExecutorPoolError)?;
                    }

                    let result = if id_from == id_to {
                        ActionRunResult::new()
                    } else {
                        ActionRunResult::Info(format!("Deleted {} executors", id_to - id_from + 1))
                    };

                    Ok(result)
                }
                _ => Err(ActionRunError::ActionNotImplementedForObjectRange(
                    "Delete".to_owned(),
                    self.object_range.clone(),
                )),
            },
            _ => Err(ActionRunError::ActionNotImplementedForObjectRange(
                "Delete".to_owned(),
                self.object_range.clone(),
            )),
        }
    }
}
