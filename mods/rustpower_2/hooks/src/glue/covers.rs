//! Covers that share a block (`TileCovered`). A lone cover is its own block; a second one in the
//! same space turns it into `rustpower_2:microblock`, whose block entity holds them all.

use super::{bridge, world};
use crate::{Entity, Game, Stack, game};
use mod_api::{
    BlockEntityDrawContext, BlockEntityShapes, ClientHost, Compound, Identifier,
    ItemDisplayContext, ItemStack, Tag,
};
use rp2::core::covers;
use rp2::core::microblock::{Placement, get_placement};
use rp2::core::multipart::TileCovered;
use rp2::core::traits::Coverable;

pub const SHARED: &str = "rustpower_2:microblock";
/// Said by the block's state, so its model shows the plate only when it holds no covers.
const HOLDS: &str = "shared";

/// The covers a saved compound holds, under the original's keys.
pub fn read(nbt: &Compound) -> TileCovered {
    let Some(Tag::Int(mask)) = nbt.get(&"cvm".into()) else {
        return TileCovered::default();
    };
    let bytes: Vec<u8> = match nbt.get(&"cvs".into()) {
        Some(Tag::ByteArray(b)) => b.clone(),
        _ => Vec::new(),
    };
    TileCovered::from_nbt(*mask, &bytes)
}

fn write(tile: &TileCovered) -> Compound {
    let (mask, bytes) = tile.to_nbt();
    let mut nbt = Compound::default();
    nbt.insert("cvm".into(), Tag::Int(mask));
    nbt.insert("cvs".into(), Tag::ByteArray(bytes));
    nbt
}

/// The covers in the block at `pos`; None when it is no cover.
fn held(game: &Game, pos: [i32; 3]) -> Option<TileCovered> {
    let block = game.native_block(pos);
    if block == SHARED {
        let entity = game.host.block_entity(game.level, pos)?;
        return Some(read(&entity.data(&*game.host)?));
    }
    covers::damage(&block)?;
    covers::lone(&block, &game.native_block_property(pos, "facing")?)
}

fn put(game: &mut Game, pos: [i32; 3], tile: &TileCovered) -> bool {
    let alone = covers::as_lone(tile);
    if (tile.block_empty() || alone.is_some())
        && let Some(entity) = game.host.block_entity(game.level, pos)
    {
        // Its removal scatters what it still holds.
        let _ = entity.replace_data(game.host, write(&TileCovered::default()));
    }
    if tile.block_empty() {
        return world::set(game, pos, "minecraft:air");
    }
    if let Some((block, facing)) = alone {
        return game.set_block_with(pos, &block, &[("facing", facing)]);
    }
    if game.native_block(pos) != SHARED && !game.set_block_with(pos, SHARED, &[(HOLDS, "true")]) {
        return false;
    }
    let Some(entity) = game.host.block_entity(game.level, pos) else {
        return false;
    };
    if let Err(error) = entity.replace_data(game.host, write(tile)) {
        log::error!("rustpower_2: the covers at {pos:?} were not saved: {error:?}");
        return false;
    }
    let boxes: Vec<[f64; 6]> = covers::parts(tile)
        .filter_map(|(slot, _)| Some(tile.part_bounds(slot)?.map(f64::from)))
        .collect();
    if let Err(error) = entity.set_shapes(
        game.host,
        Some(BlockEntityShapes::new(boxes.clone(), boxes)),
    ) {
        log::error!("rustpower_2: the covers at {pos:?} have no shape: {error:?}");
    }
    game.sync(pos);
    true
}

/// What a click with a cover does.
pub enum Placed {
    /// The game's own placement does the same.
    Vanilla,
    Done,
    /// The original puts no cover there.
    Refused,
}

