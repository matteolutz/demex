use std::collections::HashMap;

use crate::{fixture::FixturePath, gdtf::Attribute, sequence::Sequence};

/// A cue-idx lookup table for each fixture and attribute in a sequence.
/// This is used to track which cues currently affect which fixture attributes
/// This is built lazily when a sequence is being advanced
#[derive(Default)]
pub struct FixtureTrackingTable {
    table: HashMap<FixturePath, HashMap<Attribute, Vec<usize>>>,

    /// The last cue index that was current when the tracking table was built
    /// This is used to determine how much of the tracking table needs to be rebuilt
    /// when advancing the sequence
    last_current_cue_idx: Option<usize>,
}

impl FixtureTrackingTable {
    pub fn rebuild(&mut self, current_cue_idx: usize, seq: &Sequence) {
        match self.last_current_cue_idx {
            Some(l) if l == current_cue_idx => {} // do nothing
            Some(l) if l > current_cue_idx => self.remove_cues(current_cue_idx + 1, l),
            Some(l) => self.build_from(l + 1, current_cue_idx, seq),
            None => self.build_from(0, current_cue_idx, seq),
        };

        self.last_current_cue_idx = Some(current_cue_idx);
    }

    /// Handle the insertion of a new cue at the given index
    /// If the table currently contains cues at or after the given index,
    /// the table will be rebuilt from the given index to the last current cue index
    fn handle_cue_insert(&mut self, cue_idx: usize, seq: &Sequence) {
        let Some(current_cue_idx) = self.last_current_cue_idx else {
            return;
        };

        if current_cue_idx < cue_idx {
            return;
        }

        self.remove_cues(cue_idx, current_cue_idx);
        self.build_from(cue_idx, current_cue_idx, seq);
    }

    /// Remove all cues from the tracking table that are in the range [from_cue_idx, to_cue_idx]
    fn remove_cues(&mut self, from_cue_idx: usize, to_cue_idx: usize) {
        for fixture_cues in self.table.values_mut() {
            for attribute_cues in fixture_cues.values_mut() {
                attribute_cues.retain(|&cue_idx| cue_idx < from_cue_idx || cue_idx > to_cue_idx);
            }
        }
    }

    /// Build the tracking table from the cues in the range [from_cue_idx, to_cue_idx]
    fn build_from(&mut self, from_cue_idx: usize, to_cue_idx: usize, seq: &Sequence) {
        for cue_idx in from_cue_idx..=to_cue_idx {
            let Some(cue) = seq.cues().get(cue_idx) else {
                continue;
            };

            for (&fixture_path, values) in cue.values() {
                let fixture_tracking = self.table.entry(fixture_path).or_default();
                for &attribute in values.keys() {
                    fixture_tracking.entry(attribute).or_default().push(cue_idx);
                }
            }
        }
    }
}
