//! Capacitors, wrenches, igniter, chiller and multimeter. A tool's RF is kept in its own custom data
//! ("energy"); a capacitor's on/off state is "active".

use std::collections::HashMap;

use super::sides;
use mod_api::*;
use rekkit_core::materials::is_wrench;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::rf::{RF, RfReceiver, receiver};
use rekkit_hooks::{Game, bridge};
use thermal::fluid_machine::FluidMachine;
use thermal::tool;

const NS: &str = "thermal_rustpansion:";
const ENERGY: &str = "energy";
const ACTIVE: &str = "active";
/// The four facings a wrench turns a block through, in order.
const TURNS: [&str; 4] = ["north", "east", "south", "west"];
/// A dynamo's faces in the original's order (`ForgeDirection`: down, up, north, south, west, east).
const DYNAMO_TURNS: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
const CAPACITORS: [&str; 6] = [
    "capacitor_creative",
    "capacitor_potato",
    "capacitor_basic",
    "capacitor_hardened",
    "capacitor_reinforced",
    "capacitor_resonant",
];

pub(super) fn stored(stack: &ItemStack) -> u64 {
    bridge::custom_data(stack)
        .get(ENERGY)
        .and_then(|text| text.parse().ok())
        .unwrap_or(0)
}

pub(super) fn set_entry(stack: &mut ItemStack, key: &str, value: String) {
    let entries = HashMap::from([(key.to_string(), value)]);
    bridge::set_custom_data(stack, &entries, None);
}

/// The player's main hand holds `stack` with `edit` applied.
fn edit_held(
    host: &mut dyn ServerHost,
    player: u128,
    stack: &ItemStack,
    edit: impl FnOnce(&mut ItemStack),
) -> Option<()> {
    let place = ItemPlace::PlayerHand {
        player,
        hand: Hand::Main,
    };
    if place.stack(host)?.item() != stack.item() {
        return None;
    }
    let mut next = stack.clone();
    edit(&mut next);
    // In place, so an item still in use (the miner) keeps the change.
    host.transaction(|host, tx| {
        place
            .edit(host, tx, |held| *held = next)
            .then_some(())
            .ok_or(())
    })
    .ok()
}

/// Whether the item in hand can pay `cost` (creative pays nothing).
pub(super) fn can_pay(game: &Game, stack: &ItemStack, cost: u64) -> bool {
    game.is_creative() || stored(stack) >= cost
}

/// Takes `cost` RF from the item in hand, once a change is made. Creative takes none.
pub(super) fn pay(
    host: &mut dyn ServerHost,
    player: u128,
    stack: &ItemStack,
    cost: u64,
) -> Option<()> {
    let creative = Game::new(host)?
        .with_player(player, Some(stack))
        .is_creative();
    if creative {
        return Some(());
    }
    let left = stored(stack).saturating_sub(cost);
    edit_held(host, player, stack, |s| {
        set_entry(s, ENERGY, left.to_string())
    })
}

/// The hotbar's nine slots.
const HOTBAR: usize = 9;

fn is_active(stack: &ItemStack) -> bool {
    bridge::custom_data(stack)
        .get(ACTIVE)
        .is_some_and(|v| v == "1")
}

/// The RF a `thermal_rustpansion:` item holds, or None for an item that keeps no RF.
pub(super) fn rf_item(game: &mut Game, stack: &ItemStack) -> Option<u64> {
    let id = game.stack(stack).item;
    let id: &str = &id;
    if !id.starts_with(NS) || !bridge::custom_data(stack).contains_key(ENERGY) {
        return None;
    }
    Some(stored(stack))
}

/// Empties an RF item (the enervation dynamo takes all of its energy).
pub(super) fn drain(stack: &mut ItemStack) {
    set_entry(stack, ENERGY, "0".into());
}

