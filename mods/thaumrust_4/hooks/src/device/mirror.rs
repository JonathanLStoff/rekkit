use crate::essentia::{self, cancel};
use crate::stack;
use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use tc::essentia::Offer;

const KEY: &str = "mirror";
const MAGIC: &str = "thaumrust_4:magic_mirror";
const ESSENTIA: &str = "thaumrust_4:essentia_mirror";
const HAND: &str = "thaumrust_4:magic_hand_mirror";
const BLOCK_KEY: &str = "link";
const SPEED: f64 = 0.2;

#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
pub struct Link {
    pub dimension: String,
    pub pos: [i32; 3],
}

pub struct MirrorPart;

#[mod_api::horizon_part]
impl BlockPart for MirrorPart {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(item) = event.stack else {
            return;
        };
        let block = Game::at(&mut *host, event.level).native_block(event.pos);
        placed(host, event.pos, &block, item);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for MirrorPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == MAGIC {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        pass_items(host, event.pos);
    }
}

fn is_mirror(block: &str) -> bool {
    block == MAGIC || block == ESSENTIA
}

fn delta(name: &str) -> Option<[f64; 3]> {
    Some(match name {
        "down" => [0.0, -1.0, 0.0],
        "up" => [0.0, 1.0, 0.0],
        "north" => [0.0, 0.0, -1.0],
        "south" => [0.0, 0.0, 1.0],
        "west" => [-1.0, 0.0, 0.0],
        "east" => [1.0, 0.0, 0.0],
        _ => return None,
    })
}

fn facing_in(host: &mut dyn ServerHost, dimension: &str, pos: [i32; 3]) -> Option<[f64; 3]> {
    let level = host.level(dimension)?;
    let game = Game::at(host, level);
    delta(&game.native_block_property(pos, "facing")?)
}

fn link_at(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<Link> {
    let mut game = Game::new(host)?;
    game.native_with_mod_block_entity(pos, |other| {
        machine::get::<Option<Link>>(&other.nbt, BLOCK_KEY)
    })
    .flatten()
    .flatten()
}

fn set_link(host: &mut dyn ServerHost, pos: [i32; 3], link: Option<Link>) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    game.native_with_mod_block_entity(pos, |other| {
        machine::put(&mut other.nbt, BLOCK_KEY, &link);
    });
}

fn here(host: &mut dyn ServerHost) -> String {
    host.dimension().to_string()
}

fn pass_items(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(link) = link_at(host, pos) else {
        return;
    };
    let Some(exit) = facing_in(host, &link.dimension, link.pos) else {
        return;
    };
    let Some(game) = Game::new(host) else {
        return;
    };
    let x = f64::from(pos[0]);
    let y = f64::from(pos[1]);
    let z = f64::from(pos[2]);
    let found = game
        .level
        .entities_in(&*game.host, [x, y, z], [x + 1.0, y + 1.0, z + 1.0])
        .unwrap_or_default();
    let landing = [
        f64::from(link.pos[0]) + 0.5 + exit[0],
        f64::from(link.pos[1]) + 0.5 + exit[1],
        f64::from(link.pos[2]) + 0.5 + exit[2],
    ];
    let motion = exit.map(|c| c * SPEED);
    for entity in found {
        if game.host.item_entity(entity).is_none() {
            continue;
        }
        entity.teleport_to_level(&mut *game.host, &link.dimension, landing, None);
        entity.set_velocity(&mut *game.host, motion);
    }
}

fn neighbour(pos: [i32; 3], side: usize) -> [i32; 3] {
    const STEP: [[i32; 3]; 6] = [
        [0, -1, 0],
        [0, 1, 0],
        [0, 0, -1],
        [0, 0, 1],
        [-1, 0, 0],
        [1, 0, 0],
    ];
    let s = STEP[side % 6];
    [pos[0] + s[0], pos[1] + s[1], pos[2] + s[2]]
}

pub fn offer(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<Offer> {
    let link = link_at(host, pos)?;
    if link.dimension != here(host) {
        return None;
    }
    (0..6).find_map(|side| essentia::own_offer(host, neighbour(link.pos, side), side ^ 1))
}

pub fn take(host: &mut dyn ServerHost, pos: [i32; 3], aspect: &str, n: i32) -> i32 {
    let Some(link) = link_at(host, pos) else {
        return 0;
    };
    if link.dimension != here(host) {
        return 0;
    }
    (0..6)
        .map(|side| essentia::own_take(host, neighbour(link.pos, side), side ^ 1, aspect, n))
        .find(|&got| got > 0)
        .unwrap_or(0)
}

pub fn right_click(mut game: Game<'_>, event: &mut RightClickBlockEvent<'_>) {
    let pos = event.click.pos;
    let block = game.native_block(pos);
    if !is_mirror(&block) {
        return;
    }
    let held = game.held().map(|s| s.item.clone()).unwrap_or_default();
    if held != MAGIC && held != HAND || held == HAND && block != MAGIC {
        return;
    }
    let Some(mut item) = game.held().and_then(|s| game.engine(s)) else {
        return;
    };
    let link = Link {
        dimension: game.host.dimension().to_string(),
        pos,
    };
    stack::write(&mut item, KEY, &link);
    cancel(event);
    game.consume_held();
    let out = game.stack(&item);
    game.give(&out);
    game.sync(pos);
}

pub fn placed(host: &mut dyn ServerHost, pos: [i32; 3], block: &str, item: &ItemStack) {
    if !is_mirror(block) {
        return;
    }
    let Some(link) = stack::read::<Link>(item, KEY) else {
        return;
    };
    let dimension = here(host);
    set_link(host, pos, Some(link.clone()));
    if link.dimension == dimension {
        set_link(host, link.pos, Some(Link { dimension, pos }));
    }
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(link) = link_at(host, pos) else {
        return;
    };
    if link.dimension == here(host) && link_at(host, link.pos).is_some_and(|l| l.pos == pos) {
        set_link(host, link.pos, None);
    }
}

pub fn register(r: &mut dyn Registrar) {
    for name in ["magic_mirror", "essentia_mirror"] {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, MirrorPart) {
            log::error!("{name}: {error:?}");
        }
    }
}
