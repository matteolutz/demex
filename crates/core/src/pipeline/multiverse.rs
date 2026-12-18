use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Deref,
};

use demex_dmx::address::DmxAddress;

use crate::ClampedValue;

#[derive(Debug, Clone)]
pub struct DmxUniverse {
    values: [u8; 512],
}

impl Deref for DmxUniverse {
    type Target = [u8; 512];

    fn deref(&self) -> &Self::Target {
        &self.values
    }
}

impl Default for DmxUniverse {
    fn default() -> Self {
        Self { values: [0; 512] }
    }
}

impl DmxUniverse {
    pub fn set_value(&mut self, channel: u16, value: u8) {
        if channel == 0 || channel > 512 {
            log::warn!(
                "Attempted to set DMX value for invalid channel: {}",
                channel
            );
            return;
        }

        self.values[(channel - 1) as usize] = value;
    }
}

#[derive(Debug, Default, Clone)]
pub struct DmxMultiverse {
    universes: BTreeMap<u16, DmxUniverse>,
    dirty_universes: BTreeSet<u16>,
}

impl DmxMultiverse {
    pub fn with_universes(universes: impl IntoIterator<Item = u16>) -> Self {
        Self {
            universes: universes
                .into_iter()
                .map(|uni| (uni, DmxUniverse::default()))
                .collect(),
            dirty_universes: BTreeSet::new(),
        }
    }

    pub fn universes(&self) -> impl Iterator<Item = (u16, &DmxUniverse, bool)> + '_ {
        self.universes
            .iter()
            .map(|(uni, data)| (*uni, data, self.dirty_universes.contains(uni)))
    }

    pub fn num_dirty_universes(&self) -> usize {
        self.dirty_universes.len()
    }

    pub fn clear_dirty_universes(&mut self) {
        self.dirty_universes.clear();
    }

    #[inline]
    pub fn set_value(&mut self, address: DmxAddress, value: u8) {
        let universe = self.universes.entry(address.universe).or_default();
        universe.set_value(address.channel, value);
        self.dirty_universes.insert(address.universe);
    }

    #[inline]
    pub fn set_clamped_value(&mut self, addresses: &[DmxAddress], value: ClampedValue) {
        let mut bytes = value.to_bytes(addresses.len());
        for &addr in addresses.iter().rev() {
            self.set_value(addr, (bytes & 0xFF) as u8);
            bytes >>= 8;
        }
    }
}