/// The charger's working slot: feeds an RF item from the input, charges it from the buffer, and
/// passes it to the output once full.
pub(super) fn charge_working(game: &mut Game, machine: &mut FluidMachine) {
    machine.feed_working();
    let Some(held) = machine.inventory.slots[1].clone() else {
        return;
    };
    let Some(mut item) = sides::engine_stack(game, &held) else {
        return;
    };
    let stored = rf_item(game, &item).unwrap_or(0);
    let Some((now, full)) = machine.charge_working(stored) else {
        return;
    };
    set_entry(&mut item, ENERGY, now.to_string());
    machine.inventory.slots[1] = Some(sides::held_of(game, &item));
    machine.empty_working(full);
}

/// The RF item an `thermal_rustpansion:` item is, with its name.
fn capacitor_of(game: &mut Game, stack: &ItemStack) -> Option<(String, tool::Capacitor)> {
    let id = game.stack(stack).item;
    let name = id.strip_prefix(NS)?;
    let cap = tool::rf_rates(name)?;
    Some((name.to_string(), cap))
}

/// The item bar for a charge from 0 to 1: its width in pixels of 13 and the game's colour for it.
pub(super) fn charge_bar(left: f32) -> (i32, u32) {
    let left = left.clamp(0.0, 1.0);
    let width = (left * 13.0).round() as i32;
    let (red, green) = if left < 0.5 {
        (1.0, left * 2.0)
    } else {
        ((1.0 - left) * 2.0, 1.0)
    };
    let rgb = ((red * 255.0) as u32) << 16 | ((green * 255.0) as u32) << 8;
    (width, rgb)
}

/// Each tick, every active capacitor in the hotbar gives RF to the RF item the player holds: up to its
/// send rate, and the held item takes at most its receive rate in total. A capacitor never charges itself.
pub fn player_tick(host: &mut dyn ServerHost, player: PlayerRef) {
    super::rf_tools::miner_tick(host, player);
    let Some(selected) = player.selected_slot(&*host) else {
        return;
    };
    let Some(base) = Game::new(host) else {
        return;
    };
    let mut game = base.with_player(player.uuid(), None);
    let Some(held_stack) = game.slot(selected) else {
        return;
    };
    let Some(mut held) = game.engine(&held_stack) else {
        return;
    };
    let Some((_, target)) = capacitor_of(&mut game, &held) else {
        return;
    };
    let mut room = stored(&held);
    let mut budget = target.receive;
    let mut moved = false;
    for slot in (0..HOTBAR).filter(|&s| s != selected) {
        let Some(stack) = game.slot(slot) else {
            continue;
        };
        let Some(mut source) = game.engine(&stack) else {
            continue;
        };
        let Some((name, cap)) = capacitor_of(&mut game, &source) else {
            continue;
        };
        if !is_active(&source) {
            continue;
        }
        // Creative gives its full rate from an unlimited store, so it is never drained.
        let creative = name == "capacitor_creative";
        let held_rf = if creative {
            cap.capacity
        } else {
            stored(&source)
        };
        let give = tool::given(cap, held_rf, budget);
        let take = tool::accepted(target, room, give);
        if take == 0 {
            continue;
        }
        room += take;
        budget -= take;
        moved = true;
        if !creative {
            set_entry(&mut source, ENERGY, (held_rf - take).to_string());
            let s = game.stack(&source);
            game.set_slot(slot, Some(&s));
        }
    }
    if moved {
        set_entry(&mut held, ENERGY, room.to_string());
        let s = game.stack(&held);
        game.set_slot(selected, Some(&s));
    }
}

/// A capacitor: sneak + use in the air turns it on or off. An active one charges the held item
/// each tick (`player_tick`).
struct CapacitorItem;

#[mod_api::horizon_part]
impl ItemPart for CapacitorItem {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() || !game.is_sneaking() {
            return None;
        }
        let feet = game.feet()?;
        let active = is_active(event.stack);
        let pitch = if active { 0.5 } else { 0.8 };
        game.play_sound("minecraft:entity.experience_orb.pickup", feet, 0.2, pitch);
        let flag = if active { "0" } else { "1" };
        edit_held(host, event.player, event.stack, |s| {
            set_entry(s, ACTIVE, flag.into())
        })?;
        Some(InteractionResult::Success)
    }

    fn item_bar(&self, host: &dyn ClientHost, event: &mut ItemBarEvent<'_>) {
        let id = event.stack.item().id(host).to_string();
        let Some(cap) = id.strip_prefix(NS).and_then(tool::capacitor) else {
            return;
        };
        *event.bar = Some(charge_bar(stored(event.stack) as f32 / cap.capacity as f32));
    }
}

