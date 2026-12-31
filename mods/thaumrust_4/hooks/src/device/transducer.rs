use super::relay;
use crate::node::seed;
use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use tc::aspect::AspectList;
use tc::node::Node;
use tc::trees::Dice;

const TRANSDUCER: &str = "thaumrust_4:node_transducer";
const NODE: &str = "thaumrust_4:aura_node";
pub const ENERGIZED: &str = "thaumrust_4:energized_aura_node";
const BASIC: &str = "thaumrust_4:node_stabilizer";
const ADVANCED: &str = "thaumrust_4:advanced_node_stabilizer";
const AIR: &str = "minecraft:air";
const NODE_KEY: &str = "Node";
const CHARGE_KEY: &str = "Charge";
const KEY: &str = "Transducer";
pub const PRIMALS: [&str; 6] = ["aer", "terra", "ignis", "aqua", "ordo", "perditio"];
const FULL: u32 = 1000;
const REVERT_AT: u32 = 50;
const CHECK: i64 = 20;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Charge {
    pub on: bool,
    pub base: Vec<(String, i32)>,
    pub vis: Vec<(String, i32)>,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct State {
    count: u32,
    reverting: bool,
}

pub fn pack(list: &AspectList) -> Vec<(String, i32)> {
    list.iter().map(|(t, n)| (t.to_owned(), n)).collect()
}

pub fn unpack(list: &[(String, i32)]) -> AspectList {
    let mut out = AspectList::new();
    for (tag, n) in list {
        out.add(tag, *n);
    }
    out
}

fn drain_unit(game: &mut Game<'_>, at: [i32; 3], dice: &mut dyn Dice) {
    game.native_with_mod_block_entity(at, |e| {
        let mut node = machine::get::<Node>(&e.nbt, NODE_KEY)?;
        let held: Vec<&str> = PRIMALS
            .into_iter()
            .filter(|t| node.aspects.amount(t) > 0)
            .collect();
        if held.is_empty() {
            return None;
        }
        let tag = held[dice.below(held.len() as u32) as usize];
        node.aspects.remove(tag, 1);
        machine::put(&mut e.nbt, NODE_KEY, &node);
        Some(())
    });
}

fn energise(game: &mut Game<'_>, at: [i32; 3], dice: &mut dyn Dice) {
    let Some(node) = game
        .native_with_mod_block_entity(at, |e| machine::get::<Node>(&e.nbt, NODE_KEY))
        .flatten()
    else {
        return;
    };
    let base = pack(&node.energize(dice));
    let charge = Charge {
        on: true,
        vis: base.clone(),
        base,
    };
    game.set_block(at, ENERGIZED);
    game.native_with_mod_block_entity(at, |e| {
        machine::put(&mut e.nbt, NODE_KEY, &node);
        machine::put(&mut e.nbt, CHARGE_KEY, &charge);
        Some(())
    });
}

fn reset_vis(game: &mut Game<'_>, at: [i32; 3], dice: &mut dyn Dice) {
    game.native_with_mod_block_entity(at, |e| {
        let node = machine::get::<Node>(&e.nbt, NODE_KEY)?;
        let mut charge: Charge = machine::get(&e.nbt, CHARGE_KEY)?;
        if node.kind == tc::node::NodeKind::Unstable && dice.below(500) == 0 {
            charge.base = pack(&node.energize(dice));
        }
        charge.vis = charge.base.clone();
        machine::put(&mut e.nbt, CHARGE_KEY, &charge);
        Some(())
    });
}

fn revert(game: &mut Game<'_>, at: [i32; 3]) {
    game.set_block(at, NODE);
    game.native_with_mod_block_entity(at, |e| {
        let mut node = machine::get::<Node>(&e.nbt, NODE_KEY)?;
        node.aspects = AspectList::new();
        machine::put(&mut e.nbt, NODE_KEY, &node);
        machine::put(&mut e.nbt, CHARGE_KEY, &Charge::default());
        Some(())
    });
}

pub struct TransducerPart;

#[mod_api::horizon_part]
impl BlockPart for TransducerPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for TransducerPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == TRANSDUCER {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let time = game.game_time();
        let dimension = game.level.dimension_id().to_owned();
        let node_at = [pos[0], pos[1] - 1, pos[2]];
        let stab_at = [pos[0], pos[1] - 2, pos[2]];
        let mut state: State = machine::get(&event.entity.nbt, KEY).unwrap_or_default();
        let mut dice = seed(pos, time);
        let powered = game.native_neighbor_signal(pos) > 0;
        let present = matches!(game.native_block(stab_at).as_str(), BASIC | ADVANCED);
        let stable = present && game.native_neighbor_signal(stab_at) == 0;
        let mut block = game.native_block(node_at);
        if block == ENERGIZED && time % CHECK == 0 && !stable {
            game.set_block(node_at, AIR);
            let _ = game.level.explode(
                game.host,
                None,
                node_at.map(|v| f64::from(v) + 0.5),
                3.0,
                false,
                ExplosionInteraction::None,
                ExplosionSettings::default(),
            );
            block.clear();
        }
        if block == ENERGIZED {
            relay::track(&dimension, node_at, true);
            state.reverting = true;
            state.count = if powered {
                FULL
            } else {
                state.count.saturating_sub(1)
            };
            if state.count <= REVERT_AT {
                revert(&mut game, node_at);
                state = State::default();
            } else {
                reset_vis(&mut game, node_at, &mut dice);
            }
        } else {
            if state.reverting {
                state = State::default();
            }
            if powered && present && block == NODE {
                if state.count < FULL {
                    drain_unit(&mut game, node_at, &mut dice);
                }
                state.count = (state.count + 1).min(FULL);
                if state.count >= FULL {
                    energise(&mut game, node_at, &mut dice);
                    relay::track(&dimension, node_at, true);
                    state = State {
                        count: FULL,
                        reverting: true,
                    };
                }
            } else {
                state.count = state.count.saturating_sub(1);
            }
        }
        machine::put(&mut event.entity.nbt, KEY, &state);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("node_transducer")
        .blocks(&["node_transducer"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, TransducerPart) {
        log::error!("thaumrust_4 node transducer: {error:?}");
    }
}
