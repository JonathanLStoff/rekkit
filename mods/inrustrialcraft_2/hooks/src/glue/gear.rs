//! The electric and hand gear on the engine: the drills, chainsaw and electric hoe, the nano saber, the
//! mining laser and the scanners. The rules are in `ic2::gear`; this file reads the world and spends the
//! charge. The bronze tools are item components, not code.

use super::blast::{self, Charge};
use super::{items, kit};
use ic2::gear::combat::{self, Saber};
use ic2::gear::laser::{self, Beam, BlockBreak, BlockHit, Effect, Hit, Mode, Shot};
use ic2::gear::mining::Tool;
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

const PREFIX: &str = "inrustrialcraft_2:";
const ACTIVE: &str = "active";
const SETTING: &str = "laserSetting";
/// A beam flies its whole way in the tick it is fired in; no further than this.
const WALK_CAP: i32 = 256;
const OD_COST: i32 = 50;
const OV_COST: i32 = 250;

#[derive(Debug, Clone, Copy)]
enum Gear {
    Tool(Tool),
    Saber,
    Laser,
    Scanner { advanced: bool },
}

const ITEMS: [(&str, Gear); 8] = [
    ("mining_drill", Gear::Tool(Tool::MiningDrill)),
    ("diamond_drill", Gear::Tool(Tool::DiamondDrill)),
    ("chainsaw", Gear::Tool(Tool::Chainsaw)),
    ("electric_hoe", Gear::Tool(Tool::ElectricHoe)),
    ("nano_saber", Gear::Saber),
    ("mining_laser", Gear::Laser),
    ("od_scanner", Gear::Scanner { advanced: false }),
    ("ov_scanner", Gear::Scanner { advanced: true }),
];

/// `ItemElectricToolChainsaw`: its damage while it has charge.
const CHAINSAW_DAMAGE: i32 = 9;
static CHAINSAW: OnceLock<ItemKey> = OnceLock::new();
static SABER: OnceLock<ItemKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    CHAINSAW.get_or_init(|| r.item_key("inrustrialcraft_2:chainsaw"));
    SABER.get_or_init(|| r.item_key("inrustrialcraft_2:nano_saber"));
    let _ = rekkit_hooks::game::DUST.set(r.particle_key("minecraft:dust"));
    for (name, gear) in ITEMS {
        let item = r.item_key(&format!("{PREFIX}{name}"));
        r.item_part(item, gear);
    }
}

fn gear_of(id: &str) -> Option<Gear> {
    let name = id.strip_prefix(PREFIX)?;
    ITEMS
        .iter()
        .find(|(item, _)| *item == name)
        .map(|&(_, gear)| gear)
}

/// The acting player's uuid and main-hand item; None when nobody acts or holds nothing.
fn acting(host: &mut dyn ServerHost) -> Option<(u128, ItemStack)> {
    let player = host.acting_player()?;
    let living = host.living(player.entity())?;
    let held = living.equipment(&*host, EquipmentSlot::MainHand)?;
    Some((player.uuid(), held))
}

fn here(game: &Game) -> [i32; 3] {
    game.feet().unwrap_or([0.0; 3]).map(|c| c.floor() as i32)
}

fn setting_of(stack: &ItemStack) -> u8 {
    bridge::custom_data(stack)
        .get(SETTING)
        .and_then(|text| text.parse().ok())
        .unwrap_or(0)
}

fn set_setting(stack: &mut ItemStack, setting: u8) {
    let entry = HashMap::from([(SETTING.to_string(), setting.to_string())]);
    bridge::set_custom_data(stack, &entry, None);
}

/// The direction of a yaw and pitch in degrees, as the game's look vector.
fn direction(yaw: f32, pitch: f32) -> [f64; 3] {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]
}