/// The wrench and the battle wrench: sneak takes a block of this mod down, a plain use turns its
/// facing. A block without a facing is not touched.
struct Wrench;

/// Takes the block down as a normal break does, once: the engine drops the block's loot and its
/// block entity's `pre_remove_side_effects` (the one item that keeps the block's data), and the
/// container's items come out of the engine's own removal.
fn dismantle(game: &mut Game, pos: [i32; 3]) -> bool {
    game.level
        .destroy_block(game.host, pos, true, None, false)
        .is_ok()
}

/// The side a `facing` name stands for.
fn side_named(name: &str) -> Side {
    match name {
        "down" => Side::Down,
        "up" => Side::Up,
        "north" => Side::North,
        "south" => Side::South,
        "west" => Side::West,
        _ => Side::East,
    }
}

/// The block's facing, one step on. A dynamo turns to the next face that has an energy receiver,
/// trying the five others in order (`TileDynamoBase.rotateBlock`). The other blocks take four steps.
fn turn(game: &mut Game, pos: [i32; 3]) -> bool {
    let Some(now) = game.native_block_property(pos, "facing") else {
        return false;
    };
    if game.native_block(pos).contains("dynamo_") {
        let Some(at) = DYNAMO_TURNS.iter().position(|&f| f == now) else {
            return false;
        };
        for step in 1..6 {
            let next = DYNAMO_TURNS[(at + step) % 6];
            if receiver(game, pos, side_named(next)).is_some() {
                return game.native_set_block_property(pos, "facing", next);
            }
        }
        return false;
    }
    let Some(at) = TURNS.iter().position(|&f| f == now) else {
        return false;
    };
    game.native_set_block_property(pos, "facing", TURNS[(at + 1) % 4])
}

/// Any mod's wrench, and this mod's battle wrench, which `rekkit_core`'s list lacks.
pub(super) fn wrenches(id: &str) -> bool {
    is_wrench(id) || id == "thermal_rustpansion:battle_wrench"
}

/// A tool in the main hand on one of this mod's blocks: a wrench turns it (sneak takes it down), a
/// multimeter or debugger reads it, a transfuser moves its RF. Each block's `use_item_on` calls this
/// first, since the block's own click (its screen) would win otherwise. `answer` keeps the item's
/// `use_on` from taking the same click again.
pub(super) fn tool_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
) -> Option<InteractionResult> {
    let stack = click.stack?;
    if click.hand != Hand::Main {
        return None;
    }
    let mut game = Game::new(host)?.with_player(click.player, Some(stack));
    let id = game.item_id(stack.item());
    match id.strip_prefix(NS) {
        _ if wrenches(&id) => {
            if game.is_sneaking() {
                dismantle(&mut game, click.pos);
            } else {
                turn(&mut game, click.pos);
            }
        }
        Some("multimeter") => read_out(&mut game, click.pos, false),
        Some("debugger") => read_out(&mut game, click.pos, true),
        Some("transfuser") => {
            if !transfuse(&mut game, stack, click.pos, side_of(click.hit.face)) {
                return None;
            }
        }
        // Its own `use_on` comes after the block's window has opened.
        Some("diagram_redprint") => {
            super::diagrams::redprint_click(game.host, click.player, click.pos);
        }
        _ => return None,
    }
    game.answer()
}

#[mod_api::horizon_part]
impl ItemPart for Wrench {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() || !game.native_block(event.pos).starts_with(NS) {
            return None;
        }
        let done = if game.is_sneaking() {
            dismantle(&mut game, event.pos)
        } else {
            turn(&mut game, event.pos)
        };
        if !done {
            return None;
        }
        game.answer()
    }

    /// `ItemWrenchBattle#hitEntity`: the entity hit turns 90 degrees. The blow's 1 durability is the
    /// template sword's own weapon component.
    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        let battle = Game::new(host).map(|game| game.stack(event.stack).item);
        if battle.as_deref() != Some("thermal_rustpansion:battle_wrench") {
            return;
        }
        if let Some(entity) = host.entity(event.entity) {
            let [yaw, pitch] = entity.rotation(&*host).unwrap_or([0.0; 2]);
            entity.set_rotation(host, (yaw + 90.0) % 360.0, pitch);
        }
    }
}

