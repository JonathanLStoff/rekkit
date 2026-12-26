//! The dark and red matter tools on the engine: the charge bonus to digging, the extra blocks a
//! mode breaks, right click, air click and release actions, shearing, the modes, and no wear. The
//! rules are in `ee2::tools`; fuel is paid through `charged::consume_reagent`.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use ee2::tools::{self as rule, Job, Matter, Side};
use mod_api::*;
use rekkit_hooks::{Game, Stack};

use super::bags::drop_ball;
use super::catalyst::side_of;
use super::charged::{self, Held, Tool};
use super::kit;

const PREFIX: &str = "equivalent_rust_2:";
/// The damage type a player's hit carries; the original hits as the player.
const HIT: &str = "minecraft:player_attack";
const AIR: &str = "minecraft:air";
const BEDROCK: &str = "minecraft:bedrock";
/// A sheep's Color byte, by index: the colour of its wool.
const WOOLS: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];
/// The blocks a hoe tills, and the shears' blocks by id; leaves are matched by tag.
const TILLABLE: [&str; 2] = ["minecraft:dirt", "minecraft:grass_block"];
/// What a hoe's area pulls up before it tills: the plants of its one-block flowers, mushrooms, tall
/// grass and dead bush. Crops stay.
const WEEDS: [&str; 6] = [
    "minecraft:dandelion",
    "minecraft:poppy",
    "minecraft:brown_mushroom",
    "minecraft:red_mushroom",
    "minecraft:short_grass",
    "minecraft:dead_bush",
];
const SHEARED: [&str; 4] = [
    "minecraft:vine",
    "minecraft:cobweb",
    "minecraft:short_grass",
    "minecraft:dead_bush",
];
/// Every tool this module serves, by its name without the namespace.
const NAMES: [&str; 16] = [
    "dark_matter_pickaxe",
    "dark_matter_shovel",
    "dark_matter_axe",
    "dark_matter_hoe",
    "dark_matter_shears",
    "dark_matter_hammer",
    "dark_matter_sword",
    "red_matter_pickaxe",
    "red_matter_shovel",
    "red_matter_axe",
    "red_matter_hoe",
    "red_matter_shears",
    "red_matter_hammer",
    "red_matter_sword",
    "red_katar",
    "red_morning_star",
];

/// Set while an area breaks: a block it breaks starts no area of its own.
static IN_AREA: AtomicBool = AtomicBool::new(false);

/// The stacks the breaks of the area in progress would drop: they fall as one loot ball when it ends.
static LOOT: Mutex<Vec<ItemStack>> = Mutex::new(Vec::new());

/// Whether the engine rolled drops for the area's last break.
static ROLLED: AtomicBool = AtomicBool::new(false);

/// `Hooks::block_drops`: inside an area the breaks' drops go to its pile instead of falling. A
/// cancelled break, or a locked pile, leaves its drops loose.
pub fn block_drops(event: &mut BlockDropsEvent<'_>) {
    if !IN_AREA.load(Ordering::Relaxed) || event.cancelled {
        return;
    }
    let Ok(mut pile) = LOOT.lock() else {
        return;
    };
    ROLLED.store(true, Ordering::Relaxed);
    pile.extend(event.drops.drain(..).map(|drop| drop.stack));
}

/// The area's pile falls as one loot ball at `at`, or loose where the ball cannot take it.
/// shortcut: a pile left by an unwound area falls with the next area's ball, not at once: no tick hook drops it.
fn eject(game: &mut Game, at: [i32; 3]) {
    let taken = match LOOT.lock() {
        Ok(mut pile) => std::mem::take(&mut *pile),
        Err(_) => return,
    };
    let pile: Vec<_> = taken.iter().map(|s| Some(game.stack(s))).collect();
    drop_ball(game, at, pile);
}

/// The modes a player has, kept in memory per player as the original does (not saved).
#[derive(Clone, Copy, Default)]
struct Modes {
    tool: u8,
    hammer: bool,
    sword: bool,
}

static MODES: Mutex<Vec<(u128, Modes)>> = Mutex::new(Vec::new());