/// The sound event of a mode's shot (`Tools/MiningLaser/...`).
fn sound_of(mode: Mode) -> &'static str {
    match mode {
        Mode::Mining | Mode::Horizontal | Mode::SuperHeat => "tools.mining_laser.mining_laser",
        Mode::LowFocus => "tools.mining_laser.mining_laser_low_focus",
        Mode::LongRange => "tools.mining_laser.mining_laser_long_range",
        Mode::Scatter => "tools.mining_laser.mining_laser_scatter",
        Mode::Explosive => "tools.mining_laser.mining_laser_explosive",
    }
}

/// `EntityMiningLaser`, its whole flight at once.
fn walk(game: &mut Game, origin: [f64; 3], dir: [f64; 3], mut beam: Beam) {
    for step in 1..=WALK_CAP {
        let at: [f64; 3] = std::array::from_fn(|k| origin[k] + dir[k] * f64::from(step));
        let pos = at.map(|c| c.floor() as i32);
        game.red_dust(at);
        let id = game.native_block(pos);
        let target = struck(game, at);
        let drops = if beam.smelt {
            game.block_drops(pos)
        } else {
            Vec::new()
        };
        let smelted: Vec<_> = drops.iter().filter_map(|drop| game.smelt(drop)).collect();
        let hit = if target.is_some() {
            Hit::Entity
        } else if id.ends_with("air") || id == "minecraft:water" || id == "minecraft:lava" {
            Hit::Nothing
        } else {
            Hit::Block(block_hit(game, pos, &id, &smelted))
        };
        let in_water = id == "minecraft:water";
        let result = beam.step(hit, in_water, &mut |n| kit::roll(game, n));
        match &result.effect {
            Effect::Nothing => {}
            Effect::Explode { strength } => {
                let charge = Charge {
                    power: *strength,
                    drops: 0.85,
                    damage: "minecraft:explosion",
                };
                blast::explode(game, at, &charge);
            }
            Effect::Entity { damage } => {
                if let Some(entity) = target.filter(|_| *damage > 0) {
                    let kind = "minecraft:arrow";
                    entity.hurt(game.host, kind, *damage as f32, None, None);
                    if beam.smelt {
                        entity.set_remaining_fire_ticks(game.host, 100 * *damage);
                    }
                }
            }
            Effect::Block(broken) => break_at(game, pos, broken, &smelted),
        }
        if result.ends {
            return;
        }
    }
}

/// Who stands in the way there, but for the one who fires.
fn struck(game: &Game, at: [f64; 3]) -> Option<EntityRef> {
    let own = kit::player(game);
    let (low, high) = (at.map(|c| c - 0.5), at.map(|c| c + 0.5));
    let near = game.level.entities_in(&*game.host, low, high)?;
    let mut living = near.into_iter().filter_map(|entity| {
        let living = game.host.living(entity)?;
        (Some(living) != own).then_some(entity)
    });
    living.next()
}

fn block_hit(game: &Game, pos: [i32; 3], id: &str, smelted: &[Stack]) -> BlockHit {
    let states = game.host.block_states();
    let state = game.level.block_state(&*game.host, pos);
    let hard = state.and_then(|state| states.destroy_speed(state));
    let resistance = state.and_then(|state| states.explosion_resistance(state));
    // What stands in for the original's block numbers: 0 is the block that is hit.
    let number = |stack: &Stack| {
        game.host.block_key(&stack.item)?;
        Some((i32::from(stack.item != id), 0))
    };
    BlockHit {
        block_id: 0,
        can_mine: hard.is_none_or(|hard| hard >= 0.0),
        resistance: resistance.unwrap_or(0.0),
        leaves: id.ends_with("_leaves"),
        notify: id == "minecraft:tnt",
        flammable: kit::burns(id),
        smelted: smelted.iter().map(number).collect(),
    }
}

