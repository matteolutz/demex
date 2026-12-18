use std::collections::BTreeMap;

use crate::{fixture::FixturePath, gdtf::Attribute, sequence::Sequence};

/// A cue-idx lookup table for each fixture and attribute in a sequence.
/// This is used to track which cues currently affect which fixture attributes
/// This is built lazily when a sequence is being advanced
#[derive(Debug, Clone, Default)]
pub struct FixtureTrackingTable {
    table: BTreeMap<FixturePath, BTreeMap<Attribute, Vec<usize>>>,

    /// The last cue index that was current when the tracking table was built
    /// This is used to determine how much of the tracking table needs to be rebuilt
    /// when advancing the sequence
    last_current_cue_idx: Option<usize>,
}

impl FixtureTrackingTable {
    pub fn cues_for(
        &self,
        fixture_path: &FixturePath,
        attribute: &Attribute,
    ) -> Option<impl Iterator<Item = usize> + '_> {
        self.table
            .get(fixture_path)
            .and_then(|v| v.get(attribute))
            .map(|v| v.iter().copied())
    }
}

impl FixtureTrackingTable {
    pub fn clear(&mut self) {
        self.clear_cues();
        self.last_current_cue_idx = None;
    }

    pub fn rebuild(&mut self, current_cue_idx: usize, seq: &Sequence) {
        match self.last_current_cue_idx {
            Some(l) if l == current_cue_idx => {} // do nothing

            Some(l) if l > current_cue_idx => {
                // self.remove_cues(current_cue_idx + 1, l);
                self.clear_cues();
                self.build_from(0, current_cue_idx, seq);
            }
            Some(l) => self.build_from(l + 1, current_cue_idx, seq),

            None => self.build_from(0, current_cue_idx, seq),
        };

        self.last_current_cue_idx = Some(current_cue_idx);
    }

    /// Handle the insertion of a new cue at the given index
    /// If the table currently contains cues at or after the given index,
    /// the table will be rebuilt from the given index to the last current cue index
    pub fn handle_cue_insert(&mut self, cue_idx: usize, seq: &Sequence) {
        let Some(current_cue_idx) = self.last_current_cue_idx else {
            return;
        };

        if current_cue_idx < cue_idx {
            return;
        }

        self.remove_cues(cue_idx, current_cue_idx);
        self.build_from(cue_idx, current_cue_idx, seq);
    }

    /// Handle cues that have faded to 100%.
    /// This means, that any attribute values beneath this cue in the stack
    /// don't contribute to the final mixed value anymore and thus can be removed
    /// from the tracking.
    pub fn handle_done_cues(&mut self, done_cues: impl Iterator<Item = usize>) {
        for cue_idx in done_cues {
            for attribute_values in self.table.values_mut() {
                for values in attribute_values.values_mut() {
                    let Some(cue_pos) = values.iter().position(|&i| i == cue_idx) else {
                        continue;
                    };

                    // the cue is faded up to 100%, so every
                    // value below it is not needed
                    values.drain(0..cue_pos);
                }
            }
        }
    }

    /// Clear all cues from the tracking table but keep the
    /// structure of the table intact. This reduces allocations
    /// when rebuilding the table.
    fn clear_cues(&mut self) {
        for fixture_cues in self.table.values_mut() {
            for attribute_cues in fixture_cues.values_mut() {
                attribute_cues.clear();
            }
        }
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

            // TODO(MIB): look-a-head into next cue, check for .is_mib() and
            // already add the next cue to the tracking table, for all fixtures, that
            // don't have dimmer values in the current cue (how to check that??)

            for (&fixture_path, values) in cue.values() {
                let fixture_tracking = self.table.entry(fixture_path).or_default();
                for &attribute in values.keys() {
                    let cues = fixture_tracking.entry(attribute).or_default();

                    if cue.block {
                        // if the cue is a block cue, we clear all cues
                        // for this fixture and attribute
                        cues.clear();
                    }

                    cues.push(cue_idx);
                }
            }
        }
    }
}