/// The block a use in the air reaches (fire does not stop the ray, as in the original) and the
/// face it enters through. shortcut: a 0.1-block march along the look ray, no engine ray cast.
pub(super) fn reach(game: &Game, range: f64) -> Option<([i32; 3], [i32; 3])> {
    let [eye, look] = game.sight()?;
    let mut last = None;
    let mut t = 0.0;
    while t <= range {
        let at = [0, 1, 2].map(|i| (eye[i] + look[i] * t).floor() as i32);
        if !matches!(
            game.native_block(at).as_str(),
            "minecraft:air" | "minecraft:fire"
        ) {
            let prev = last.unwrap_or(at);
            let face = [0, 1, 2].map(|i| prev[i] - at[i]);
            return Some((at, face));
        }
        last = Some(at);
        t += 0.1;
    }
    None
}

/// Whether a tool's change takes its RF.
#[derive(PartialEq)]
enum Cost {
    Full,
    Free,
}

/// The igniter's change: a TNT block is primed (`TNT` lit: the block goes, a primed TNT with the
/// game's fuse of 80 takes its place), else the creepers next to the block are lit, else fire takes the
/// place of the air, grass, snow layer or other replaceable block there. TNT costs no RF, as in the original.
fn ignite(game: &mut Game, pos: [i32; 3], face: [i32; 3]) -> Option<Cost> {
    let open = [pos[0] + face[0], pos[1] + face[1], pos[2] + face[2]];
    if game.native_block(pos) == "minecraft:tnt" {
        let at = [
            f64::from(pos[0]) + 0.5,
            f64::from(pos[1]),
            f64::from(pos[2]) + 0.5,
        ];
        if !game.set_block(pos, "minecraft:air") {
            return None;
        }
        let mut nbt = Compound::default();
        nbt.insert("fuse".into(), Tag::Short(80));
        let dimension = game.host.dimension();
        game.host.summon(dimension, "minecraft:tnt", at, nbt);
        strike(game, open);
        return Some(Cost::Free);
    }
    if !ignite_creepers(game, open)
        && !(burnable(game, open) && game.set_block(open, "minecraft:fire"))
    {
        return None;
    }
    strike(game, open);
    Some(Cost::Full)
}

/// The igniter's sound. shortcut: only when it lights something, at a fixed pitch; the original plays
/// it at 0.8 to 1.2 on every block it aims at.
fn strike(game: &mut Game, open: [i32; 3]) {
    let at = open.map(|v| f64::from(v) + 0.5);
    game.play_sound("minecraft:item.flintandsteel.use", at, 0.2, 1.0);
}

/// Whether fire may take the place of the block at `at`. The original's look ray stops at a liquid, so
/// it never puts fire inside one.
fn burnable(game: &Game, at: [i32; 3]) -> bool {
    let kept = matches!(
        game.native_block(at).as_str(),
        "minecraft:fire" | "minecraft:soul_fire" | "minecraft:water" | "minecraft:lava"
    );
    let state = game.level.block_state(&*game.host, at);
    !kept && state.and_then(|state| game.host.block_states().replaceable(state)) == Some(true)
}

/// Lights the fuse of the creepers in the 1-block box at `at`. The engine has no creeper call, so
/// the console's `data merge` does it; only a creeper saves `ExplosionRadius`.
fn ignite_creepers(game: &mut Game, at: [i32; 3]) -> bool {
    let low = at.map(f64::from);
    let found = game
        .level
        .entities_in(&*game.host, low, low.map(|v| v + 1.0))
        .unwrap_or_default();
    let creeper = found.into_iter().any(|entity| {
        entity
            .nbt(game.host)
            .is_some_and(|nbt| nbt.contains_key(&"ExplosionRadius".into()))
    });
    if creeper {
        let dimension = game.host.dimension();
        let [x, y, z] = at;
        game.host.commands().run_command(&format!(
            "execute in {dimension} as @e[type=minecraft:creeper,x={x},y={y},z={z},dx=0,dy=0,dz=0] run data merge entity @s {{ignited:1b}}"
        ));
    }
    creeper
}