/// The block a beam broke: what it drops (each with chance 0.9) or what became of it in the heat.
fn break_at(game: &mut Game, pos: [i32; 3], broken: &BlockBreak, smelted: &[Stack]) {
    let drops = if broken.drop_loot {
        game.block_drops(pos)
    } else {
        Vec::new()
    };
    game.set_block(
        pos,
        if broken.fire {
            "minecraft:fire"
        } else {
            "minecraft:air"
        },
    );
    if let Some(stack) = broken.place.and_then(|i| smelted.get(i)) {
        game.set_block(pos, &stack.item);
    }
    for drop in drops {
        if kit::roll(game, 10) < 9 {
            game.pop_resource(pos, drop);
        }
    }
    for stack in broken.spawn.iter().filter_map(|&i| smelted.get(i)) {
        game.pop_resource(pos, stack.clone());
    }
}

/// A firing mode's shot from the player's aim (all 25 beams of scatter).
fn fire(game: &mut Game, shot: Shot, sound: &'static str) {
    let Some([eye, _]) = game.sight() else {
        return;
    };
    let Some([yaw, pitch]) = game.look() else {
        return;
    };
    let aims: Vec<(f32, f32)> = if shot.scatter {
        laser::scatter_offsets()
            .into_iter()
            .map(|(dy, dp)| (yaw + dy, pitch + dp))
            .collect()
    } else {
        vec![(yaw, pitch)]
    };
    for (y, p) in aims {
        walk(game, eye, direction(y, p), Beam::new(shot));
    }
    kit::sound(game, eye.map(|c| c.floor() as i32), sound);
}

/// `#onItemUseFirst`: a horizontal shot at a block the eye is level with.
fn horizontal(game: &mut Game, stack: &ItemStack, pos: [i32; 3]) -> Option<InteractionResult> {
    if game.is_sneaking() || Mode::from_setting(setting_of(stack)) != Mode::Horizontal {
        return None;
    }
    let [eye, _] = game.sight()?;
    if !laser::horizontal_in_reach(eye[1], pos[1]) {
        game.native_chat(laser::STEEP_MESSAGE);
        return Some(InteractionResult::Success);
    }
    if !items::spend(game, laser::HORIZONTAL_EU) {
        return None;
    }
    let feet = game.feet()?;
    let [yaw, _] = game.look()?;
    let origin = [feet[0], f64::from(pos[1]) + 0.5, feet[2]];
    walk(
        game,
        origin,
        direction(yaw, 0.0),
        Beam::new(laser::horizontal_shot()),
    );
    kit::sound(game, pos, sound_of(Mode::Horizontal));
    Some(InteractionResult::Success)
}

/// The mining laser's right click: sneaking advances the mode, otherwise the mode's EU fires its shot.
fn laser_click(game: &mut Game, stack: &ItemStack) -> Option<InteractionResult> {
    let mode = Mode::from_setting(setting_of(stack));
    if game.is_sneaking() {
        let next = mode.next();
        items::change_held(game, |item| set_setting(item, next.setting()));
        game.native_chat(&format!("Laser Mode: {}", next.name()));
        return Some(InteractionResult::Success);
    }
    let shot = mode.shot()?;
    if !items::spend(game, mode.eu()) {
        return None;
    }
    fire(game, shot, sound_of(mode));
    Some(InteractionResult::Success)
}

/// The nano saber's right click: on switches off; off switches on with 16 EU in the charge.
fn saber_click(game: &mut Game, stack: &ItemStack) -> Option<InteractionResult> {
    let before = if items::flag(stack, ACTIVE) {
        Saber::On
    } else {
        Saber::Off
    };
    let after = before.right_click(kit::charge_of(stack));
    if after != before {
        let on = after == Saber::On;
        items::change_held(game, |item| items::set_flag(item, ACTIVE, on));
        if on {
            let pos = here(game);
            kit::sound(game, pos, "tools.nanosabre.nanosabre_powerup");
        }
    }
    Some(InteractionResult::Success)
}

