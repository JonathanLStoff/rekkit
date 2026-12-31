use crate::essentia::cancel;
use crate::stack;
use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use tc::aspect::{self, AspectList};
use tc::node::Node;
use tc::wand::Wand;

const PEDESTAL: &str = "thaumrust_4:wand_recharge_pedestal";
const FOCUS: &str = "thaumrust_4:compound_recharge_focus";
const WAND: &str = "thaumrust_4:wand";
const NODE: &str = "thaumrust_4:aura_node";
const KNOT: &str = "thaumrust_4:silverwood_knot";
const NODE_KEY: &str = "Node";
const KEY: &str = "Recharge";
const PRIMALS: [&str; 6] = ["aer", "terra", "ignis", "aqua", "ordo", "perditio"];
const EVERY: i64 = 5;
const RESCAN: i64 = 100;
const RANGE: i32 = 8;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Pedestal {
    nodes: Vec<[i32; 3]>,
}

pub struct RechargePart;

#[mod_api::horizon_part]
impl BlockPart for RechargePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for RechargePart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == PEDESTAL {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let time = game.game_time();
        if time % EVERY != 0 || game.native_block(pos) != PEDESTAL {
            return;
        }
        let Some(mut stack) = event.entity.items[0].clone() else {
            return;
        };
        let Some(mut wand) = stack::read::<Wand>(&stack, "wand") else {
            return;
        };
        let mut state: Pedestal = machine::get(&event.entity.nbt, KEY).unwrap_or_default();
        if time % RESCAN == 0 {
            state.nodes = scan(&mut game, pos);
        }
        let min = if wand.cap == "iron" || wand.rod == "wood" {
            0
        } else {
            1
        };
        let focus = game.native_block([pos[0], pos[1] + 1, pos[2]]) == FOCUS;
        let mut got = take(&mut game, &state.nodes, &wand, min, false);
        if got.is_none() && focus {
            got = take(&mut game, &state.nodes, &wand, min, true);
        }
        machine::put(&mut event.entity.nbt, KEY, &state);
        if let Some(tag) = got {
            wand.add_vis(tag, tc::wand::VIS);
            stack::write(&mut stack, "wand", &wand);
            crate::wand::dress(&mut stack, &wand);
            event.entity.items[0] = Some(stack);
        }
    }
}

fn index(tag: &str) -> Option<usize> {
    PRIMALS.iter().position(|p| *p == tag)
}

fn room(wand: &Wand, tag: &str) -> i32 {
    index(tag).map_or(0, |i| (wand.capacity() - wand.vis[i]).max(0))
}

fn scan(game: &mut Game<'_>, at: [i32; 3]) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    for dx in -RANGE..=RANGE {
        for dy in -RANGE..=RANGE {
            for dz in -RANGE..=RANGE {
                let p = [at[0] + dx, at[1] + dy, at[2] + dz];
                let block = game.native_block(p);
                if block == NODE || block == KNOT {
                    out.push(p);
                }
            }
        }
    }
    out
}

fn pick(node: &mut Node, wand: &Wand, min: i32, compound: bool) -> Option<&'static str> {
    if !compound {
        let tag = PRIMALS
            .into_iter()
            .find(|t| room(wand, t) > 0 && node.aspects.amount(t) > min)?;
        node.aspects.remove(tag, 1);
        return Some(tag);
    }
    let tags: Vec<String> = node
        .aspects
        .iter()
        .filter(|&(t, n)| !aspect::is_primal(t) && n > min)
        .map(|(t, _)| t.to_owned())
        .collect();
    for tag in tags {
        let mut one = AspectList::new();
        one.add(&tag, 1);
        let reduced = aspect::reduce(&one);
        if let Some(prim) = PRIMALS
            .into_iter()
            .find(|p| room(wand, p) > 0 && reduced.amount(p) > 0)
        {
            node.aspects.remove(&tag, 1);
            return Some(prim);
        }
    }
    None
}

fn take(
    game: &mut Game<'_>,
    nodes: &[[i32; 3]],
    wand: &Wand,
    min: i32,
    compound: bool,
) -> Option<&'static str> {
    nodes.iter().find_map(|&p| {
        game.native_with_mod_block_entity(p, |e| {
            let mut node = machine::get::<Node>(&e.nbt, NODE_KEY)?;
            let tag = pick(&mut node, wand, min, compound)?;
            machine::put(&mut e.nbt, NODE_KEY, &node);
            Some(tag)
        })
        .flatten()
    })
}

pub fn right_click(mut game: Game<'_>, event: &mut RightClickBlockEvent<'_>) {
    let pos = event.click.pos;
    if game.native_block(pos) != PEDESTAL {
        return;
    }
    let occupied = game.item_slot(pos, 0).is_some();
    if !occupied {
        let Some(item) = game
            .held()
            .filter(|s| s.item == WAND)
            .and_then(|s| game.engine(s))
        else {
            return;
        };
        if game.set_item_slot(pos, 0, Some(item)) {
            game.consume_held();
            cancel(event);
            game.sync(pos);
        }
    } else if game.held().is_none() {
        let Some(item) = game.item_slot(pos, 0) else {
            return;
        };
        game.set_item_slot(pos, 0, None);
        let out = game.stack(&item);
        game.give(&out);
        cancel(event);
        game.sync(pos);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("wand_recharge_pedestal")
        .blocks(&["wand_recharge_pedestal"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, RechargePart) {
        log::error!("thaumrust_4 wand pedestal: {error:?}");
    }
}
