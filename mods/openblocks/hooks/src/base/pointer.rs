//! The pointer's right click (`MetaPointer`), and the blocks that take one.

use std::sync::{Arc, RwLock};

use mod_api::*;
use ox::base::pointer::{Point, Pointable, Pointables, Pointing, point, ray};
use rekkit_hooks::game::Game;

const POINTER: &str = "openblocks:pointer";
const CUSTOM_DATA: &str = "minecraft:custom_data";
const LAST_POINT: &str = "lastPoint";

type TakesPointer = dyn for<'a> Pointable<Game<'a>> + Send + Sync;

static POINTABLES: RwLock<Pointables<TakesPointer>> = RwLock::new(Pointables::new());

/// Says that `block` (a full id) takes a pointer: the original's `IPointable` on its tile entity.
/// A group calls it from its own `register`, with an `impl Pointable<Game<'_>>`.
// The cannon is the only caller and comes with the world group.
#[allow(dead_code)]
pub fn takes_pointer(block: &str, takes: impl for<'a> Pointable<Game<'a>> + Send + Sync + 'static) {
    match POINTABLES.write() {
        Ok(mut blocks) => blocks.add(block, Arc::new(takes)),
        Err(error) => log::error!("{block} will not take a pointer: {error}"),
    }
}

fn pointable(game: &Game, at: [i32; 3]) -> Option<Arc<TakesPointer>> {
    POINTABLES.read().ok()?.get(&game.native_block(at))
}

fn compound<'a>(tag: &'a Compound, key: &str) -> Option<&'a Compound> {
    match tag.get(&key.into()) {
        Some(Tag::Compound(inner)) => Some(inner),
        _ => None,
    }
}

fn last_point(stack: &ItemStack) -> Option<Point> {
    let patch = stack.components()?.as_nbt();
    let stored = compound(compound(patch, CUSTOM_DATA)?, LAST_POINT)?;
    let number = |key: &str| match stored.get(&key.into()) {
        Some(Tag::Int(v)) => Some(*v),
        _ => None,
    };
    let dimension = match stored.get(&"d".into()) {
        Some(Tag::String(id)) => String::from_utf16_lossy(&id.0),
        _ => return None,
    };
    Some(Point {
        at: [number("x")?, number("y")?, number("z")?],
        dimension,
    })
}

/// `stack` with `point` stored on it, its other data kept.
fn with_last_point(stack: &ItemStack, point: &Point) -> Option<ItemStack> {
    let mut stored = Compound::default();
    for (key, value) in ["x", "y", "z"].into_iter().zip(point.at) {
        stored.insert(key.into(), Tag::Int(value));
    }
    // The original's dimension number has no meaning any more: dimensions have ids.
    stored.insert("d".into(), Tag::String(point.dimension.as_str().into()));

    let patch = stack.components().map(|c| c.as_nbt());
    let mut data = patch
        .and_then(|p| compound(p, CUSTOM_DATA))
        .cloned()
        .unwrap_or_default();
    data.insert(LAST_POINT.into(), Tag::Compound(stored));
    let mut change = Compound::default();
    change.insert(CUSTOM_DATA.into(), Tag::Compound(data));

    let mut stack = stack.clone();
    match stack.apply_components(&change) {
        Ok(_) => Some(stack),
        Err(error) => {
            log::error!("the pointer could not keep its point: {error:?}");
            None
        }
    }
}

fn use_pointer(game: &mut Game, player: u128, stack: &ItemStack) -> Option<()> {
    let sneaking = game.is_sneaking();
    if !sneaking {
        return None;
    }
    let [_, look] = game.sight()?;
    let [from, to] = ray(game.feet()?, look);
    // The original's ray stops at a block's outline (tall grass too) and passes through liquids.
    let hit = game
        .level
        .clip(&*game.host, from, to, ClipBlock::Outline, ClipFluid::None)
        .filter(|hit| !hit.miss)
        .map(|hit| hit.block);
    let last = last_point(stack);
    let pointing = point(
        sneaking,
        hit,
        game.host.dimension(),
        last.as_ref(),
        |at| game.is_loaded(at),
        |at| pointable(game, at).is_some(),
    );
    match pointing {
        Pointing::Nothing => {}
        Pointing::Start(picked) => {
            let kept = with_last_point(stack, &picked)?;
            let entity = game.level.entity_by_uuid(&*game.host, EntityUuid(player))?;
            let living = game.host.living(entity)?;
            let hand = EquipmentSlot::MainHand;
            if let Err(error) = living.set_equipment(game.host, hand, Some(kept)) {
                log::error!("the pointer in the hand was not changed: {error:?}");
                return None;
            }
            pointable(game, picked.at)?.on_pointing_start(game, picked.at);
        }
        Pointing::End { at, hit } => pointable(game, at)?.on_pointing_end(game, at, hit),
    }
    Some(())
}

struct Use;

#[mod_api::horizon_part]
impl ItemPart for Use {
    /// Never an answer of its own: the original hands the stack back unchanged, so no arm swings.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        // The original has no off hand.
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        use_pointer(&mut game, event.player, event.stack);
        None
    }
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let pointer = r.item_key(POINTER);
    r.item_part(pointer, Use);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Cannon;

    impl Pointable<Game<'_>> for Cannon {
        fn on_pointing_start(&self, _game: &mut Game<'_>, _at: [i32; 3]) {}
        fn on_pointing_end(&self, _game: &mut Game<'_>, _at: [i32; 3], _hit: [i32; 3]) {}
    }

    #[test]
    fn a_group_can_name_its_block() {
        takes_pointer("openblocks:test_cannon", Cannon);
        let blocks = POINTABLES.read().expect("nothing panicked with it");
        assert!(blocks.get("openblocks:test_cannon").is_some());
        assert!(blocks.get("openblocks:other").is_none());
    }
}