/// The electric hoe tills dirt, or grass with air above, for 50 EU.
fn till(game: &mut Game, pos: [i32; 3]) -> Option<InteractionResult> {
    let ground = game.native_block(pos);
    let above = game.native_block([pos[0], pos[1] + 1, pos[2]]);
    let grass = ground == "minecraft:grass_block" && above == "minecraft:air";
    if !grass && ground != "minecraft:dirt" {
        return None;
    }
    if !items::spend(game, Tool::ElectricHoe.cost()) {
        return None;
    }
    game.set_block(pos, "minecraft:farmland");
    Some(InteractionResult::Success)
}

/// `IC2.valuableOres`: what an ore is worth to the OV scanner; an ore of another mod counts 1.
fn value_of(id: &str) -> i64 {
    let name = id.split(':').nth(1).unwrap_or(id);
    let name = name.strip_prefix("deepslate_").unwrap_or(name);
    match name {
        "diamond_ore" | "emerald_ore" | "ancient_debris" => 5,
        "iron_ore" | "uranium_ore" => 4,
        "gold_ore" | "redstone_ore" | "lapis_ore" => 3,
        "copper_ore" | "tin_ore" | "silver_ore" => 2,
        _ => i64::from(name.ends_with("_ore")),
    }
}

/// `ItemScanner#valueOfArea`: the layers from the player down to the world's floor.
fn scan(game: &mut Game, advanced: bool) -> Option<InteractionResult> {
    let cost = if advanced { OV_COST } else { OD_COST };
    if !items::spend(game, cost) {
        return None;
    }
    let [x, top, z] = here(game);
    let reach = if advanced { 4 } else { 2 };
    let (mut found, mut seen) = (0_i64, 0_i64);
    for y in game.native_world_height().0..=top {
        for dx in -reach..=reach {
            for dz in -reach..=reach {
                seen += 1;
                let value = value_of(&game.native_block([x + dx, y, z + dz]));
                found += if advanced { value } else { value.signum() };
            }
        }
    }
    let result = 1000 * found / seen.max(1);
    let what = if advanced { "Ore value" } else { "Ore density" };
    game.native_chat(&format!("SCAN RESULT: {what} in this area is {result}"));
    kit::sound(game, [x, top, z], "tools.od_scanner");
    Some(InteractionResult::Success)
}

/// The drills' dig calls, counted as the Java `soundTicker` is (one counter for the drills here).
static DRILL_CALLS: AtomicU32 = AtomicU32::new(0);

/// `ItemElectricToolDrill.getStrVsBlock`: every 4th call plays a drill sound on this client, one of
/// the two clips alternating (the Java picks one of four at random).
fn drill_sound(host: &mut dyn ClientHost) {
    let calls = DRILL_CALLS.fetch_add(1, Ordering::Relaxed) + 1;
    if ic2::gear::mining::drill_sound_due(calls) {
        let name = if (calls / 4).is_multiple_of(2) {
            "tools.drill.drill_soft"
        } else {
            "tools.drill.drill_hard"
        };
        host.play_local_sound(&kit::own_sound(name), 0);
    }
}

/// `Hooks::player_break_speed`: an electric tool that is out of charge digs like a hand, and the
/// saber faster while it is on. How fast a charged tool is, and on what, its item data says.
pub fn break_speed(host: HostSide, event: &mut PlayerBreakSpeedEvent) {
    let (id, held) = match host {
        HostSide::Server(host) => {
            let Some((id, held)) = held_by(&*host, host.entity(event.player)) else {
                return;
            };
            (id, held)
        }
        HostSide::Client(host) => {
            let Some((id, held)) = held_by(&*host, host.entity(event.player)) else {
                return;
            };
            if matches!(
                gear_of(&id),
                Some(Gear::Tool(Tool::MiningDrill | Tool::DiamondDrill))
            ) {
                drill_sound(host);
            }
            (id, held)
        }
    };
    match gear_of(&id) {
        Some(Gear::Tool(tool)) if kit::charge_of(&held) < tool.cost() => {
            event.new_speed = event.new_speed.min(1.0);
        }
        Some(Gear::Saber) if items::flag(&held, ACTIVE) => {
            event.new_speed = Saber::On.dig_speed();
        }
        _ => {}
    }
}