fn modes(player: u128) -> Modes {
    let all = MODES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    all.iter()
        .find(|(id, _)| *id == player)
        .map(|(_, modes)| *modes)
        .unwrap_or_default()
}

fn change_modes(player: u128, change: impl FnOnce(&mut Modes)) -> Modes {
    let mut all = MODES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let at = match all.iter().position(|(id, _)| *id == player) {
        Some(at) => at,
        None => {
            all.push((player, Modes::default()));
            all.len() - 1
        }
    };
    change(&mut all[at].1);
    all[at].1
}

pub fn register(r: &mut dyn Registrar) {
    for name in NAMES {
        let item = r.item_key(&format!("{PREFIX}{name}"));
        r.item_part(item, Wear);
    }
}

/// `Hooks::server_stopped`: the server's players are gone, so their modes go with them.
pub fn stopped() {
    MODES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clear();
}

/// The tool's matter and job, from a charged item's id.
fn job_of(id: &str) -> Option<(Matter, Job)> {
    rule::of(id.strip_prefix(PREFIX)?)
}

/// The held item of a server player, with its state.
fn acting(host: &mut dyn ServerHost) -> Option<(u128, ItemStack)> {
    let player = host.acting_player()?;
    let living = host.living(player.entity())?;
    let held = living.equipment(&*host, EquipmentSlot::MainHand)?;
    Some((player.uuid(), held))
}

const MATTER_SPEED: f32 = 1_200_000.0;

/// `Hooks::player_break_speed`: a charged tool digs faster, on the server and in the client's own
/// digging alike.
pub fn break_speed(mut host: HostSide, event: &mut PlayerBreakSpeedEvent) {
    let factor = match host.reborrow() {
        HostSide::Server(host) => {
            let Some(level) = Game::new(host).map(|game| game.level) else {
                return;
            };
            charge_speed(&*host, level, event)
        }
        HostSide::Client(host) => {
            let Some(level) = host.client_session().client_level() else {
                return;
            };
            charge_speed(&*host, level, event)
        }
    };
    match factor {
        Some(speed) if speed == MATTER_SPEED => event.new_speed = speed,
        factor => event.new_speed *= factor.unwrap_or(1.0),
    }
}

fn charge_speed(host: &dyn Host, level: LevelRef, event: &PlayerBreakSpeedEvent) -> Option<f32> {
    let living = host.living(host.entity(event.player)?)?;
    let held = living.equipment(host, EquipmentSlot::MainHand)?;
    let state = charged::state_on(host, &held)?;
    let (matter, job) = job_of(&state.id)?;
    let block = level.block(host, event.pos)?;
    // `getStrVsBlock`: only these pickaxes get through the pedestal and the blocks of matter.
    let id = block.id(host);
    let matter_block = match id.as_str().strip_prefix(PREFIX) {
        Some("dark_matter_block" | "dark_matter_pedestal") => true,
        Some("red_matter_block") => matter == Matter::Red,
        _ => false,
    };
    if job == Job::Pickaxe && matter_block {
        return Some(MATTER_SPEED);
    }
    let is = |tag| host.block_in_tag(block, tag) == Some(true);
    let made_of = if is("minecraft:mineable/pickaxe") {
        rule::Material::Rock
    } else if is("minecraft:mineable/axe") {
        rule::Material::Wood
    } else if is("minecraft:mineable/shovel") {
        rule::Material::Earth
    } else {
        rule::Material::Other
    };
    Some(rule::charge_speed(matter, job, state.state.charge, made_of))
}

/// `Hooks::living_incoming_damage`: the shears do 1 to a sheep or a mooshroom, not their weapon damage.
pub fn strike(event: &mut LivingIncomingDamageEvent<'_>) {
    let shears = ["dark_matter_shears", "red_matter_shears"];
    let held = event.weapon.map(|weapon| weapon.item());
    if matches!(event.kind, "minecraft:sheep" | "minecraft:mooshroom")
        && event.source.damage_type == HIT
        && held.is_some()
        && shears
            .iter()
            .any(|id| rekkit_hooks::game::known_key(&format!("equivalent_rust_2:{id}")) == held)
    {
        event.container.set_new_damage(1.0);
    }
}

