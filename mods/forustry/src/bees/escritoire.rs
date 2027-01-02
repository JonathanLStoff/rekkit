use super::Bee;
use crate::butterflies::Butterfly;
use crate::research::{Cross, Root, sorts};
use crate::trees::Tree;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_core::util::XorShift64;
use serde::{Deserialize, Serialize};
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
    pub species: String,
    pub state: State,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Game {
    pub bounty: u32,
    pub status: Status,
    pub tokens: Vec<Token>,

    pub specimen: String,
}

#[derive(Clone, Debug)]
pub enum Reward {
    Note(Cross),
    Items(&'static str, u32),
    Serum,
}

pub enum Specimen {
    Bee(Bee),
    Tree(Tree),
    Butterfly(Butterfly),
}

impl Specimen {
    fn root(&self) -> Root {
        match self {
            Self::Bee(_) => Root::Bees,
            Self::Tree(_) => Root::Trees,
            Self::Butterfly(_) => Root::Butterflies,
        }
    }

    fn species(&self) -> [&'static str; 2] {
        match self {
            Self::Bee(it) => [it.species().uid, it.hidden_species().uid],
            Self::Tree(it) => [it.species().uid, it.hidden_species().uid],
            Self::Butterfly(it) => [it.species().uid, it.hidden_species().uid],
        }
    }
}

fn below(rng: &mut XorShift64, n: usize) -> usize {
    (rng.next_u64() % n.max(1) as u64) as usize
}

fn chance(rng: &mut XorShift64) -> f32 {
    (rng.next_u64() >> 40) as f32 / (1_u32 << 24) as f32
}

pub fn token_count(specimen: &Specimen) -> usize {
    let count: u32 = specimen
        .species()
        .map(|uid| specimen.root().complexity(uid))
        .iter()
        .sum();
    (count + count % 2).clamp(6, 22) as usize
}

pub fn sample_size(specimen: &Specimen) -> usize {
    (token_count(specimen) / 4).clamp(2, INPUTS.len())
}

pub fn suitability(specimen: &Specimen, item: &str) -> f32 {
    if let Specimen::Bee(bee) = specimen {
        let species = bee.species();
        let mut made = species.products.iter().chain(species.specialties);
        if made.any(|(product, _)| *product == item) {
            return 1.0;
        }
    }
    match item {
        "forustry:honey_drop" => 0.5,
        "forustry:honeydew" => 0.7,
        _ if item.starts_with("forustry:")
            && item.ends_with("_comb")
            && !item.starts_with("forustry:crated_") =>
        {
            0.4
        }
        _ if Root::of_item(item) == Some(specimen.root()) => 1.0,
        _ => 0.0,
    }
}

pub fn accepts(specimen: Option<&Specimen>, slot: usize, item: &str) -> bool {
    if slot == SPECIMEN {
        return Root::of_item(item).is_some();
    }
    INPUTS.contains(&slot)
        && specimen
            .is_some_and(|it| slot < INPUTS.start + sample_size(it) && suitability(it, item) > 0.0)
}

impl Game {
    fn start(&mut self, it: &Specimen, specimen: &str, rng: &mut XorShift64) {
        let mut tokens = Vec::new();
        let own: Vec<_> = sorts().filter(|sort| sort.root == it.root()).collect();
        for _ in 0..token_count(it) / 2 {
            let token = Token {
                species: own[below(rng, own.len())].uid.into(),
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

    pub fn follow(
        &mut self,
        key: Option<&str>,
        specimen: impl FnOnce() -> Option<Specimen>,
        rng: &mut XorShift64,
    ) {
        match key {
            Some(key) if self.status != Status::Empty && self.specimen == key => {}
            Some(key) => match specimen() {
                Some(it) => self.start(&it, key, rng),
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

    pub fn probe(
        &mut self,
        specimen: &Specimen,
        samples: &mut [Option<Held>],
        rng: &mut XorShift64,
    ) {
        let Some(samples) = samples.get_mut(..sample_size(specimen)) else {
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
            let reveals = chance(rng) < suitability(specimen, &sample.item_id);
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

    pub fn rewards(&self, specimen: &Specimen, rng: &mut XorShift64) -> Vec<Reward> {
        if let Specimen::Butterfly(_) = specimen {
            return vec![Reward::Serum];
        }
        let [own, _] = specimen.species();
        let bounty = self.bounty.max(1);
        let mut rewards = Vec::new();
        if chance(rng) < 10.0 / bounty as f32 {
            let mut uses = Cross::all();
            uses.retain(|cross| cross.parents.contains(&own));
            if !uses.is_empty() {
                rewards.push(Reward::Note(uses.swap_remove(below(rng, uses.len()))));
            }
        }
        let Specimen::Bee(bee) = specimen else {
            return rewards;
        };
        let species = bee.species();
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
