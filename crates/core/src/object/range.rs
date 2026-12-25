use crate::{
    ExecutorPool, HomeableObject, Object, ObjectError, PresetPool, preset::FixturePresetId,
};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ObjectRange {
    from: Object,
    to: Object,
}

impl ObjectRange {
    pub fn new(from: Object, to: Object) -> Result<Self, ObjectError> {
        if from == to || from.rangable_with(&to) {
            Ok(Self { from, to })
        } else {
            Err(ObjectError::ObjectVariantMismatch(from, to))
        }
    }

    pub fn single(object: Object) -> Self {
        Self {
            from: object.clone(),
            to: object,
        }
    }

    pub fn from(&self) -> &Object {
        &self.from
    }

    pub fn to(&self) -> &Object {
        &self.to
    }

    pub fn is_single(&self) -> bool {
        self.from == self.to
    }

    pub fn as_tuple(&self) -> (&Object, &Object) {
        (&self.from, &self.to)
    }

    fn id_span<T>(
        range: impl Iterator<Item = T> + 'static,
        make_object: impl Fn(T) -> Object + 'static,
    ) -> Box<dyn Iterator<Item = Object>> {
        Box::new(range.map(make_object))
    }

    pub fn into_iter<'a>(
        self,
        preset_pool: &'a PresetPool,
        executor_pool: &'a ExecutorPool,
    ) -> Box<dyn Iterator<Item = Object> + 'a> {
        if self.from == self.to {
            return Box::new(std::iter::once(self.from));
        }

        match (self.from, self.to) {
            (Object::HomeableObject(h_from), Object::HomeableObject(h_to)) => {
                match (h_from, h_to) {
                    (HomeableObject::Executor(exec_from), HomeableObject::Executor(exec_to)) => {
                        Box::new(Self::id_span(exec_from..=exec_to, |id| {
                            Object::HomeableObject(HomeableObject::Executor(id))
                        }))
                    }
                    (HomeableObject::Group(group_from), HomeableObject::Group(group_to)) => {
                        Box::new(Self::id_span(group_from..=group_to, |id| {
                            Object::HomeableObject(HomeableObject::Group(id))
                        }))
                    }
                    _ => Box::new(std::iter::empty()),
                }
            }
            (Object::Preset(id_from), Object::Preset(id_to))
                if id_from.feature_group == id_to.feature_group =>
            {
                Self::id_span(id_from.preset_id..=id_to.preset_id, move |id| {
                    Object::Preset(FixturePresetId::new(id_from.feature_group, id))
                })
            }
            (Object::Macro(id_from), Object::Macro(id_to)) => {
                Self::id_span(id_from..=id_to, Object::Macro)
            }
            (Object::Sequence(id_from), Object::Sequence(id_to)) => {
                Self::id_span(id_from..=id_to, Object::Sequence)
            }
            (Object::SequenceCue(seq_from, cue_from), Object::SequenceCue(seq_to, cue_to))
                if seq_from == seq_to =>
            {
                Box::new(
                    preset_pool
                        .get_sequence(seq_from)
                        .into_iter()
                        .flat_map(move |seq| seq.cues_between(cue_from, cue_to))
                        .map(move |cue_idx| Object::SequenceCue(seq_from, cue_idx)),
                )
            }
            (Object::SequenceCue(seq_from, cue_from), Object::SequenceCueOut(seq_to))
                if seq_from == seq_to =>
            {
                Box::new(
                    preset_pool
                        .get_sequence(seq_from)
                        .into_iter()
                        .flat_map(move |seq| seq.cues_to_out(cue_from))
                        .map(move |cue_idx| Object::SequenceCue(seq_from, cue_idx))
                        .chain(std::iter::once(Object::SequenceCueOut(seq_from))),
                )
            }
            (Object::ExecutorCue(exec_from, cue_from), Object::ExecutorCue(exec_to, cue_to))
                if exec_from == exec_to =>
            {
                Box::new(
                    executor_pool
                        .executor(exec_from)
                        .into_iter()
                        .flat_map(|exec| preset_pool.get_sequence(exec.runtime().sequence_id))
                        .flat_map(move |seq| seq.cues_between(cue_from, cue_to))
                        .map(move |cue_idx| Object::ExecutorCue(exec_from, cue_idx)),
                )
            }
            _ => Box::new(std::iter::empty()),
        }
    }
}

impl<T: Into<Object>> From<T> for ObjectRange {
    fn from(value: T) -> Self {
        Self::single(value.into())
    }
}

impl std::fmt::Display for ObjectRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.from)?;

        if self.from != self.to {
            write!(f, " thru {}", self.to)?;
        }

        Ok(())
    }
}