/// `Hooks::break_block`: a pickaxe, spade, hammer or mace in a mode breaks the blocks around the
/// one a player broke by hand, as its mode says.
pub fn broke(host: &mut dyn ServerHost, event: &BreakBlockEvent<'_>) {
    if IN_AREA.load(Ordering::Relaxed) {
        return;
    }
    let Some((uuid, held)) = acting(host) else {
        return;
    };
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(uuid, Some(&held));
    let Some(state) = charged::state_of(&game, &held) else {
        return;
    };
    let Some((_, job)) = job_of(&state.id) else {
        return;
    };
    let m = modes(uuid);
    let Some([yaw, pitch]) = game.look() else {
        return;
    };
    let (look, heading) = (Side::of_look(yaw, pitch), Side::of_look(yaw, 0.0));
    let offsets: Vec<[i32; 3]> = match job {
        Job::Pickaxe | Job::Shovel | Job::Mace if m.tool != 0 => {
            rule::mode_neighbours(m.tool, look, heading).to_vec()
        }
        Job::Hammer | Job::Mace if m.hammer => rule::mega_plane(look),
        _ => return,
    };
    if guarded(|| {
        for d in offsets {
            let pos = add(event.pos, d);
            if can_break(&game, pos, job) {
                break_at(&mut game, pos);
            }
        }
    })
    .is_some()
    {
        eject(&mut game, event.pos);
    }
}

/// The shovel, pickaxe and hammer's own blocks, by their mining tags.
fn can_break(game: &Game, pos: [i32; 3], job: Job) -> bool {
    match job {
        Job::Shovel => tagged(game, pos, "minecraft:mineable/shovel"),
        Job::Mace => {
            tagged(game, pos, "minecraft:mineable/pickaxe")
                || tagged(game, pos, "minecraft:mineable/shovel")
        }
        _ => tagged(game, pos, "minecraft:mineable/pickaxe"),
    }
}

/// The item part of every tool: its right click, air click, shearing of a mob and its wear.
pub struct Wear;

#[mod_api::horizon_part]
impl ItemPart for Wear {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        // The original has no off hand, and the state goes back to the main one.
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let mut held = charged::state_of(&game, event.stack)?;
        let (_, job) = job_of(&held.id)?;
        let acted = click_block(
            &mut game,
            &mut held,
            job,
            event.pos,
            side_of(event.face) as u8,
        );
        write_held(&mut game, event.stack, &held);
        if acted {
            return game.answer();
        }
        Some(result(acted))
    }

    /// The air click: an axe, hoe or shears does its area at the player's feet.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        // The original has no off hand, and the state goes back to the main one.
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() {
            return Some(InteractionResult::Success);
        }
        let mut held = charged::state_of(&game, event.stack)?;
        let (_, job) = job_of(&held.id)?;
        if !matches!(job, Job::Axe | Job::Hoe | Job::Shears) {
            return None;
        }
        let c = i32::from(held.state.charge);
        let origin = block_at(game.feet()?);
        let fuel = &mut held.state.fuel_remaining;
        let acted = c >= 1
            && guarded(|| {
                area_at_player(&mut game, fuel, job, origin, c);
                flash(&mut game);
            })
            .is_some();
        if acted {
            eject(&mut game, origin);
        }
        write_held(&mut game, event.stack, &held);
        Some(result(acted))
    }

    /// Shears and the katar hit a sheep or mooshroom: the shearing of `doShear`.
    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        let Some((uuid, held)) = acting(host) else {
            return;
        };
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut game = game.with_player(uuid, Some(&held));
        let Some(mut state) = charged::state_of(&game, &held) else {
            return;
        };
        let Some((_, job)) = job_of(&state.id) else {
            return;
        };
        if !matches!(job, Job::Shears | Job::Katar) {
            return;
        }
        let charge = u32::from(state.state.charge);
        let class = state.id.strip_prefix(PREFIX).unwrap_or_default().to_owned();
        let fuel = &mut state.state.fuel_remaining;
        if guarded(|| shear_mob(&mut game, fuel, charge, &class, event.entity, event.kind))
            .is_some_and(|sheared| sheared)
        {
            flash(&mut game);
        }
        write_held(&mut game, &held, &state);
    }

    fn damage_item(&self, _host: &mut dyn ServerHost, event: &mut DamageItemEvent<'_>) -> Flow {
        event.amount = 0;
        Flow::Cancel
    }
}