fn held_by(host: &dyn Host, entity: Option<EntityRef>) -> Option<(String, ItemStack)> {
    let living = host.living(entity?)?;
    let held = living.equipment(host, EquipmentSlot::MainHand)?;
    Some((held.item().id(host).to_string(), held))
}

/// `Hooks::break_block`: the EU of a block that is not as soft as grass; a short charge still lets
/// it go, as the Java does.
pub fn break_block(host: &mut dyn ServerHost, event: &BreakBlockEvent<'_>) {
    let Some((uuid, held)) = acting(host) else {
        return;
    };
    let hard = host.block_states().destroy_speed(event.state);
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(uuid, Some(&held));
    match gear_of(&game.item_id(held.item())) {
        Some(Gear::Tool(tool)) => {
            items::spend(&mut game, tool.break_cost(hard.unwrap_or(1.0)));
        }
        Some(Gear::Saber) if items::flag(&held, ACTIVE) => {
            drain(&mut game, combat::drain_eu(Saber::On.break_units()));
        }
        _ => {}
    }
}

/// `drainSaber`: a saber that cannot pay goes out.
fn drain(game: &mut Game, eu: i32) {
    if !items::spend(game, eu) {
        items::change_held(game, |item| items::set_flag(item, ACTIVE, false));
    }
}

/// The chainsaw idles in the hand of the player of this client, and stops when it leaves it.
pub fn saw(host: &mut dyn ClientHost) {
    let held = host.local_equipment(EquipmentSlot::MainHand);
    let held = held.is_some_and(|held| CHAINSAW.get() == Some(&held.item()));
    if kit::carried(host, held, "tools.chainsaw.chainsaw_idle") {
        host.play_local_sound(&kit::own_sound("tools.chainsaw.chainsaw_stop"), 0);
    }
}

/// `ItemNanoSaber`: what it costs to hold one that is on.
pub fn hold(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(slots) = player.inventory_slots(&*host) else {
        return;
    };
    // Every saber in the main inventory drains, held or not (`ItemNanoSaber#a`).
    let ticker = Game::new(host).map_or(0, |game| game.game_time().rem_euclid(64) as u32);
    for (slot, mut item) in slots {
        let id = item.item().id(&*host).to_string();
        if !matches!(gear_of(&id), Some(Gear::Saber)) || !items::flag(&item, ACTIVE) {
            continue;
        }
        let units = combat::hold_units(true, slot < 9, ticker);
        if units == 0 {
            continue;
        }
        let eu = combat::drain_eu(units);
        let left = kit::charge_of(&item) - eu;
        if left >= 0 {
            kit::set_charge(&mut item, left);
        } else {
            items::set_flag(&mut item, ACTIVE, false);
        }
        if let Err(error) = player.set_inventory_slot(host, slot, Some(item)) {
            log::error!("the saber was not changed: {error:?}");
        }
    }
}

/// `Hooks::living_incoming_damage`: 9 from a chainsaw with charge, 20 from a saber that is on and
/// 4 from one that is off.
pub fn strike(event: &mut LivingIncomingDamageEvent<'_>) {
    let (Some(weapon), true) = (
        event.weapon,
        event.source.damage_type.ends_with("player_attack"),
    ) else {
        return;
    };
    let is = |key: &OnceLock<ItemKey>| key.get() == Some(&weapon.item());
    let damage = if is(&SABER) {
        let on = items::flag(weapon, ACTIVE);
        if on { Saber::On } else { Saber::Off }.damage()
    } else if is(&CHAINSAW) && kit::charge_of(weapon) >= Tool::Chainsaw.cost() {
        CHAINSAW_DAMAGE
    } else {
        return;
    };
    event.container.set_new_damage(damage as f32);
}