/// A right click on `pos` with a cover: into the space clicked when it has room, else beside it.
pub fn place(
    game: &mut Game,
    stack: &Stack,
    pos: [i32; 3],
    face: [i32; 3],
    point: [f64; 3],
) -> Option<Placed> {
    let damage = covers::damage(&stack.item)?;
    let side = rp2::Direction::ALL
        .iter()
        .position(|&d| world::offset([0; 3], d) == face)? as i32;
    let local = std::array::from_fn(|i| point[i] - f64::from(pos[i]));
    let clicked = held(game, pos).and_then(|t| covers::part_at(&t, local, face));
    let click = Placement {
        pos,
        side,
        hit: point,
        sub_hit: clicked.map_or(-1, |slot| slot as i32),
    };
    let fits = |at: [i32; 3], _: i32, slot: i32, cov: i32| match held(game, at) {
        Some(tile) => tile.can_add_cover(slot, cov),
        None => world::is_air(&game.native_block(at)),
    };
    let Some(spot) = get_placement(&click, damage, &fits) else {
        // Grass, water and the like: the game knows what it may replace.
        let beside = std::array::from_fn(|i| pos[i] + face[i]);
        let solid = held(game, pos).is_some() || held(game, beside).is_some();
        return Some(if solid {
            Placed::Refused
        } else {
            Placed::Vanilla
        });
    };
    let there = held(game, spot.pos);
    if there.is_none() && spot.pos != pos && spot.sub_hit == (side ^ 1) {
        return Some(Placed::Vanilla);
    }
    let mut tile = there.unwrap_or_default();
    let cov = rp2::core::multipart::damage_to_cover_data(damage) & 0xFFFF;
    if !tile.try_add_cover(spot.sub_hit, cov) || !put(game, spot.pos, &tile) {
        return Some(Placed::Refused);
    }
    if !game.is_creative() {
        game.consume_held();
    }
    let at = spot.pos.map(|c| f64::from(c) + 0.5);
    game.play_sound("minecraft:block.stone.place", at, 1.0, 0.8);
    Some(Placed::Done)
}

/// A player breaks the cover they look at; the others stay. False when there is none to take.
pub fn take(game: &mut Game, pos: [i32; 3]) -> bool {
    let Some((mut tile, [eye, view])) = held(game, pos).zip(game.sight()) else {
        return false;
    };
    let eye = std::array::from_fn(|i| eye[i] - f64::from(pos[i]));
    let Some(slot) = covers::looked_at(&tile, eye, view) else {
        return false;
    };
    let cov = tile.try_remove_cover(slot as i32);
    if !put(game, pos, &tile) {
        return false;
    }
    if let Some(item) = covers::id(slot, cov).filter(|_| !game.is_creative()) {
        game.pop_resource(pos, one(item));
    }
    true
}

/// Every cover of a saved shared block, for the breaks no player makes.
fn contents(nbt: &Compound) -> Vec<Stack> {
    let tile = read(nbt);
    covers::parts(&tile)
        .filter_map(|(slot, cov)| Some(one(covers::id(slot, cov)?)))
        .collect()
}

/// The covers as engine stacks, for a hook whose host cannot look an item up.
pub fn drops(nbt: &Compound) -> Vec<ItemStack> {
    let stacks = contents(nbt);
    let known = |s: &Stack| game::build(game::known_key(&s.item)?, s);
    stacks.iter().filter_map(known).collect()
}

fn one(item: String) -> Stack {
    Stack {
        item,
        count: 1,
        damage: 0,
        extra: None,
    }
}

/// What the client needs to draw them.
pub fn sent(entity: &Entity) -> Compound {
    write(&read(&entity.nbt))
}

/// Draws each cover as its item's model, which lies on the floor, turned onto its face.
pub fn draw(host: &dyn ClientHost, nbt: &Compound, draw: &mut (dyn BlockEntityDrawContext + '_)) {
    let tile = read(nbt);
    for (slot, cov) in covers::parts(&tile) {
        let (axis, degrees) = match slot {
            1 => ([1.0, 0.0, 0.0], 180.0),
            2 => ([1.0, 0.0, 0.0], 90.0),
            3 => ([1.0, 0.0, 0.0], -90.0),
            4 => ([0.0, 0.0, 1.0], -90.0),
            5 => ([0.0, 0.0, 1.0], 90.0),
            _ => ([1.0, 0.0, 0.0], 0.0),
        };
        let Some(id) = covers::id(slot, cov) else {
            continue;
        };
        let key = Identifier::parse(&id)
            .ok()
            .and_then(|id| host.item_key(&id));
        let stack = bridge::engine_stack(&rp2::ItemStack::new(id, 1));
        if let Some(item) = key.and_then(|key| game::build(key, &stack)) {
            draw.push();
            draw.rotate_about(axis, degrees, [0.5; 3]);
            draw.translate([0.5; 3]);
            draw.item(&item, ItemDisplayContext::None, None, 0);
            draw.pop();
        }
    }
}