/// The chiller's change: living entities on the open side are put out, else a water source turns to
/// ice, a lava source to obsidian, or snow goes on the open side.
/// shortcut: snow is placed on any non-air block below it, with no can-survive check.
fn chill(game: &mut Game, pos: [i32; 3], face: [i32; 3]) -> Option<Cost> {
    let at = [pos[0] + face[0], pos[1] + face[1], pos[2] + face[2]];
    (snuff(game, at) || chill_block(game, pos, face)).then_some(Cost::Full)
}

/// Puts out the living entities in the 1-block box at `at`; whether there is any, burning or not.
fn snuff(game: &mut Game, at: [i32; 3]) -> bool {
    let low = at.map(f64::from);
    let high = low.map(|v| v + 1.0);
    let found = game
        .level
        .entities_in(&*game.host, low, high)
        .unwrap_or_default();
    let mut any = false;
    for entity in found {
        if game.host.living(entity).is_none() {
            continue;
        }
        entity.set_remaining_fire_ticks(game.host, 0);
        any = true;
    }
    any
}

fn chill_block(game: &mut Game, pos: [i32; 3], face: [i32; 3]) -> bool {
    let block = game.native_block(pos);
    let source = game.native_block_property(pos, "level").as_deref() == Some("0");
    match block.as_str() {
        "minecraft:water" if source => game.set_block(pos, "minecraft:ice"),
        "minecraft:lava" if source => game.set_block(pos, "minecraft:obsidian"),
        "minecraft:snow" => false,
        _ => {
            let at = [pos[0] + face[0], pos[1] + face[1], pos[2] + face[2]];
            block != "minecraft:air"
                && game.native_block(at) == "minecraft:air"
                && game.set_block_with(at, "minecraft:snow", &[("layers", "1")])
        }
    }
}

/// Runs an energy tool's change on `pos`/`face` and pays for it: a block click (`use_on`) or,
/// in the air, the block the look ray reaches (`use_item`).
fn energy_use(
    host: &mut dyn ServerHost,
    player: u128,
    stack: &ItemStack,
    hand: Hand,
    (cost, range): (u64, f64),
    change: fn(&mut Game, [i32; 3], [i32; 3]) -> Option<Cost>,
    target: Option<([i32; 3], [i32; 3])>,
) -> Option<InteractionResult> {
    if hand != Hand::Main {
        return None;
    }
    let mut game = Game::new(host)?.with_player(player, Some(stack));
    if !can_pay(&game, stack, cost) {
        return None;
    }
    let (pos, face) = match target {
        Some(hit) => hit,
        // `ItemIgniter`/`ItemChiller` use: far without sneaking, at arm's length with it.
        None if !game.is_sneaking() => reach(&game, range)?,
        None if game.is_creative() => reach(&game, 5.0)?,
        None => reach(&game, 4.5)?,
    };
    let taken = change(&mut game, pos, face)?;
    game.answer()?;
    if taken == Cost::Full {
        pay(host, player, stack, cost)?;
    }
    Some(InteractionResult::Success)
}

/// The igniter: a block next to the clicked one catches fire, and the change costs RF.
struct Igniter;

#[mod_api::horizon_part]
impl ItemPart for Igniter {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let target = Some((event.pos, event.face));
        energy_use(
            host,
            event.player,
            event.stack,
            event.hand,
            (tool::IGNITER_ENERGY, tool::IGNITER_RANGE),
            ignite,
            target,
        )
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if Game::new(host)?.with_player(event.player, None).answered() {
            return None;
        }
        energy_use(
            host,
            event.player,
            event.stack,
            event.hand,
            (tool::IGNITER_ENERGY, tool::IGNITER_RANGE),
            ignite,
            None,
        )
    }
}

