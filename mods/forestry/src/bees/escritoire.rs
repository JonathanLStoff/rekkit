//! The escritoire's research game (`EscritoireGame`, `EscritoireGameBoard`, `TileEscritoire`).

use super::{Bee, Caste, MUTATIONS, Mutation, SPECIES};
use rekkit_core::inventory::ItemStack as Held;
use rekkit_core::util::XorShift64;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::ops::Range;

pub const SPECIMEN: usize = 0;
pub const RESULTS: Range<usize> = 1..7;
pub const INPUTS: Range<usize> = 7..12;
pub const SLOTS: usize = 12;
const BOUNTY_MAX: u32 = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    #[default]
    Empty,
    Playing,
    Failure,
    Success,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    #[default]
    Unrevealed,
    Probed,
    Selected,
    Matched,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Token {
    /// The species' uid: two tokens of one species match.
    pub species: String,
    pub state: State,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Game {
    pub bounty: u32,
    pub status: Status,
    pub tokens: Vec<Token>,
    /// What the specimen's item carries, to notice another one in its place.
    pub specimen: String,
}

/// What winning pays.
#[derive(Clone, Copy, Debug)]
pub enum Reward {
    /// A research note naming a mutation.
    Note(&'static Mutation),
    Items(&'static str, u32),
}

fn below(rng: &mut XorShift64, n: usize) -> usize {
    (rng.next_u64() % n.max(1) as u64) as usize
}

fn chance(rng: &mut XorShift64) -> f32 {
    (rng.next_u64() >> 40) as f32 / (1_u32 << 24) as f32
}

/// `GeneticsUtil.getGeneticAdvancement`: the longest chain of mutations behind a species.
fn advancement(uid: &str, seen: &mut HashSet<&'static str>) -> u32 {
    if let Some(species) = SPECIES.iter().find(|s| s.uid == uid) {
        seen.insert(species.uid);
    }
    let mut highest = 0;
    for mutation in MUTATIONS.iter().filter(|m| m.result == uid) {
        for parent in mutation.parents {
            if !seen.contains(parent) {
                highest = highest.max(advancement(parent, seen));
            }
        }
    }
    1 + highest
}

fn complexity(uid: &str) -> u32 {
    1 + advancement(uid, &mut HashSet::new())
}

/// The board's size for a specimen: both species' complexity, even, 6 to 22.
pub fn token_count(bee: &Bee) -> usize {
    let count = complexity(bee.species().uid) + complexity(bee.hidden_species().uid);
    (count + count % 2).clamp(6, 22) as usize
}

/// How many of the input slots a probe takes from.
pub fn sample_size(bee: &Bee) -> usize {
    (token_count(bee) / 4).clamp(2, INPUTS.len())
}

/// How likely one sample of `item` reveals a token.
pub fn suitability(bee: &Bee, item: &str) -> f32 {
    let species = bee.species();
    let mut made = species.products.iter().chain(species.specialties);
    if made.any(|(product, _)| *product == item) {
        return 1.0;
    }
    match item {
        "forestry:honey_drop" => 0.5,
        "forestry:honeydew" => 0.7,
        _ if item.starts_with("forestry:")
            && item.ends_with("_comb")
            && !item.starts_with("forestry:crated_") =>
        {
            0.4
        }
        _ if Caste::of(item).is_some() => 1.0,
        _ => 0.0,
    }
}

/// What a slot takes; `specimen` is the bee in slot 0.
// shortcut: only bees are specimens, add trees and butterflies when their research bounty is ported.
pub fn accepts(specimen: Option<&Bee>, slot: usize, item: &str) -> bool {
    if slot == SPECIMEN {
        return Caste::of(item).is_some();
    }
    INPUTS.contains(&slot)
        && specimen.is_some_and(|bee| {
            slot < INPUTS.start + sample_size(bee) && suitability(bee, item) > 0.0
        })
}

impl Game {
    fn start(&mut self, bee: &Bee, specimen: &str, rng: &mut XorShift64) {
        let mut tokens = Vec::new();
        for _ in 0..token_count(bee) / 2 {
            let token = Token {
                species: SPECIES[below(rng, SPECIES.len())].uid.into(),
                state: State::Unrevealed,
            };
            tokens.extend([token.clone(), token]);
        }
        for at in (1..tokens.len()).rev() {
            tokens.swap(at, below(rng, at + 1));
        }
        *self = Self {
            bounty: BOUNTY_MAX,
            status: Status::Playing,
            tokens,
            specimen: specimen.into(),
        };
    }

    fn reset(&mut self) {
        *self = Self {
            bounty: BOUNTY_MAX,
            ..Self::default()
        };
    }

    /// Follows slot 0: a new specimen (`key` is what its item carries) starts a game, none ends it.
    pub fn follow(
        &mut self,
        key: Option<&str>,
        bee: impl FnOnce() -> Option<Bee>,
        rng: &mut XorShift64,
    ) {
        match key {
            Some(key) if self.status != Status::Empty && self.specimen == key => {}
            Some(key) => match bee() {
                Some(bee) => self.start(&bee, key, rng),
                None => self.reset(),
            },
            None if self.status != Status::Empty => self.reset(),
            None => {}
        }
    }

    fn hide_probed(&mut self) {
        for token in &mut self.tokens {
            if token.state == State::Probed {
                token.state = State::Unrevealed;
            }
        }
    }

    /// Takes one sample from each of the first input slots; needs all of them filled.
    pub fn probe(&mut self, bee: &Bee, samples: &mut [Option<Held>], rng: &mut XorShift64) {
        let Some(samples) = samples.get_mut(..sample_size(bee)) else {
            return;
        };
        if self.status != Status::Playing || samples.iter().any(Option::is_none) {
            return;
        }
        if self.bounty > 1 {
            self.bounty -= 1;
        }
        self.hide_probed();
        for slot in samples {
            let Some(sample) = slot else { continue };
            let reveals = chance(rng) < suitability(bee, &sample.item_id);
            sample.count -= 1;
            if sample.count == 0 {
                *slot = None;
            }
            if reveals {
                let hidden = |t: &&mut Token| t.state == State::Unrevealed;
                let mut unrevealed: Vec<_> = self.tokens.iter_mut().filter(hidden).collect();
                if !unrevealed.is_empty() {
                    let at = below(rng, unrevealed.len());
                    unrevealed[at].state = State::Probed;
                }
            }
        }
    }

    /// Turns a token over; true if that cleared the board.
    pub fn choose(&mut self, at: usize) -> bool {
        let open = |state: State| !matches!(state, State::Matched | State::Selected);
        if self.status != Status::Playing || !self.tokens.get(at).is_some_and(|t| open(t.state)) {
            return false;
        }
        match self.tokens.iter().position(|t| t.state == State::Selected) {
            None => {
                self.tokens[at].state = State::Selected;
                self.hide_probed();
            }
            Some(other) if self.tokens[other].species == self.tokens[at].species => {
                self.tokens[at].state = State::Matched;
                self.tokens[other].state = State::Matched;
                if self.tokens.iter().all(|t| t.state == State::Matched) {
                    self.status = Status::Success;
                }
                self.hide_probed();
            }
            Some(other) => {
                self.tokens[at].state = State::Failed;
                self.tokens[other].state = State::Failed;
                self.status = Status::Failure;
            }
        }
        self.status == Status::Success
    }

    /// `getResearchBounty`: maybe a note, then the species' specialties (early wins) and products.
    pub fn rewards(&self, bee: &Bee, rng: &mut XorShift64) -> Vec<Reward> {
        let species = bee.species();
        let bounty = self.bounty.max(1);
        let mut rewards = Vec::new();
        if chance(rng) < 10.0 / bounty as f32 {
            let uses: Vec<_> = MUTATIONS
                .iter()
                .filter(|m| m.parents.contains(&species.uid))
                .collect();
            if !uses.is_empty() {
                rewards.push(Reward::Note(uses[below(rng, uses.len())]));
            }
        }
        let specialties = if bounty > 10 {
            species.specialties
        } else {
            &[]
        };
        for &(item, _) in specialties.iter().chain(species.products) {
            let size = below(rng, bounty as usize / 2) as u32;
            rewards.push(Reward::Items(item, size.max(1)));
        }
        rewards
    }
}

/// Puts a reward into the result slots; what does not fit is lost, as in the original.
pub fn stow(results: &mut [Option<Held>], mut stack: Held) {
    for held in results.iter_mut().flatten() {
        if held.item_id == stack.item_id && held.damage == stack.damage && held.extra == stack.extra
        {
            let fits = held
                .max_stack_size
                .saturating_sub(held.count)
                .min(stack.count);
            held.count += fits;
            stack.count -= fits;
        }
    }
    if stack.count > 0
        && let Some(free) = results.iter_mut().find(|slot| slot.is_none())
    {
        *free = Some(stack);
    }
}
