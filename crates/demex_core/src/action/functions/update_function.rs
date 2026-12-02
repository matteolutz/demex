use serde::{Deserialize, Serialize};

use crate::{
    ActionRunArgs, ActionRunError, ActionRunResult, UpdateMode,
    gdtf::AttributeSelector,
    preset::FixturePresetId,
    selection::FixtureSelector,
    sequence::cue::CueIdx,
    syntax::{ParseError, Token},
};

use super::FunctionDelegate;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePresetArgs {
    pub id: FixturePresetId,
    pub keyframe_idx: Option<u32>,
    pub fixture_selector: FixtureSelector,
    pub update_mode: UpdateMode,
}

impl FunctionDelegate for UpdatePresetArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let fixture_selection = self
            .fixture_selector
            .get_selection(args.preset_pool, args.fixture_selector_context)
            .map_err(ActionRunError::FixtureSelectorError)?;

        let preset_id = args
            .preset_pool
            .get_preset(self.id)
            .map_err(ActionRunError::PresetPoolError)?
            .id();

        let values = args.pipeline.tagged_programmer_discrete_values(
            fixture_selection,
            preset_id.feature_group,
            args.patch,
            args.preset_pool,
            args.timing_handler,
        );

        let num_updated = args
            .preset_pool
            .update_preset(
                self.id,
                self.keyframe_idx.map(|idx| idx as usize),
                values,
                args.patch,
                self.update_mode,
            )
            .map_err(ActionRunError::PresetPoolError)?;

        if num_updated == 0 {
            Ok(ActionRunResult::Warn(
                "No fixtures we're affected. If you're trying override existing preset data, try running with the \"override\" flag.".to_owned(),
            ))
        } else {
            Ok(ActionRunResult::new())
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePresetGlobalArgs {
    pub id: FixturePresetId,
}

impl FunctionDelegate for UpdatePresetGlobalArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        args.preset_pool
            .make_preset_global(args.ctx, self.id)
            .map_err(ActionRunError::PresetPoolError)?;
        Ok(ActionRunResult::new())
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
pub enum UpdateSequenceCueArgsId {
    SequenceId(u32),
    ExecutorId(u32),
}

impl TryFrom<(Token, u32)> for UpdateSequenceCueArgsId {
    type Error = ParseError;

    fn try_from((token, id): (Token, u32)) -> Result<Self, Self::Error> {
        match token {
            Token::KeywordSequence => Ok(UpdateSequenceCueArgsId::SequenceId(id)),
            Token::KeywordExecutor => Ok(UpdateSequenceCueArgsId::ExecutorId(id)),
            _ => Err(ParseError::UnexpectedArgs(
                "Expected 'sequence', 'executor'".to_owned(),
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSequenceCueArgs {
    pub id: UpdateSequenceCueArgsId,
    pub cue_idx: CueIdx,
    pub fixture_selector: FixtureSelector,
    pub attribute_selector: AttributeSelector,
    pub update_mode: UpdateMode,
}

impl FunctionDelegate for UpdateSequenceCueArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let sequence_id = match self.id {
            UpdateSequenceCueArgsId::SequenceId(id) => id,
            UpdateSequenceCueArgsId::ExecutorId(id) => args
                .executor_pool
                .executor(id)
                .map(|executor| executor.runtime().sequence_id())
                .map_err(ActionRunError::ExecutorPoolError)?,
        };

        let selection = self
            .fixture_selector
            .get_selection(args.preset_pool, args.fixture_selector_context)
            .map_err(ActionRunError::FixtureSelectorError)?;

        let values = args
            .pipeline
            .tagged_programmer_values(selection.clone(), self.attribute_selector.clone());

        let num_updated = args
            .preset_pool
            .update_sequence_cue(
                sequence_id,
                self.cue_idx,
                self.update_mode,
                values,
                &selection,
            )
            .map_err(ActionRunError::PresetPoolError)?;

        if num_updated == 0 {
            Ok(ActionRunResult::Warn(
                "No fixtures we're affected. If you're trying override existing preset data, try running with the \"override\" flag.".to_owned(),
            ))
        } else {
            Ok(ActionRunResult::new())
        }
    }
}