/// The result of a click: a success when something happened, else a fail that keeps vanilla out.
fn result(acted: bool) -> InteractionResult {
    if acted {
        InteractionResult::Success
    } else {
        InteractionResult::Fail
    }
}

/// Writes the held state into the stack in the player's hand, with its bar.
fn write_held(game: &mut Game, stack: &ItemStack, held: &Held) {
    let mut out = stack.clone();
    charged::save(game, &mut out, held);
    let shown = game.stack(&out);
    game.set_held(&shown);
}

/// The tool a charged item id stands for, for the charged module's key presses.
pub struct Mining {
    pub matter: Matter,
    pub job: Job,
}

impl Tool for Mining {
    fn release(&self, game: &mut Game, held: &mut Held) {
        release(game, held, self.matter, self.job);
    }

    fn extra(&self, game: &mut Game, _held: &mut Held) {
        extra(game, self.matter, self.job);
    }

    /// Every dark and red tool leaves the toggle key empty.
    fn toggle(&self, _game: &mut Game, _held: &mut Held) {}
}

/// The alternate key: the modes of the tool's job, with their chat line.
fn extra(game: &mut Game, matter: Matter, job: Job) {
    let Some(uuid) = game.player else {
        return;
    };
    let line = match job {
        Job::Pickaxe | Job::Shovel => {
            let m = change_modes(uuid, |m| m.tool = rule::next_tool_mode(m.tool));
            rule::tool_mode_line(m.tool)
        }
        Job::Hammer => {
            let m = change_modes(uuid, |m| m.hammer = !m.hammer);
            rule::hammer_mode_line(m.hammer)
        }
        Job::Sword if matter == Matter::Red => {
            let m = change_modes(uuid, |m| m.sword = !m.sword);
            rule::sword_mode_line(m.sword)
        }
        Job::Katar => {
            let m = change_modes(uuid, |m| m.sword = !m.sword);
            rule::sword_mode_line(m.sword)
        }
        Job::Mace => {
            let now = modes(uuid);
            if now.tool == 0 && now.hammer {
                change_modes(uuid, |m| m.hammer = false);
                let m = change_modes(uuid, |m| m.tool = rule::next_tool_mode(m.tool));
                rule::tool_mode_line(m.tool)
            } else if now.tool == 0 {
                let m = change_modes(uuid, |m| m.hammer = true);
                rule::hammer_mode_line(m.hammer)
            } else {
                let m = change_modes(uuid, |m| m.tool = rule::next_tool_mode(m.tool));
                rule::tool_mode_line(m.tool)
            }
        }
        _ => return,
    };
    game.native_chat(line);
}

/// The release key. The dark axe fells here, the red axe's release is empty (it fells on the air
/// and block clicks); the veins and the sword's area are the same for both matters.
fn release(game: &mut Game, held: &mut Held, matter: Matter, job: Job) {
    let c = i32::from(held.state.charge);
    if c < 1 {
        return;
    }
    let Some(feet) = game.feet() else {
        return;
    };
    let origin = block_at(feet);
    let fuel = &mut held.state.fuel_remaining;
    if guarded(|| match (job, matter) {
        (Job::Pickaxe, _) => {
            for d in rule::cube(2) {
                let pos = add(origin, d);
                if tagged(game, pos, "c:ores") {
                    vein(game, pos, &rule::neighbours26(), None);
                }
            }
            flash(game);
        }
        (Job::Axe, Matter::Red) => {}
        (Job::Axe | Job::Hoe | Job::Shears, _) => {
            area_at_player(game, fuel, job, origin, c);
            flash(game);
        }
        (Job::Sword | Job::Katar, _) => sword_area(game, fuel, matter, job, c),
        _ => {}
    })
    .is_some()
    {
        eject(game, origin);
    }
}

