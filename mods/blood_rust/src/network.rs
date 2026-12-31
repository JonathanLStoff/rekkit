use crate::world::Owner;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const ORB_CAPACITY: [i32; 6] = [5_000, 25_000, 150_000, 1_000_000, 10_000_000, 30_000_000];

pub fn orb_capacity(tier: u8) -> i32 {
    usize::from(tier)
        .checked_sub(1)
        .and_then(|i| ORB_CAPACITY.get(i))
        .copied()
        .unwrap_or(1)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Entry {
    pub name: String,

    pub lp: i32,

    pub max_orb: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Payment {
    Paid,

    Hurt { amount: f32 },
}

pub fn hurt_steps(energy: i32) -> i32 {
    energy.max(0).saturating_add(99) / 100
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SoulNetwork {
    entries: BTreeMap<Owner, Entry>,
}

impl SoulNetwork {
    pub fn see(&mut self, owner: Owner, name: &str) {
        self.entries.entry(owner).or_default().name = name.to_owned();
    }

    pub fn lp(&self, owner: Owner) -> i32 {
        self.entries.get(&owner).map_or(0, |e| e.lp)
    }

    pub fn max_orb(&self, owner: Owner) -> u8 {
        self.entries.get(&owner).map_or(0, |e| e.max_orb)
    }

    pub fn set_max_orb(&mut self, owner: Owner, tier: u8) {
        let entry = self.entries.entry(owner).or_default();
        entry.max_orb = entry.max_orb.max(tier);
    }

    pub fn add_from_orb(&mut self, owner: Owner, amount: i32, capacity: i32) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let entry = self.entries.entry(owner).or_default();
        if entry.lp >= capacity {
            return 0;
        }
        let new = capacity.min(entry.lp.saturating_add(amount));
        let added = new.saturating_sub(entry.lp);
        entry.lp = new;
        added
    }

    pub fn syphon(&mut self, owner: Owner, amount: i32) -> bool {
        if amount < 0 || self.lp(owner) < amount {
            return false;
        }
        if let Some(entry) = self.entries.get_mut(&owner) {
            entry.lp -= amount;
        }
        true
    }

    pub fn syphon_or_hurt(&mut self, owner: Owner, amount: i32) -> Payment {
        if amount <= 0 || self.syphon(owner, amount) {
            return Payment::Paid;
        }
        Payment::Hurt {
            amount: hurt_steps(amount) as f32,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub owner: Owner,
    pub name: String,
}

pub fn bind_if_unbound(
    slot: &mut Option<Binding>,
    player: Owner,
    name: &str,
    allowed: bool,
) -> bool {
    if slot.is_some() {
        return true;
    }
    if !allowed {
        return false;
    }
    *slot = Some(Binding {
        owner: player,
        name: name.to_owned(),
    });
    true
}

pub fn owns(binding: Option<&Binding>, holder: Owner) -> bool {
    matches!(binding, Some(b) if b.owner == holder)
}
