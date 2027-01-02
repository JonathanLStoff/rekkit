//! The miner: a held right-click beams a 3x3 patch at the ray's hit, after 20 ticks of use, and each
//! tick that breaks something costs 1 RF (`ItemMiner`). Its rules are in `thermal::tool`.

use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};
use thermal::tool;

use super::tools::{can_pay, pay, reach};

const NS: &str = "thermal_rustpansion:";
/// The use's full length in ticks, as the original's `getMaxItemUseDuration`.
const MAX_USE: i32 = 72_000;
/// Ticks of use before the first beam.
const DELAY: i32 = 20;

/// The miner's item part: a right-click starts the use, if it can pay for a tick.
struct Miner;

#[mod_api::horizon_part]
impl ItemPart for Miner {
    /// Without a time of its own the item could not be held in use.
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = MAX_USE;
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() || !can_pay(&game, event.stack, tool::MINER_ENERGY) {
            return None;
        }
        let living = LivingRef::new(host.player(event.player)?.entity());
        living.start_using_item(host, Hand::Main);
        Some(InteractionResult::Success)
    }
}

/// Whether the miner's player may change `pos`: `ServerLevel.mayInteract` (spawn protection, world
/// border) and `Player.mayBuild`. Claims are not in the engine's check.
fn may_change(game: &Game, pos: [i32; 3]) -> bool {
    let Some(player) = game.player().and_then(|id| game.host.player(id)) else {
        return false;
    };
    player.may_interact(&*game.host, pos).unwrap_or(false)
        && player.may_build(&*game.host).unwrap_or(false)
}

/// Breaks the block at `pos` with a diamond pickaxe, so the drops roll as the original's (the held
/// miner would drop nothing): false when the player may not change it, it is unbreakable, or nothing broke.
fn mine(game: &mut Game, pos: [i32; 3]) {
    if !may_change(game, pos) {
        return;
    }
    let hard = game
        .level
        .block_state(&*game.host, pos)
        .and_then(|state| game.host.block_states().destroy_speed(state));
    if hard.is_none_or(|hard| hard < 0.0) {
        return;
    }
    let pickaxe = Stack {
        item: "minecraft:diamond_pickaxe".into(),
        count: 1,
        damage: 0,
        extra: None,
    };
    let Some(tool) = game.engine(&pickaxe) else {
        return;
    };
    let _ = game
        .level
        .destroy_block(game.host, pos, true, Some(&tool), false);
}

/// Each tick a held miner is in use: after `DELAY` ticks it breaks the 3x3 patch in the plane of the
/// ray's hit. The use stops when the item in hand cannot pay for a tick.
pub fn miner_tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(selected) = player.selected_slot(&*host) else {
        return;
    };
    let living = LivingRef::new(player.entity());
    if living
        .item_use_remaining(&*host)
        // 0 when the player uses nothing: a miner only held does not dig.
        .is_none_or(|left| left == 0 || MAX_USE - left < DELAY)
    {
        return;
    }
    let uuid = player.uuid();
    let Some(base) = Game::new(host) else {
        return;
    };
    let mut game = base.with_player(uuid, None);
    let Some(held) = game.slot(selected) else {
        return;
    };
    if held.item != format!("{NS}miner") {
        return;
    }
    let Some(stack) = game.engine(&held) else {
        return;
    };
    if !can_pay(&game, &stack, tool::MINER_ENERGY) {
        living.release_using_item(game.host);
        return;
    }
    // `ItemMiner#onUsingTick`: every tick of the use costs, whatever it breaks.
    let hit = reach(&game, tool::MINER_RANGE);
    pay(game.host, uuid, &stack, tool::MINER_ENERGY);
    let Some((pos, face)) = hit else {
        return;
    };
    // The face's axis is the one the patch lies across; the other two span it.
    let normal = (0..3).max_by_key(|&i| face[i].abs()).unwrap_or(1);
    let (u, v) = ((normal + 1) % 3, (normal + 2) % 3);
    for a in -1..=1 {
        for b in -1..=1 {
            let mut at = pos;
            at[u] += a;
            at[v] += b;
            mine(&mut game, at);
        }
    }
}

const MODE: &str = "mode";
/// The player's inventory slots (hotbar, then main), as `ItemPlace::PlayerSlot`.
const INVENTORY: i32 = 36;

/// The pump's right-click on a block (`ItemPump#doItemUse`, mode 0): fills the first container in the
/// player's inventory from the block's tanks, or from the fluid source it is. The engine's pickup is
/// one transaction, so only what the container takes moves. Mode 1 (dispensing) is not here yet.
struct Pump;

#[mod_api::horizon_part]
impl ItemPart for Pump {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        pump(
            host,
            event.player,
            event.stack,
            Some((event.pos, event.face)),
        )
    }

    /// A fluid cannot be clicked: a use in the air pumps the source the look ray reaches.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        pump(host, event.player, event.stack, None)
    }
}

/// The reach of a pump's use in the air.
const PUMP_REACH: f64 = 5.0;

/// Fills the first container from `target`, or from what the look ray reaches, and pays for it.
fn pump(
    host: &mut dyn ServerHost,
    uuid: u128,
    stack: &ItemStack,
    target: Option<([i32; 3], [i32; 3])>,
) -> Option<InteractionResult> {
    let game = Game::new(host)?.with_player(uuid, Some(stack));
    let mode_one = bridge::custom_data(stack)
        .get(MODE)
        .is_some_and(|v| v == "1");
    if game.answered() || mode_one || !can_pay(&game, stack, tool::PUMP_ENERGY) {
        return None;
    }
    let (pos, face) = match target {
        Some(hit) => hit,
        None => reach(&game, PUMP_REACH)?,
    };
    if !may_change(&game, pos) {
        return None;
    }
    drop(game);
    let player = host.player(uuid)?;
    let level = player.level(host)?;
    let side = Direction::ALL.into_iter().find(|d| d.normal() == face);
    let moved = (0..INVENTORY).find_map(|slot| {
        let dest = ItemPlace::PlayerSlot { player: uuid, slot }.capability(host, &ITEM_FLUIDS)?;
        fluid_util::try_pickup_fluid(host, &dest, Some(player), level, pos, side)
    });
    moved?;
    let _ = pay(host, uuid, stack, tool::PUMP_ENERGY);
    Some(InteractionResult::Success)
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(&format!("{NS}miner"));
    r.item_part(key, Miner);
    let key = r.item_key(&format!("{NS}pump"));
    r.item_part(key, Pump);
}