/// The area of an axe, hoe or shears around the player's feet (`doBreak`).
fn area_at_player(game: &mut Game, fuel: &mut i32, job: Job, origin: [i32; 3], c: i32) {
    match job {
        Job::Axe => fell(game, fuel, origin, c),
        Job::Hoe => till_area(game, fuel, add(origin, [0, -2, 0]), c),
        Job::Shears => shear_area(game, fuel, origin, c + 2),
        _ => {}
    }
}

/// The area of a sword or katar's release: pays a level of 16 fuel per charge (as far as it can),
/// then hits the living things in a box around the player that its mode allows.
fn sword_area(game: &mut Game, fuel: &mut i32, matter: Matter, job: Job, c: i32) {
    let mut paid = 0u8;
    for _ in 0..c {
        while *fuel < rule::LEVEL_FUEL && charged::consume_reagent(game, fuel) {}
        if *fuel < rule::LEVEL_FUEL {
            break;
        }
        *fuel -= rule::LEVEL_FUEL;
        paid += 1;
    }
    let levels = if i32::from(paid) == c { paid + 1 } else { paid };
    if levels < 1 {
        return;
    }
    let Some(feet) = game.feet() else {
        return;
    };
    let Some(uuid) = game.player else {
        return;
    };
    let Some(player) = game.level.entity_by_uuid(&*game.host, EntityUuid(uuid)) else {
        return;
    };
    let Some(amount) = u8::try_from(c)
        .ok()
        .and_then(|c| rule::area_damage(matter, job, c))
    else {
        return;
    };
    let reach = rule::sword_radius(levels);
    let min = feet.map(|v| v - reach);
    let max = feet.map(|v| v + reach);
    let all = modes(uuid).sword;
    let Some(found) = game.level.entities_in(game.host, min, max) else {
        return;
    };
    for entity in found {
        let is_player = entity == player;
        let monster = entity.classification(game.host) == Some(MobCategory::Monster);
        if game.host.living(entity).is_none() || !rule::sword_hits(all, is_player, monster) {
            continue;
        }
        let _ = entity.hurt(game.host, HIT, amount, Some(player), Some(player));
    }
    flash(game);
}

/// `doShear` on a sheep or mooshroom, as the shears' own class does it (`ItemDarkShears`,
/// `ItemRedShears`, `ItemRedKatar`). A sheared sheep does nothing. Above charge 0 each shear takes
/// 10 fuel, refilled from the player, and no shear at all means no shearing. Returns whether the mob
/// was sheared.
/// shortcut: a mooshroom's cow and clone keep no age or rotation, and charge 0 on a mooshroom uses
/// the vanilla shear (cow and five mushrooms at its place).
fn shear_mob(
    game: &mut Game,
    fuel: &mut i32,
    charge: u32,
    class: &str,
    id: u32,
    kind: &str,
) -> bool {
    let sheep = kind == "minecraft:sheep";
    if !sheep && kind != "minecraft:mooshroom" {
        return false;
    }
    let Some(entity) = game.host.entity(id) else {
        return false;
    };
    if sheep
        && entity
            .nbt(game.host)
            .is_some_and(|nbt| nbt.get(&"Sheared".into()) == Some(&Tag::Byte(1)))
    {
        return false;
    }
    let (Some(feet), Some(at)) = (game.feet(), entity.position(&*game.host)) else {
        return false;
    };
    let (per, div) = rule::shear_class(class);
    let mut shears = 0;
    if charge > 0 {
        refill_shears(game, fuel);
        while shears < charge && *fuel >= rule::SHEAR_FUEL {
            *fuel -= rule::SHEAR_FUEL;
            shears += 1;
            refill_shears(game, fuel);
        }
        if shears == 0 {
            return false;
        }
    }
    let clone = shears > 0 && kit::roll(game, 100) < rule::clone_chance(per, shears);
    if !sheep {
        if shears == 0 {
            return game
                .host
                .mob(entity)
                .is_some_and(|mob| mob.shear(game.host));
        }
        let spot = if clone {
            clone_spot(game, at, feet)
        } else {
            None
        };
        if let Some(spot) = spot {
            spawn(game, "minecraft:mooshroom", spot, Compound::default());
        }
        spawn(game, "minecraft:cow", at, Compound::default());
        entity.discard(game.host);
        return true;
    }
    let color = entity
        .nbt(game.host)
        .and_then(|nbt| match nbt.get(&"Color".into()) {
            Some(Tag::Byte(color)) => Some(*color),
            _ => None,
        })
        .unwrap_or(0);
    let spot = if clone {
        clone_spot(game, at, feet)
    } else {
        None
    };
    if let Some(spot) = spot {
        let mut nbt = Compound::default();
        nbt.insert("Color".into(), Tag::Byte(color));
        spawn(game, "minecraft:sheep", spot, nbt);
    }
    let mut sheared = Compound::default();
    sheared.insert("Sheared".into(), Tag::Byte(1));
    let _ = entity.merge_nbt(game.host, sheared);
    let count = rule::wool_count(kit::roll(game, 2), charge, div);
    let wool = Stack {
        item: format!("minecraft:{}_wool", WOOLS[color.rem_euclid(16) as usize]),
        count,
        damage: 0,
        extra: None,
    };
    let block = feet.map(|c| c.floor() as i32);
    game.pop_resource(block, wool);
    true
}

