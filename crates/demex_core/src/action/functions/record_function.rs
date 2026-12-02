use serde::{Deserialize, Serialize};

use crate::{
    ActionRunArgs, ActionRunError, ActionRunResult, ExecutorPoolError, PresetPool, UpdateCtx,
    gdtf::AttributeSelector,
    pipeline::Pipeline,
    preset::FixturePresetId,
    selection::{FixtureSelector, FixtureSelectorContext},
    sequence::cue::CueIdx,
    syntax::{ParseError, Token},
};

use super::FunctionDelegate;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordPresetArgs {
    pub id: FixturePresetId,
    pub fixture_selector: FixtureSelector,
    pub name: Option<String>,

    /// If true, and the preset already exists and is "Default" or "KeyframeEffect", it will record the next keyframe
    pub should_next: bool,
}

impl FunctionDelegate for RecordPresetArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let fixture_selection = self
            .fixture_selector
            .get_selection(args.preset_pool, args.fixture_selector_context)
            .map_err(ActionRunError::FixtureSelectorError)?;

        let values = args.pipeline.tagged_programmer_discrete_values(
            fixture_selection,
            self.id.feature_group,
            args.patch,
            args.preset_pool,
            args.timing_handler,
        );

        args.preset_pool
            .record_preset(
                args.ctx,
                self.id,
                self.name.clone(),
                self.should_next,
                values,
                args.patch,
            )
            .map_err(ActionRunError::PresetPoolError)?;

        Ok(ActionRunResult::Default)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordGroupArgs {
    pub id: Option<u32>,
    pub fixture_selector: FixtureSelector,
    pub name: Option<String>,
}

impl FunctionDelegate for RecordGroupArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let selection = self
            .fixture_selector
            .get_selection(args.preset_pool, args.fixture_selector_context)
            .map_err(ActionRunError::FixtureSelectorError)?;

        let id = self.id.unwrap_or_else(|| args.preset_pool.next_group_id());

        args.preset_pool
            .record_group(args.ctx, selection, id, self.name.clone())
            .map_err(ActionRunError::PresetPoolError)?;

        Ok(ActionRunResult::GroupAdded(id))
    }
}

fn record_sequence_cue(
    ctx: &mut UpdateCtx,
    preset_pool: &mut PresetPool,
    pipeline: &mut Pipeline,
    fixture_selector_context: FixtureSelectorContext,
    seq_id: u32,
    cue_idx: Option<CueIdx>,
    attribute_selector: AttributeSelector,
    fixture_selector: &FixtureSelector,
) -> Result<(), ActionRunError> {
    let selection = fixture_selector
        .get_selection(preset_pool, fixture_selector_context)
        .map_err(ActionRunError::FixtureSelectorError)?;

    let values = pipeline.tagged_programmer_values(selection.clone(), attribute_selector);

    preset_pool
        .record_sequence_cue(ctx, seq_id, cue_idx, values, selection)
        .map_err(ActionRunError::PresetPoolError)?;

    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordSequenceCueArgs {
    pub sequence_id: u32,
    pub cue_idx: Option<CueIdx>,
    pub fixture_selector: FixtureSelector,
    pub attribute_selector: AttributeSelector,
}

impl FunctionDelegate for RecordSequenceCueArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        record_sequence_cue(
            args.ctx,
            args.preset_pool,
            args.pipeline,
            args.fixture_selector_context,
            self.sequence_id,
            self.cue_idx,
            self.attribute_selector.clone(),
            &self.fixture_selector,
        )?;

        Ok(ActionRunResult::new())
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
pub enum RecordSequenceCueShorthandArgsId {
    ExecutorId(u32),
}

impl TryFrom<(Token, u32)> for RecordSequenceCueShorthandArgsId {
    type Error = ParseError;

    fn try_from((token, id): (Token, u32)) -> Result<Self, Self::Error> {
        match token {
            Token::KeywordExecutor => Ok(Self::ExecutorId(id)),
            _ => Err(ParseError::UnexpectedArgs("Expected 'executor'".to_owned())),
        }
    }
}

impl std::fmt::Display for RecordSequenceCueShorthandArgsId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ExecutorId(id) => write!(f, "Executor {}", id),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordSequenceCueShorthandArgs {
    pub id: RecordSequenceCueShorthandArgsId,
    pub cue_idx: Option<CueIdx>,
    pub fixture_selector: FixtureSelector,
    pub attribute_selector: AttributeSelector,
    pub sequence_name: Option<String>,
}

impl FunctionDelegate for RecordSequenceCueShorthandArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        match self.id {
            RecordSequenceCueShorthandArgsId::ExecutorId(executor_id) => {
                if let Ok(executor) = args.executor_pool.executor_mut(executor_id) {
                    // if the executor is already present, but a sequence name is provided, we want to error
                    if self.sequence_name.is_some() {
                        return Err(ActionRunError::ExecutorPoolError(
                            ExecutorPoolError::UpdatableAlreadyExists(executor.id()),
                        ));
                    }

                    record_sequence_cue(
                        args.ctx,
                        args.preset_pool,
                        args.pipeline,
                        args.fixture_selector_context,
                        executor.runtime().sequence_id(),
                        self.cue_idx,
                        self.attribute_selector.clone(),
                        &self.fixture_selector,
                    )?;

                    Ok(ActionRunResult::new())
                } else {
                    let sequence_id = args.preset_pool.next_sequence_id();

                    args.preset_pool
                        .create_sequence(args.ctx, sequence_id, self.sequence_name.clone())
                        .map_err(ActionRunError::PresetPoolError)?;

                    record_sequence_cue(
                        args.ctx,
                        args.preset_pool,
                        args.pipeline,
                        args.fixture_selector_context,
                        sequence_id,
                        self.cue_idx,
                        self.attribute_selector.clone(),
                        &self.fixture_selector,
                    )?;

                    args.executor_pool
                        .create_executor(args.ctx, executor_id, sequence_id)
                        .map_err(ActionRunError::ExecutorPoolError)?;

                    Ok(ActionRunResult::Default)
                }
            }
        }
    }
}
