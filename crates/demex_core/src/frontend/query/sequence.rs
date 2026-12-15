use crate::{
    FrontendQuery,
    executor::ActiveCue,
    sequence::{
        cue::CueIdx,
        frontend::{FrontendCue, FrontendSequence},
    },
};

#[derive(Debug)]
pub struct SequenceQuery {
    pub sequence_id: u32,
}

pub struct SequenceQueryResponse {
    pub sequence: FrontendSequence,
    pub first_executor: Option<(u32, Vec<ActiveCue>)>,
}

impl FrontendQuery for SequenceQuery {
    type Response = Option<SequenceQueryResponse>;

    fn respond(self, payload: super::FrontendQueryHandlerPayload) -> Self::Response {
        let sequence = payload.show.preset_pool.get_sequence(self.sequence_id);
        if let Ok(sequence) = sequence {
            let frontend_sequence = sequence.into();

            let first_executor = payload
                .show
                .executor_pool
                .executors_for_sequence(self.sequence_id)
                .next()
                .map(|exec| {
                    let active_cues = exec.runtime().active_fading_cues().cloned().collect();
                    (exec.id(), active_cues)
                });

            Some(SequenceQueryResponse {
                sequence: frontend_sequence,
                first_executor,
            })
        } else {
            None
        }
    }
}

#[derive(Debug)]
pub struct SequenceCueQuery {
    pub sequence_id: u32,
    pub cue_idx: CueIdx,
}

impl FrontendQuery for SequenceCueQuery {
    type Response = Option<FrontendCue>;

    fn respond(self, payload: super::FrontendQueryHandlerPayload) -> Self::Response {
        payload
            .show
            .preset_pool
            .get_sequence(self.sequence_id)
            .ok()
            .and_then(|seq| seq.find_cue(self.cue_idx).ok())
            .map(|cue| cue.into())
    }
}

#[derive(Debug)]
pub struct ExecutorSequenceQuery {
    pub executor_id: u32,
}

impl FrontendQuery for ExecutorSequenceQuery {
    type Response = Option<FrontendSequence>;

    fn respond(self, payload: super::FrontendQueryHandlerPayload) -> Self::Response {
        let executor = payload.show.executor_pool.executor(self.executor_id).ok();
        let sequence_id = executor.map(|exec| exec.runtime().sequence_id);

        let frontend_sequence = sequence_id
            .and_then(|id| payload.show.preset_pool.get_sequence(id).ok())
            .map(|seq| seq.into());

        frontend_sequence
    }
}