/// Where a clone appears: the mob's x and z mirrored to the player's side, then the first air block
/// above a solid one within 5 blocks of the mob's height (`doShear`'s search).
fn clone_spot(game: &Game, at: [f64; 3], feet: [f64; 3]) -> Option<[f64; 3]> {
    let x = (at[0] - feet[0]).abs() + at[0];
    let z = (at[2] - feet[2]).abs() + at[2];
    let (bx, bz, by) = (x as i32, z as i32, at[1] as i32);
    (-5..=5).find_map(|dy| {
        let solid = game.native_block([bx, by + dy, bz]) != AIR;
        (solid && game.native_block([bx, by + dy + 1, bz]) == AIR).then_some([
            x,
            at[1] + f64::from(dy) + 1.0,
            z,
        ])
    })
}

fn spawn(game: &mut Game, kind: &str, at: [f64; 3], nbt: Compound) {
    let dimension = game.host.dimension();
    game.host.summon(dimension, kind, at, nbt);
}

/// The refill of a shear: up to three ConsumeReagent calls while the fuel is under a shear's 10.
fn refill_shears(game: &mut Game, fuel: &mut i32) {
    for _ in 0..3 {
        if *fuel >= rule::SHEAR_FUEL {
            break;
        }
        charged::consume_reagent(game, fuel);
    }
}

/// Right click on a block, as the tool's job does it. False when nothing happened. The katar and
/// the morning star pick the job from the block they hit.
fn click_block(game: &mut Game, held: &mut Held, job: Job, pos: [i32; 3], face: u8) -> bool {
    let job = match job {
        Job::Katar => match katar_job(game, pos) {
            Some(job) => job,
            None => return false,
        },
        Job::Mace => match mace_job(game, pos) {
            Some(job) => job,
            None => return false,
        },
        other => other,
    };
    let c = i32::from(held.state.charge);
    let fuel = &mut held.state.fuel_remaining;
    let acted = guarded(|| match job {
        Job::Pickaxe if c >= 1 && game.native_block(pos) == BEDROCK => {
            game.native_chat("Nice try. You can't break bedrock.");
            false
        }
        Job::Pickaxe if c >= 1 && tagged(game, pos, "c:ores") => {
            vein(game, pos, &rule::neighbours26(), None);
            true
        }
        Job::Shovel if c >= 1 && game.native_block(pos) == "minecraft:gravel" => {
            vein(game, pos, &rule::cube(1), Some(fuel));
            true
        }
        Job::Shovel if c >= 1 => {
            for d in rule::spade_square(c, face) {
                if can_break(game, add(pos, d), job) && fuel_for(game, fuel, 0) {
                    break_at(game, add(pos, d));
                }
            }
            true
        }
        Job::Axe if c >= 1 => {
            fell(game, fuel, pos, c);
            true
        }
        Job::Hoe if c >= 1 => {
            let on_plant = WEEDS.contains(&game.native_block(pos).as_str());
            till_area(game, fuel, add(pos, [0, -i32::from(on_plant), 0]), c);
            true
        }
        Job::Hoe => till_one(game, pos),
        Job::Shears if c >= 1 => {
            shear_area(game, fuel, pos, c + 2);
            true
        }
        Job::Hammer if c >= 1 => {
            for d in rule::hammer_box(c, face) {
                let at = add(pos, d);
                if can_break(game, at, job) && fuel_for(game, fuel, rule::BLOCK_FUEL) {
                    break_at(game, at);
                }
            }
            true
        }
        _ => false,
    });
    if acted.is_some() {
        eject(game, pos);
    }
    flash(game);
    acted.unwrap_or(false)
}

