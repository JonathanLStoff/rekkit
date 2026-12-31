use std::collections::BTreeSet;

use crate::spell::effect::{Element, Enhancement, Levels, Modifier, SpellEffect};
use crate::world::Pos;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paradigm {
    Projectile,
    SelfCast,
    Melee,
    Tool,
}

impl Paradigm {
    pub fn from_meta(meta: u8) -> Self {
        match meta {
            0 => Self::Projectile,
            2 => Self::Melee,
            3 => Self::Tool,
            _ => Self::SelfCast,
        }
    }

    pub fn takes_enhancement(self) -> bool {
        self != Self::Melee
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Effect(Element),

    Modifier(Modifier),

    Enhancement { kind: Enhancement, limit: u8 },

    Pass,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chain {
    pub paradigm: Paradigm,
    pub levels: Levels,
    pub buffer: Vec<SpellEffect>,
}

impl Chain {
    pub fn new(paradigm: Paradigm) -> Self {
        Self {
            paradigm,
            levels: Levels::default(),
            buffer: Vec::new(),
        }
    }

    pub fn apply(&mut self, block: Block) {
        match block {
            Block::Effect(element) => self.buffer.push(SpellEffect::new(element)),
            Block::Modifier(modifier) => {
                if let Some(last) = self.buffer.last_mut() {
                    last.modifier = modifier;
                }
            }
            Block::Enhancement { kind, limit } => match self.buffer.last_mut() {
                Some(last) => {
                    if last.levels.get(kind) < limit {
                        last.levels.bump(kind);
                    }
                }
                None => {
                    if limit > 0 && self.paradigm.takes_enhancement() {
                        self.levels.bump(kind);
                    }
                }
            },
            Block::Pass => {}
        }
    }
}

pub trait Spells {
    fn block_at(&self, at: Pos) -> Option<(Block, Option<Pos>)>;
}

pub fn run(spells: &dyn Spells, paradigm: Paradigm, start: Option<Pos>) -> Chain {
    let mut chain = Chain::new(paradigm);
    let mut seen = BTreeSet::new();
    let mut at = start;
    while let Some(pos) = at {
        if !seen.insert(pos) {
            break;
        }
        let Some((block, next)) = spells.block_at(pos) else {
            break;
        };
        chain.apply(block);
        at = next;
    }
    chain
}
