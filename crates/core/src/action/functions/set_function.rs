use serde::{Deserialize, Serialize};

use crate::{
    ActionRunArgs, ActionRunError, ActionRunResult, AttributeValue, AttributeValuePresetState,
    Object, ObjectDelegate, ObjectRange, PresetPool, ValueOrRange,
    color::color_space::RgbValue,
    gdtf::Attribute,
    preset::FixturePresetId,
    selection::{FixtureSelection, FixtureSelector, FixtureSelectorContext},
    sequence::cue::{CueIdx, CueProperty, CueTrigger},
};

use super::FunctionDelegate;

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
pub enum SetAttributeValue {
    Absolute(ValueOrRange<f32>),
    RelativChange(ValueOrRange<f32>),
}

impl SetAttributeValue {
    pub fn value_and_relative(self) -> (ValueOrRange<f32>, bool) {
        match self {
            SetAttributeValue::Absolute(value) => (value, false),
            SetAttributeValue::RelativChange(value) => (value, true),
        }
    }
}

impl<T> From<T> for SetAttributeValue
where
    T: Into<ValueOrRange<f32>>,
{
    fn from(value: T) -> Self {
        SetAttributeValue::Absolute(value.into())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetAttributeValueArgs {
    pub fixture_selector: FixtureSelector,
    pub attribute: Attribute,
    pub attribute_value: Option<SetAttributeValue>,
}

impl FunctionDelegate for SetAttributeValueArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let selection = self
            .fixture_selector
            .get_selection(args.preset_pool, args.fixture_selector_context)
            .map_err(ActionRunError::FixtureSelectorError)?;

        for (fixture_path, fixture_idx) in selection.fixtures_with_offset_idx() {
            let value = match self.attribute_value {
                Some(value) => {
                    let (value, is_relative) = value.value_and_relative();

                    let mut f_value = match value {
                        ValueOrRange::Single(value) => value,
                        ValueOrRange::Thru(start, end) => {
                            let range = end - start;
                            let step = range / (selection.num_offsets() - 1) as f32;
                            start + step * fixture_idx as f32
                        }
                    };

                    // if the set mode is relative we want to..
                    if is_relative {
                        // ...find the fixture...
                        let fixture = args.patch.fixture(fixture_path).unwrap();

                        // ...get its current value and the channel function
                        // for the attribute we want to set...
                        if let Some((current_value, cf)) = args
                            .pipeline
                            .fixture(fixture_path)
                            .and_then(|state| state.get_programmer_value(&self.attribute))
                            .cloned()
                            .ok()
                            .zip(fixture.channel_function(&self.attribute))
                        {
                            // ...discretize the current value (for presets this means
                            // getting the current value form the preset)...
                            let discrete_value = current_value.to_discrete(
                                fixture,
                                &self.attribute,
                                args.preset_pool,
                                args.timing_handler,
                            );

                            // ...convert it to a clamped value using the channel function...
                            let clamped_value = discrete_value.to_clamped(cf);

                            // ...and add it to the value we want to set
                            f_value += clamped_value.as_f32();
                        }
                    }

                    AttributeValue::discrete(f_value)
                }
                None => AttributeValue::home(),
            };

            if let (Ok(fixture_state), Ok(fixture)) = (
                args.pipeline.fixture_mut(fixture_path),
                args.patch.fixture(fixture_path),
            ) {
                fixture_state
                    .set_programmer_value(fixture, &self.attribute, value.clone(), args.issued_at)
                    .map_err(ActionRunError::FixtureError)?;
                args.ctx
                    .insert_changed_programmer_value(fixture.path(), self.attribute, value);
            }
        }

        Ok(ActionRunResult::Default)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetAttributeChannelSetArgs {
    pub fixture_selector: FixtureSelector,
    pub attribute: Attribute,
    pub channel_set: String,
}

impl FunctionDelegate for SetAttributeChannelSetArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let selection = self
            .fixture_selector
            .get_selection(args.preset_pool, args.fixture_selector_context)
            .map_err(ActionRunError::FixtureSelectorError)?;

        for fixture in selection
            .fixtures()
            .iter()
            .filter_map(|f_path| args.patch.fixture(f_path).ok())
            .filter(|fixture| {
                fixture
                    .channel_function(&self.attribute)
                    .is_some_and(|cf| cf.has_channel_set(&self.channel_set))
            })
        {
            if let Ok(fixture_state) = args.pipeline.fixture_mut(&fixture.path()) {
                let value =
                    AttributeValue::discrete_set(&self.channel_set, fixture, &self.attribute);

                fixture_state
                    .set_programmer_value(fixture, &self.attribute, value.clone(), args.issued_at)
                    .map_err(ActionRunError::FixtureError)?;

                args.ctx
                    .insert_changed_programmer_value(fixture.path(), self.attribute, value);
            }
        }

        Ok(ActionRunResult::Default)
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
pub enum SetFeatureValue {
    Rgb { value: RgbValue, use_white: bool },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetFeatureValueArgs {
    pub fixture_selector: FixtureSelector,
    pub feature: SetFeatureValue,
}

impl FunctionDelegate for SetFeatureValueArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let selection = self
            .fixture_selector
            .get_selection(args.preset_pool, args.fixture_selector_context)
            .map_err(ActionRunError::FixtureSelectorError)?;

        match self.feature {
            SetFeatureValue::Rgb { value, use_white } => {
                for f_path in selection.fixtures() {
                    // copy the color for each fixture so we can modify it
                    let mut color = value;

                    let Some((fixture, fixture_state)) = args
                        .patch
                        .fixture(f_path)
                        .ok()
                        .zip(args.pipeline.fixture_mut(f_path).ok())
                    else {
                        continue;
                    };

                    // TODO: handle more color attributes

                    // if the fixture has a white channel and `use_white` is true
                    // extract a white component from the rgb values and use that
                    if use_white {
                        if fixture.has_attribute(&Attribute::ColorAddW) {
                            let white = color.extract_white();
                            let _ = fixture_state.set_programmer_value(
                                fixture,
                                &Attribute::ColorAddW,
                                AttributeValue::discrete(white),
                                args.issued_at,
                            );
                        // we are using `else if`, because we only really want to use one white channel
                        // this will be maybe replaced by a more elaborate system in the future
                        } else if fixture.has_attribute(&Attribute::ColorAddWW) {
                            let white = color.extract_warm_white();
                            let _ = fixture_state.set_programmer_value(
                                fixture,
                                &Attribute::ColorAddWW,
                                AttributeValue::discrete(white),
                                args.issued_at,
                            );
                        }
                    }

                    // secondary emitters
                    if fixture.has_attribute(&Attribute::ColorAddRY) {
                        let amber = color.extract_amber();
                        let _ = fixture_state.set_programmer_value(
                            fixture,
                            &Attribute::ColorAddRY,
                            AttributeValue::discrete(amber),
                            args.issued_at,
                        );
                    }
                    if fixture.has_attribute(&Attribute::ColorAddC) {
                        let cyan = color.extract_cyan();
                        let _ = fixture_state.set_programmer_value(
                            fixture,
                            &Attribute::ColorAddC,
                            AttributeValue::discrete(cyan),
                            args.issued_at,
                        );
                    }
                    if fixture.has_attribute(&Attribute::ColorAddM) {
                        let magenta = color.extract_magenta();
                        let _ = fixture_state.set_programmer_value(
                            fixture,
                            &Attribute::ColorAddM,
                            AttributeValue::discrete(magenta),
                            args.issued_at,
                        );
                    }
                    if fixture.has_attribute(&Attribute::ColorAddY) {
                        let yellow = color.extract_yellow();
                        let _ = fixture_state.set_programmer_value(
                            fixture,
                            &Attribute::ColorAddY,
                            AttributeValue::discrete(yellow),
                            args.issued_at,
                        );
                    }

                    // primary additive emitters
                    if fixture.has_attribute(&Attribute::ColorAddR) {
                        let _ = fixture_state.set_programmer_value(
                            fixture,
                            &Attribute::ColorAddR,
                            AttributeValue::discrete(color.r),
                            args.issued_at,
                        );
                    }
                    if fixture.has_attribute(&Attribute::ColorAddG) {
                        let _ = fixture_state.set_programmer_value(
                            fixture,
                            &Attribute::ColorAddG,
                            AttributeValue::discrete(color.g),
                            args.issued_at,
                        );
                    }
                    if fixture.has_attribute(&Attribute::ColorAddB) {
                        let _ = fixture_state.set_programmer_value(
                            fixture,
                            &Attribute::ColorAddB,
                            AttributeValue::discrete(color.b),
                            args.issued_at,
                        );
                    }

                    // subtractive emitters
                    if fixture.has_attribute(&Attribute::ColorSubC) {
                        let _ = fixture_state.set_programmer_value(
                            fixture,
                            &Attribute::ColorSubC,
                            AttributeValue::discrete(1.0 - color.r),
                            args.issued_at,
                        );
                    }
                    if fixture.has_attribute(&Attribute::ColorSubM) {
                        let _ = fixture_state.set_programmer_value(
                            fixture,
                            &Attribute::ColorSubM,
                            AttributeValue::discrete(1.0 - color.g),
                            args.issued_at,
                        );
                    }
                    if fixture.has_attribute(&Attribute::ColorSubY) {
                        let _ = fixture_state.set_programmer_value(
                            fixture,
                            &Attribute::ColorSubY,
                            AttributeValue::discrete(1.0 - color.b),
                            args.issued_at,
                        );
                    }
                }
            }
        }

        Ok(ActionRunResult::Default)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SelectionOrSelector {
    Selection(FixtureSelection),
    Selector(FixtureSelector),
    Current,
}

impl SelectionOrSelector {
    pub fn get_selection(
        &self,
        preset_pool: &PresetPool,
        fixture_selector_context: FixtureSelectorContext,
    ) -> Result<FixtureSelection, ActionRunError> {
        match self {
            Self::Selection(selection) => Ok(selection.clone()),
            Self::Selector(selector) => selector
                .get_selection(preset_pool, fixture_selector_context)
                .map_err(ActionRunError::FixtureSelectorError),
            Self::Current => fixture_selector_context
                .current_fixture()
                .ok_or(ActionRunError::NoFixtureSelected)
                .cloned(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetFixturePresetArgs {
    pub selection_or_selector: SelectionOrSelector,
    pub preset_id: ValueOrRange<FixturePresetId>,
}

impl SetFixturePresetArgs {
    pub fn current(preset_id: FixturePresetId) -> Self {
        Self {
            selection_or_selector: SelectionOrSelector::Current,
            preset_id: ValueOrRange::Single(preset_id),
        }
    }
}

impl FunctionDelegate for SetFixturePresetArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let selection = self
            .selection_or_selector
            .get_selection(args.preset_pool, args.fixture_selector_context)?;

        match self.preset_id {
            ValueOrRange::Single(preset_id) => {
                let preset = args
                    .preset_pool
                    .get_preset(preset_id)
                    .map_err(ActionRunError::PresetPoolError)?;

                for fpath in selection.fixtures() {
                    if let (Ok(state), Ok(fixture)) =
                        (args.pipeline.fixture_mut(fpath), args.patch.fixture(fpath))
                    {
                        let attributes = preset.stored_attributes(fpath);

                        for attribute in attributes {
                            state
                                .set_programmer_value(
                                    fixture,
                                    &attribute,
                                    AttributeValue::preset(
                                        preset_id,
                                        Some(AttributeValuePresetState::now(selection.clone())),
                                    ),
                                    args.issued_at,
                                )
                                .map_err(ActionRunError::FixtureError)?;
                        }
                    }
                }
            }
            ValueOrRange::Thru(preset_id_from, preset_id_to) => {
                let presets = args
                    .preset_pool
                    .get_preset_range(preset_id_from, preset_id_to)
                    .map_err(ActionRunError::PresetPoolError)?;

                for (fixture_path, fixture_offset) in selection.fixtures_with_offset() {
                    if let (Ok(state), Ok(fixture)) = (
                        args.pipeline.fixture_mut(fixture_path),
                        args.patch.fixture(fixture_path),
                    ) {
                        let attributes = presets[0].stored_attributes(fixture_path);

                        // get the two relevant indexes from the presets
                        let preset_idx_fl = fixture_offset
                            * ((presets.len() - 1) as f32 / (selection.num_offsets() - 1) as f32);

                        let preset_idx_low = preset_idx_fl.floor() as usize;
                        let preset_idx_high = preset_idx_low + 1;

                        let fade = (fixture_offset
                            * ((presets.len()) as f32 / (selection.num_offsets() - 1) as f32))
                            - preset_idx_low as f32;

                        let channel_value = AttributeValue::Mix {
                            a: Box::new(AttributeValue::Preset {
                                id: presets[preset_idx_low].id(),
                                state: Some(AttributeValuePresetState::now(selection.clone())),
                            }),
                            b: Box::new(AttributeValue::Preset {
                                id: presets[preset_idx_high].id(),
                                state: Some(AttributeValuePresetState::now(selection.clone())),
                            }),
                            mix: fade,
                        };

                        for attribute in attributes {
                            state
                                .set_programmer_value(
                                    fixture,
                                    &attribute,
                                    channel_value.clone(),
                                    args.issued_at,
                                )
                                .map_err(ActionRunError::FixtureError)?;

                            args.ctx.insert_changed_programmer_value(
                                fixture.path(),
                                attribute,
                                channel_value.clone(),
                            );
                        }
                    }
                }
            }
        }

        Ok(ActionRunResult::Default)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectListSetPropertyArgs {
    pub objects: Vec<Object>,
    pub key: String,
    pub value: String,
}

impl FunctionDelegate for ObjectListSetPropertyArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        for object in &self.objects {
            object.clone().set(
                args.ctx,
                args.preset_pool,
                args.executor_pool,
                args.fixture_selector_context,
                self.key.clone(),
                self.value.clone(),
            )?;
        }

        Ok(ActionRunResult::Default)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectSetPropertyArgs {
    pub object_range: ObjectRange,
    pub key: String,
    pub value: String,
}

impl FunctionDelegate for ObjectSetPropertyArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        let objects = self
            .object_range
            .clone()
            .into_iter(args.preset_pool, args.executor_pool)
            .collect::<Vec<_>>(); // we have to collect here to not have borrow issues

        for object in objects {
            object.clone().set(
                args.ctx,
                args.preset_pool,
                args.executor_pool,
                args.fixture_selector_context,
                self.key.clone(),
                self.value.clone(),
            )?;
        }

        Ok(ActionRunResult::Default)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CueSetTriggerArgs {
    pub sequence_id: u32,
    pub cue_idx: CueIdx,
    pub trigger: CueTrigger,
}

impl FunctionDelegate for CueSetTriggerArgs {
    fn run(&self, args: ActionRunArgs) -> Result<ActionRunResult, ActionRunError> {
        Object::SequenceCue(self.sequence_id, self.cue_idx).set(
            args.ctx,
            args.preset_pool,
            args.executor_pool,
            args.fixture_selector_context,
            CueProperty::Trigger.to_string(),
            Box::new(self.trigger),
        )
    }
}