/// The job a katar's right click does on a block: shears on leaves and plants, the hoe on earth
/// with air above, the axe on logs.
fn katar_job(game: &Game, pos: [i32; 3]) -> Option<Job> {
    let block = game.native_block(pos);
    if tagged(game, pos, "minecraft:leaves") || SHEARED.contains(&block.as_str()) {
        Some(Job::Shears)
    } else if till_here(game, pos) {
        Some(Job::Hoe)
    } else if tagged(game, pos, "minecraft:logs") {
        Some(Job::Axe)
    } else {
        None
    }
}

/// The job a morning star's right click does on a block: the pickaxe on ore, the hammer on rock
/// (a pickaxe-mined block that is not ore), the shovel on earth.
fn mace_job(game: &Game, pos: [i32; 3]) -> Option<Job> {
    if tagged(game, pos, "c:ores") {
        Some(Job::Pickaxe)
    } else if tagged(game, pos, "minecraft:mineable/pickaxe") {
        Some(Job::Hammer)
    } else if tagged(game, pos, "minecraft:mineable/shovel") {
        Some(Job::Shovel)
    } else {
        None
    }
}

/// A vein: the block at `origin` and every block of its id reached through `around`, up to
/// the vein limit. A fuel is paid per block, and the vein stops when it runs out.
fn vein(game: &mut Game, origin: [i32; 3], around: &[[i32; 3]], mut fuel: Option<&mut i32>) {
    let id = game.native_block(origin);
    let mut todo = vec![origin];
    let mut done = 0;
    while let Some(pos) = todo.pop() {
        if done >= rule::VEIN_LIMIT || game.native_block(pos) != id {
            continue;
        }
        if let Some(fuel) = fuel.as_deref_mut()
            && !fuel_for(game, fuel, rule::BLOCK_FUEL)
        {
            break;
        }
        if break_at(game, pos) {
            done += 1;
            todo.extend(around.iter().map(|d| add(pos, *d)));
        }
    }
}

/// Felling: the tree area from `origin`; leaves are free, a log or other wood costs a fuel.
fn fell(game: &mut Game, fuel: &mut i32, origin: [i32; 3], c: i32) {
    for d in rule::tree_box(c) {
        let pos = add(origin, d);
        let leaf = tagged(game, pos, "minecraft:leaves");
        if !leaf && !tagged(game, pos, "minecraft:logs") {
            continue;
        }
        if fuel_for(game, fuel, if leaf { 0 } else { rule::BLOCK_FUEL }) {
            break_at(game, pos);
        }
    }
}

/// Tilling: the area of a hoe. A grown crop above a block is harvested and its column is not
/// tilled; else each dirt or grass block with air above turns to farmland, for a fuel.
fn till_area(game: &mut Game, fuel: &mut i32, origin: [i32; 3], c: i32) {
    for d in rule::hoe_area(c) {
        let pos = add(origin, d);
        let above = add(pos, [0, 1, 0]);
        if WEEDS.contains(&game.native_block(above).as_str()) {
            break_at(game, above);
        }
        if till_here(game, pos) && fuel_for(game, fuel, rule::BLOCK_FUEL) {
            game.set_block(pos, "minecraft:farmland");
        }
    }
}