#[mod_api::horizon_part]
impl ItemPart for Gear {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let done = match self {
            Gear::Laser => horizontal(&mut game, event.stack, event.pos),
            Gear::Tool(Tool::ElectricHoe) => till(&mut game, event.pos),
            _ => None,
        };
        done.and_then(|_| game.answer())
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() {
            return Some(InteractionResult::Success);
        }
        match self {
            Gear::Saber => saber_click(&mut game, event.stack),
            Gear::Laser => laser_click(&mut game, event.stack),
            Gear::Scanner { advanced } => scan(&mut game, *advanced),
            Gear::Tool(_) => None,
        }
    }

    /// `onEntityInteract`: the chainsaw shears a sheep or a mooshroom. As in the original it costs its
    /// charge even when there is nothing to shear.
    fn item_interact_mob(
        &self,
        host: HostSide<'_>,
        event: &mut ItemInteractMobEvent<'_>,
    ) -> Option<InteractionResult> {
        let shears = matches!(self, Gear::Tool(Tool::Chainsaw))
            && matches!(event.kind, "minecraft:sheep" | "minecraft:mooshroom");
        let HostSide::Server(host) = host else {
            return None;
        };
        if !shears {
            return None;
        }
        let entity = event.entity_ref(&*host)?;
        let (uuid, held) = acting(host)?;
        let mut game = Game::new(host)?.with_player(uuid, Some(&held));
        if !items::spend(&mut game, Tool::Chainsaw.cost()) {
            return None;
        }
        game.host.mob(entity)?.shear(game.host);
        Some(InteractionResult::SuccessServer)
    }

    /// What a hit costs. The saber also eats the charge of a player's nano or quantum suit.
    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        let Some((uuid, held)) = acting(host) else {
            return;
        };
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut game = game.with_player(uuid, Some(&held));
        match self {
            Gear::Tool(Tool::Chainsaw) => {
                items::spend(&mut game, Tool::Chainsaw.cost());
                let pos = here(&game);
                kit::sound(&mut game, pos, "tools.chainsaw.chainsaw_use_one");
            }
            Gear::Saber if items::flag(&held, ACTIVE) => {
                let pieces = game
                    .host
                    .entity(event.entity)
                    .map_or(0, |entity| cut_suit(&mut game, entity));
                drain(&mut game, combat::hit_drain_eu(pieces));
                let pos = here(&game);
                let swing = 1 + kit::roll(&mut game, 3);
                kit::sound(
                    &mut game,
                    pos,
                    &format!("tools.nanosabre.nanosabre_swing{swing}"),
                );
            }
            _ => {}
        }
    }
}

/// Takes charge from each electric armour piece of who is hit; a piece it empties is gone. The
/// number of pieces.
fn cut_suit(game: &mut Game, entity: EntityRef) -> u32 {
    const WORN: [EquipmentSlot; 4] = [
        EquipmentSlot::Head,
        EquipmentSlot::Chest,
        EquipmentSlot::Legs,
        EquipmentSlot::Feet,
    ];
    let Some(living) = game.host.living(entity) else {
        return 0;
    };
    let mut pieces = 0;
    for slot in WORN {
        let Some(mut worn) = living.equipment(&*game.host, slot) else {
            continue;
        };
        let id = game.item_id(worn.item());
        if combat::Piece::from_id(&id).is_none() {
            continue;
        }
        pieces += 1;
        let left = kit::charge_of(&worn) - combat::hit_piece_loss(id.contains("quantumsuit"));
        kit::set_charge(&mut worn, left.max(0));
        let new = (left > 0).then_some(worn);
        if let Err(error) = living.set_equipment(game.host, slot, new) {
            log::error!("a suit piece was not changed: {error:?}");
        }
    }
    pieces
}