/// The chiller: see `chill`. Each change costs RF.
struct Chiller;

#[mod_api::horizon_part]
impl ItemPart for Chiller {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let target = Some((event.pos, event.face));
        energy_use(
            host,
            event.player,
            event.stack,
            event.hand,
            (tool::CHILLER_ENERGY, tool::CHILLER_RANGE),
            chill,
            target,
        )
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if Game::new(host)?.with_player(event.player, None).answered() {
            return None;
        }
        energy_use(
            host,
            event.player,
            event.stack,
            event.hand,
            (tool::CHILLER_ENERGY, tool::CHILLER_RANGE),
            chill,
            None,
        )
    }
}

/// The multimeter and the debugger (the original's two modes of one item): a block of this mod reads
/// out its id and, where it holds RF, its store; the debugger heads it with the side that read it.
struct Multimeter {
    debug: bool,
}

#[mod_api::horizon_part]
impl ItemPart for Multimeter {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() || !game.native_block(event.pos).starts_with(NS) {
            return None;
        }
        read_out(&mut game, event.pos, self.debug);
        game.answer()
    }
}

fn read_out(game: &mut Game, pos: [i32; 3], debug: bool) {
    // `BlockCoFHBase#debugBlock`, which a sneaking debugger calls instead, is empty.
    if debug && game.is_sneaking() {
        return;
    }
    // `ItemMultimeter#doItemUse`: a sneaking multimeter opens the block's own settings.
    if !debug
        && game.is_sneaking()
        && let Some(player) = game.player()
        && (super::lights::open_config(game, pos, player)
            || super::plates::open_config(game, pos, player))
    {
        return;
    }
    if debug {
        game.native_chat("-Server-");
    }
    let line = game.native_block(pos);
    game.native_chat(&line);
    if let Some(cap) = game.level.capability(game.host, &RF, pos, None) {
        let store = cap.store(game.host);
        let line = format!("{} / {} RF", store.stored, store.capacity);
        game.native_chat(&line);
    }
}

const MODE: &str = "mode";
/// The player's inventory slots (hotbar, then main).
const INVENTORY: usize = 36;

/// The side a clicked face points out along.
fn side_of(face: [i32; 3]) -> Side {
    Side::ALL
        .iter()
        .copied()
        .find(|s| s.offset() == face)
        .unwrap_or(Side::Up)
}

/// The inventory's RF items, with their slot, their item and their rates.
fn inventory_rf(game: &mut Game) -> Vec<(usize, ItemStack, tool::Capacitor)> {
    (0..INVENTORY)
        .filter_map(|slot| {
            let stack = game.slot(slot)?;
            let source = game.engine(&stack)?;
            let (_, cap) = capacitor_of(game, &source)?;
            Some((slot, source, cap))
        })
        .collect()
}

/// The RF store of the clicked block itself, through its `side`.
fn store_of(game: &mut Game, pos: [i32; 3], side: Side) -> Option<Capability<dyn RfReceiver>> {
    game.level
        .capability(game.host, &RF, pos, Some(rekkit_hooks::game::face(side)))
}

/// Mode 0: the block's provider on `side` gives RF into the inventory's RF items. The offer and the
/// items' room are counted first, then only what the provider really gives is stored.
fn take_block(game: &mut Game, pos: [i32; 3], side: Side) -> bool {
    let Some(cap) = store_of(game, pos, side) else {
        return false;
    };
    let offer = cap.extract_rf(game.host, tool::TRANSFUSER_MOVE, true);
    let mut room = offer;
    let mut plan = Vec::new();
    for (slot, source, rate) in inventory_rf(game) {
        let held = stored(&source);
        let take = tool::accepted(rate, held, room);
        room -= take;
        if take > 0 {
            plan.push((slot, source, held, take));
        }
    }
    let total = offer - room;
    if total == 0 {
        return false;
    }
    let mut left = cap.extract_rf(game.host, total, false);
    if left == 0 {
        return false;
    }
    for (slot, mut source, held, take) in plan {
        let give = take.min(left);
        if give == 0 {
            continue;
        }
        left -= give;
        set_entry(&mut source, ENERGY, (held + give).to_string());
        let s = game.stack(&source);
        game.set_slot(slot, Some(&s));
    }
    true
}