/// A hoe with no charge: the vanilla till of one block.
fn till_one(game: &mut Game, pos: [i32; 3]) -> bool {
    if !till_here(game, pos) {
        return false;
    }
    game.set_block(pos, "minecraft:farmland");
    true
}

/// Whether the block at `pos` tills: dirt or grass with air above it.
fn till_here(game: &Game, pos: [i32; 3]) -> bool {
    TILLABLE.contains(&game.native_block(pos).as_str())
        && game.native_block(add(pos, [0, 1, 0])) == AIR
}

/// Shearing: every leaf, vine, cobweb and grass in a cube of `radius` around `origin`.
fn shear_area(game: &mut Game, fuel: &mut i32, origin: [i32; 3], radius: i32) {
    for d in rule::cube(radius) {
        let pos = add(origin, d);
        let block = game.native_block(pos);
        if !tagged(game, pos, "minecraft:leaves") && !SHEARED.contains(&block.as_str()) {
            continue;
        }
        if fuel_for(game, fuel, rule::BLOCK_FUEL) {
            break_at(game, pos);
        }
    }
}

/// Breaks `pos` as the player's own digging does (`player_destroy_block`): the server's spawn
/// protection, the other mods' break events and their refusals all apply. The engine rolls the
/// drops with the item in the hand, and during a right click it holds that as empty: a block that
/// needs a tool then rolls none, so they are rolled here with the tool itself. False when the
/// break was refused or nothing broke.
fn break_at(game: &mut Game, pos: [i32; 3]) -> bool {
    let Some(player) = game.player.and_then(|uuid| game.host.player(uuid)) else {
        return false;
    };
    let drops = match game.held().cloned() {
        Some(tool) => game.block_drops_with(pos, &tool),
        None => Vec::new(),
    };
    ROLLED.store(false, Ordering::Relaxed);
    let broke = player.destroy_block(game.host, pos, false);
    if broke
        && !ROLLED.load(Ordering::Relaxed)
        && let Ok(mut pile) = LOOT.lock()
    {
        pile.extend(drops.iter().filter_map(|drop| game.engine(drop)));
    }
    broke
}

/// Pays one block's fuel the way the original does: a refill when below 1, then `cost` taken
/// from it. False when there is no fuel left to act with.
fn fuel_for(game: &mut Game, fuel: &mut i32, cost: i32) -> bool {
    if *fuel < 1 {
        charged::consume_reagent(game, fuel);
    }
    if *fuel < 1 {
        return false;
    }
    *fuel -= cost;
    true
}

/// Clears the area guard when its holder ends, also when an area unwinds from a panic.
struct AreaGuard;

impl Drop for AreaGuard {
    fn drop(&mut self) {
        IN_AREA.store(false, Ordering::Relaxed);
    }
}

/// Runs `run` with the area guard on; None when an area is already breaking.
fn guarded<T>(run: impl FnOnce() -> T) -> Option<T> {
    if IN_AREA.swap(true, Ordering::Relaxed) {
        return None;
    }
    let _reset = AreaGuard;
    Some(run())
}

/// Whether the block at `pos` has the mining tag `tag`.
fn tagged(game: &Game, pos: [i32; 3], tag: &str) -> bool {
    let id = game.native_block(pos);
    let Some(key) = game.host.block_key(&id) else {
        return false;
    };
    game.host.block_in_tag(key, tag) == Some(true)
}

/// The block position a feet position stands in.
fn block_at(feet: [f64; 3]) -> [i32; 3] {
    // shortcut: the position is far inside i32 range, so the truncation is the floor.
    feet.map(|v| v.floor() as i32)
}

fn add(a: [i32; 3], d: [i32; 3]) -> [i32; 3] {
    [a[0] + d[0], a[1] + d[1], a[2] + d[2]]
}

fn flash(game: &mut Game) {
    if let Some(at) = game.feet() {
        kit::sound(game, at, "flash", 0.8, 1.5);
    }
}