/// Mode 1: the first RF item with RF to give gives it to the block's receiver on `side`, as much as
/// the receiver really takes (simulated, then moved).
fn give_block(game: &mut Game, pos: [i32; 3], side: Side) -> bool {
    let Some(cap) = store_of(game, pos, side) else {
        return false;
    };
    let found = inventory_rf(game)
        .into_iter()
        .find_map(|(slot, source, rate)| {
            // A creative capacitor gives from an unlimited store, so it is never drained (`player_tick`).
            let creative = game.stack(&source).item == format!("{NS}capacitor_creative");
            let held = if creative {
                rate.capacity
            } else {
                stored(&source)
            };
            let give = tool::given(rate, held, tool::TRANSFUSER_MOVE);
            (give > 0).then_some((slot, source, held, give, creative))
        });
    let Some((slot, mut source, held, give, creative)) = found else {
        return false;
    };
    let offer = cap.receive_rf(game.host, give, true);
    let moved = cap.receive_rf(game.host, offer, false);
    if moved == 0 {
        return false;
    }
    if !creative {
        set_entry(&mut source, ENERGY, (held - moved).to_string());
        let s = game.stack(&source);
        game.set_slot(slot, Some(&s));
    }
    true
}

/// Moves RF between the block and the inventory in the transfuser's mode; false when none moved.
fn transfuse(game: &mut Game, stack: &ItemStack, pos: [i32; 3], side: Side) -> bool {
    let gives = bridge::custom_data(stack)
        .get(MODE)
        .is_some_and(|v| v == "1");
    if gives {
        give_block(game, pos, side)
    } else {
        take_block(game, pos, side)
    }
}

/// The transfuser: a right-click on a block moves up to `TRANSFUSER_MOVE` RF between the block and
/// the inventory, in the mode its custom data "mode" holds (0 takes, 1 gives).
struct Transfuser;

#[mod_api::horizon_part]
impl ItemPart for Transfuser {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() {
            return None;
        }
        if !transfuse(&mut game, event.stack, event.pos, side_of(event.face)) {
            return None;
        }
        game.answer()
    }

    /// Sneak + use in the air flips the mode, as a capacitor flips `active`, and says which it is now.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() || !game.is_sneaking() {
            return None;
        }
        let feet = game.feet()?;
        let gives = bridge::custom_data(event.stack)
            .get(MODE)
            .is_some_and(|v| v == "1");
        let pitch = if gives { 0.5 } else { 0.8 };
        game.play_sound("minecraft:entity.experience_orb.pickup", feet, 0.2, pitch);
        let next = if gives { "0" } else { "1" };
        edit_held(host, event.player, event.stack, |s| {
            set_entry(s, MODE, next.into())
        })?;
        let line = if gives {
            "Transfuser mode: take from blocks."
        } else {
            "Transfuser mode: give to blocks."
        };
        if let Some(player) = host.player(event.player) {
            let _ = player.tell(host, Text::literal(line));
        }
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(&format!("{NS}transfuser"));
    r.item_part(key, Transfuser);
    for name in CAPACITORS {
        if tool::capacitor(name).is_some() {
            let key = r.item_key(&format!("{NS}{name}"));
            r.item_part(key, CapacitorItem);
        }
    }
    for name in ["wrench", "battle_wrench"] {
        let key = r.item_key(&format!("{NS}{name}"));
        r.item_part(key, Wrench);
    }
    let key = r.item_key(&format!("{NS}igniter"));
    r.item_part(key, Igniter);
    let key = r.item_key(&format!("{NS}chiller"));
    r.item_part(key, Chiller);
    for (name, debug) in [("multimeter", false), ("debugger", true)] {
        let key = r.item_key(&format!("{NS}{name}"));
        r.item_part(key, Multimeter { debug });
    }
}
