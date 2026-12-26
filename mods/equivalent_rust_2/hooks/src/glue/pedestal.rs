//! The dark matter pedestal: the one item on it does what the original does while the pedestal is on.
//! The switch (right click, the philosopher's essence, redstone), its cooldown and owner, the reset on a
//! new item, the drop of other items, and the effects of attraction, interdiction, watch of time,
//! volcanite, evertide, swiftwolf, soulstone, ignition, the harvest and the grab of items into a chest.

use super::armour;
use super::harvest::{self, Smoke};
use super::smite;
use super::{condenser, furnaces, kit, net, torch};
use ee2::item::Item;
use mod_api::*;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Entity, Game, Stack, machine};
use serde::{Deserialize, Serialize};

/// Ticks before the pedestal can switch again; the one-shot weathers wait longer.
const COOLDOWN: i32 = 20;
const LONG_COOLDOWN: i32 = 60;
/// Half the side of the box the attraction, the watch and the swiftwolf search, in blocks.
const ATTRACT: f64 = 10.0;
const WATCH: f64 = 10.0;
const STORM: f64 = 10.0;
/// Half the side of the box the interdiction scans: 9 blocks.
const SCAN: f64 = 4.5;
/// The reach of the grab of items into the chest beside the pedestal.
const GRAB: f64 = 1.25;
/// `6^4`: the squared distance, squared, that the attraction reaches.
const REACH_4: f64 = 1296.0;
/// `4^4 + 1`: the divisor of the sideways motion under the watch.
const SIDEWAYS: f64 = 257.0;
/// `1 + 0.002 * 17`: the divisor of a fall under the watch.
const FALL: f64 = 1.034;
/// Fire for 40 seconds, read as 20 ticks a second.
const FIRE_TICKS: i32 = 40 * 20;
const ON_FIRE: &str = "minecraft:on_fire";
/// The grimarch's counter: it starts here, and shoots in its last `GRIM_WINDOW + 1` ticks.
const GRIM_CYCLE: i32 = 40;
const GRIM_WINDOW: i32 = 4;
/// The grim arrow leaves this high above the pedestal, at this speed.
const GRIM_HEIGHT: f64 = 2.0;
const ARROW_SPEED: f64 = 1.5;

/// The pedestal items, by id.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Interdiction,
    Attraction,
    Evertide,
    Grimarch,
    Harvest,
    Zero,
    Ignition,
    Repair,
    Soulstone,
    Swiftwolf,
    Volcanite,
    Watch,
}

impl Kind {
    fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "equivalent_rust_2:interdiction_torch" => Self::Interdiction,
            "equivalent_rust_2:black_hole_band" => Self::Attraction,
            "equivalent_rust_2:evertide_amulet" => Self::Evertide,
            "equivalent_rust_2:archangels_smite" => Self::Grimarch,
            "equivalent_rust_2:harvest_goddess_band" => Self::Harvest,
            "equivalent_rust_2:zero_ring" => Self::Zero,
            "equivalent_rust_2:ring_of_ignition" => Self::Ignition,
            "equivalent_rust_2:talisman_of_repair" => Self::Repair,
            "equivalent_rust_2:soul_stone" => Self::Soulstone,
            "equivalent_rust_2:swiftwolfs_rending_gale" => Self::Swiftwolf,
            "equivalent_rust_2:volcanite_amulet" => Self::Volcanite,
            "equivalent_rust_2:watch_of_flowing_time" => Self::Watch,
            _ => return None,
        })
    }

    /// The weathers switch on for one go, and switch off when the cooldown ends.
    fn one_shot(self) -> bool {
        matches!(self, Self::Evertide | Self::Volcanite)
    }

    /// Grimarch never switches with redstone.
    fn by_redstone(self) -> bool {
        self != Self::Grimarch
    }
}

/// What the pedestal keeps: whether it is on, its cooldown, its owner, the item the state was made for,
/// and whether redstone was on last tick.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Pedestal {
    on: bool,
    cooldown: i32,
    owner: Option<u128>,
    held: Option<String>,
    powered: bool,
    /// The repair charm's call count, shared by its players.
    repair: i32,
    /// The grimarch's counter, and the entities it has shot in the current window.
    grim: i32,
    shot: Vec<u32>,
}

/// Switches the pedestal at `pos` on or off, as the philosopher's essence does. The game's player is its owner.
pub fn activate(game: &mut Game, pos: [i32; 3]) {
    let Some(held) = game.item_slot(pos, 0) else {
        return;
    };
    let id = kit::seen(game, &held).id().to_string();
    let Some(kind) = Kind::from_id(&id) else {
        return;
    };
    let mut state: Pedestal = net::load(game, pos);
    if state.held.as_deref() != Some(id.as_str()) {
        state = Pedestal {
            held: Some(id),
            ..Pedestal::default()
        };
    }
    if !toggle(&mut state, kind, game.player()) {
        return;
    }
    if state.on {
        start(game, kind);
    }
    net::store(game, pos, &state);
    kit::sound(game, pos.map(f64::from), "transmute", 0.6, 1.0);
}

/// The switch: flips the pedestal when its cooldown has ended, and starts the cooldown.
fn toggle(state: &mut Pedestal, kind: Kind, owner: Option<u128>) -> bool {
    if state.cooldown > 0 {
        return false;
    }
    state.on = !state.on;
    if state.on && kind == Kind::Grimarch {
        state.grim = GRIM_CYCLE;
    }
    state.cooldown = if kind.one_shot() {
        LONG_COOLDOWN
    } else {
        COOLDOWN
    };
    if owner.is_some() {
        state.owner = owner;
    }
    true
}

/// What switching on does once: the one-shot weathers (`doVolcanite`, `doEvertide`).
fn start(game: &mut Game, kind: Kind) {
    match kind {
        Kind::Volcanite => {
            game.level.set_weather(game.host, 1, 0, false, false);
        }
        Kind::Evertide => {
            let thundering = game.level.is_thundering(&*game.host).unwrap_or(false);
            game.level.set_weather(game.host, 0, 6000, true, thundering);
        }
        _ => {}
    }
}

/// One server tick: the switch from redstone, the item's effect while the pedestal is on, and what the
/// pedestal keeps.
fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut state = machine::load::<Pedestal>(&entity.nbt).unwrap_or_default();
    let mut slots = furnaces::load(game, entity);
    let held = slots
        .first()
        .and_then(Option::as_ref)
        .map(|item| item.id().to_string());
    if held != state.held {
        state = Pedestal {
            held: held.clone(),
            ..Pedestal::default()
        };
    }
    let kind = held.as_deref().and_then(Kind::from_id);
    let stray = if held.is_some() && kind.is_none() {
        slots.first_mut().and_then(Option::take)
    } else {
        None
    };
    state.cooldown = (state.cooldown - 1).max(0);
    if let Some(kind) = kind {
        if kind.one_shot() && state.on && state.cooldown == 0 {
            state.on = false;
        }
        let powered = game.native_neighbor_signal(pos) > 0;
        if powered
            && !state.powered
            && kind.by_redstone()
            && toggle(&mut state, kind, None)
            && state.on
        {
            start(game, kind);
        }
        state.powered = powered;
        if state.on {
            match kind {
                Kind::Repair => repair(game, pos, &mut state),
                Kind::Grimarch => grimarch(game, pos, &mut state),
                _ => effect(game, pos, kind),
            }
        }
    }
    if furnaces::store(game, entity, &slots) {
        if let Some(stray) = stray {
            drop_item(game, pos, &stray);
        }
        machine::store(&mut entity.nbt, &state);
    }
}

/// The effect of the item while the pedestal is on, each with its own radius.
fn effect(game: &mut Game, pos: [i32; 3], kind: Kind) {
    match kind {
        Kind::Interdiction => torch::push(game, pos, SCAN),
        Kind::Attraction => attract(game, pos),
        Kind::Watch => slow(game, pos),
        Kind::Swiftwolf => swiftwolf(game, pos),
        Kind::Soulstone => soulstone(game, pos),
        Kind::Ignition => ignite(game, pos),
        Kind::Harvest => {
            harvest::passive_around(game, pos, harvest::REACH, Smoke::Never);
            harvest::active_around(game, pos, harvest::REACH, Smoke::Never);
        }
        // Not ported yet: the zero ring has no effect in the original's tick either.
        Kind::Evertide | Kind::Grimarch | Kind::Repair | Kind::Volcanite | Kind::Zero => {}
    }
}

/// The repair charm: each player in range counts a call, and every third call mends their inventory one point.
fn repair(game: &mut Game, pos: [i32; 3], state: &mut Pedestal) {
    for entity in in_box(game, pos, ATTRACT) {
        if !is_player(game, entity) {
            continue;
        }
        let Some(uuid) = armour::player_of(entity.id()) else {
            continue;
        };
        if state.repair < 2 {
            state.repair += 1;
            continue;
        }
        state.repair = 0;
        let mut player = Game::at(&mut *game.host, game.level).with_player(uuid, None);
        mend(&mut player);
    }
}

/// One point off each damaged, damageable item of the player's inventory and armour, except charged items.
fn mend(game: &mut Game) {
    for slot in 0..=39 {
        let Some(mut stack) = game.slot(slot) else {
            continue;
        };
        if stack.damage < 1 || ee2::charge::max_charge(&stack.item) > 0 {
            continue;
        }
        let Some(engine) = game.engine(&stack) else {
            continue;
        };
        if !ItemResource::of(&engine).damageable(&*game.host) {
            continue;
        }
        stack.damage -= 1;
        game.set_slot(slot, Some(&stack));
    }
}

/// The grimarch: in the last window of its counter each mob in range is shot once per window, from above the pedestal.
fn grimarch(game: &mut Game, pos: [i32; 3], state: &mut Pedestal) {
    if let Some(owner) = state
        .owner
        .filter(|_| (0..=GRIM_WINDOW).contains(&state.grim))
    {
        for entity in in_box(game, pos, ATTRACT) {
            if is_mob(game, entity) && !state.shot.contains(&entity.id()) {
                state.shot.push(entity.id());
                shoot_at(game, pos, owner, entity);
            }
        }
    }
    if state.grim <= 0 {
        state.grim = GRIM_CYCLE;
        state.shot.clear();
    } else {
        state.grim -= 1;
    }
}

/// One grim arrow from above the pedestal at `target`, owned by the pedestal's player and steered like the smite's.
fn shoot_at(game: &mut Game, pos: [i32; 3], owner: u128, target: EntityRef) {
    let Some(to) = target.position(&*game.host) else {
        return;
    };
    let from = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + GRIM_HEIGHT,
        f64::from(pos[2]) + 0.5,
    ];
    let delta: [f64; 3] = std::array::from_fn(|i| to[i] - from[i]);
    let length = delta
        .iter()
        .map(|d| d * d)
        .sum::<f64>()
        .sqrt()
        .max(f64::EPSILON);
    let motion = delta.map(|d| d / length * ARROW_SPEED);
    smite::fire(game, owner, from, motion);
}

/// The attraction: the mobs and item entities within 6 blocks are pulled toward the pedestal.
fn attract(game: &mut Game, pos: [i32; 3]) {
    let to = pos.map(|c| f64::from(c) + 0.5);
    for entity in in_box(game, pos, ATTRACT) {
        let Some(at) = entity.position(&*game.host) else {
            continue;
        };
        let d2: f64 = (0..3).map(|i| (to[i] - at[i]).powi(2)).sum();
        if d2 * d2 > REACH_4 {
            continue;
        }
        let living = is_mob(game, entity);
        if !living && game.host.item_entity(entity).is_none() {
            continue;
        }
        let Some(v) = entity.velocity(&*game.host) else {
            continue;
        };
        let pull = ee2::condenser::pull(at, to).map(|p| p.clamp(-0.1, 0.1));
        let scale = if living { [1.4, 1.2, 1.4] } else { [1.2; 3] };
        entity.set_velocity(
            game.host,
            std::array::from_fn(|i| v[i] + pull[i] * scale[i]),
        );
    }
    grab(game, pos);
}

/// `GrabItems`: an item within 1.25 blocks of the pedestal goes into the chest beside it, as far as
/// the chest takes it. Only what went in leaves the item; the rest stays on the ground.
fn grab(game: &mut Game, pos: [i32; 3]) {
    let Some((chest, side)) = chest_beside(game, pos) else {
        return;
    };
    let to = pos.map(|c| f64::from(c) + 0.5);
    for entity in in_box(game, pos, GRAB) {
        let Some(at) = entity.position(&*game.host) else {
            continue;
        };
        let d2: f64 = (0..3).map(|i| (to[i] - at[i]).powi(2)).sum();
        if d2 > GRAB * GRAB {
            continue;
        }
        let Some(item) = game.host.item_entity(entity) else {
            continue;
        };
        let Some(engine) = item.stack(game.host) else {
            continue;
        };
        let offered = game.stack(&engine);
        let count = offered.count;
        let left = game
            .native_insert_item(chest, side, offered)
            .map_or(0, |rest| rest.count);
        if left == count {
            continue;
        }
        if left == 0 {
            entity.discard(game.host);
            continue;
        }
        if let Some(rest) = game.engine(&Stack {
            count: left,
            ..game.stack(&engine)
        }) {
            let _ = item.set_stack(game.host, rest);
        }
    }
}

/// The first chest beside the pedestal, in the original's order (up, down, +X, -X, +Z, -Z), and the
/// side it is reached from.
fn chest_beside(game: &Game, pos: [i32; 3]) -> Option<([i32; 3], Direction)> {
    [
        ([0, 1, 0], Direction::Up),
        ([0, -1, 0], Direction::Down),
        ([1, 0, 0], Direction::East),
        ([-1, 0, 0], Direction::West),
        ([0, 0, 1], Direction::South),
        ([0, 0, -1], Direction::North),
    ]
    .into_iter()
    .map(|(d, side)| ([pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]], side))
    .find(|(at, _)| {
        matches!(
            game.native_block(*at).as_str(),
            "minecraft:chest" | "minecraft:trapped_chest"
        )
    })
}

/// `slowEntities`: the entities in the box lose sideways speed to 1/257 and a fall to 1/1.034.
/// shortcut: the mod's own entities are left out by namespace, not by the original's list, upgrade with the list.
fn slow(game: &mut Game, pos: [i32; 3]) {
    for entity in in_box(game, pos, WATCH) {
        if !slowed(game, entity) {
            continue;
        }
        let Some([x, y, z]) = entity.velocity(&*game.host) else {
            continue;
        };
        let fall = if y < 0.0 { y / FALL } else { y };
        entity.set_velocity(game.host, [x / SIDEWAYS, fall, z / SIDEWAYS]);
    }
}

/// Swiftwolf's storm: a bolt now and then on the first column of the search, and a 1 in 60 chance for
/// each mob in the box to be struck. The bolts are more with thunder, and more with rain.
fn swiftwolf(game: &mut Game, pos: [i32; 3]) {
    let thundering = game.level.is_thundering(&*game.host).unwrap_or(false);
    let raining = game.level.is_raining(&*game.host).unwrap_or(false);
    let chance = 1000 / (if thundering { 2 } else { 1 } * if raining { 2 } else { 1 });
    let extra = match (thundering, raining) {
        (true, _) => Some(3),
        (false, true) => Some(2),
        (false, false) => None,
    };
    let struck = if kit::roll(game, chance) == 0 {
        column(game, pos)
    } else {
        None
    };
    if let Some(at) = struck {
        strike(game, at, extra);
    }
    for entity in in_box(game, pos, STORM) {
        if !is_mob(game, entity) || kit::roll(game, 60) != 0 {
            continue;
        }
        if let Some(at) = entity.position(&*game.host) {
            strike(game, at, extra);
        }
    }
}

/// The first column of the 11 x 11 search round the pedestal with a lightning target.
/// shortcut: the search walks x then z as written; the original crosses them, upgrade with its exact order.
fn column(game: &mut Game, pos: [i32; 3]) -> Option<[f64; 3]> {
    for dx in -5..=5 {
        for dz in -5..=5 {
            let at = [pos[0] + dx, pos[1], pos[2] + dz];
            if let Some(top) = game.level.lightning_target(game.host, at) {
                return Some(top.map(f64::from));
            }
        }
    }
    None
}

/// One bolt, then as many more as the loop draws, each pass drawing its bound again.
fn strike(game: &mut Game, at: [f64; 3], extra: Option<u32>) {
    game.level.strike_lightning(game.host, at, false);
    let Some(bound) = extra else {
        return;
    };
    let mut more = 0;
    while more < kit::roll(game, bound) {
        game.level.strike_lightning(game.host, at, false);
        more += 1;
    }
}

/// The soulstone: every 20 ticks each player in the box with less than full health gets one heart back.
fn soulstone(game: &mut Game, pos: [i32; 3]) {
    if game.game_time() % 20 != 0 {
        return;
    }
    for entity in in_box(game, pos, STORM) {
        if !is_player(game, entity) {
            continue;
        }
        let Some(living) = game.host.living(entity) else {
            continue;
        };
        let Some(health) = living.health(&*game.host) else {
            continue;
        };
        if health < 20.0 {
            living.set_health(game.host, health + 1.0);
            if let Some(at) = entity.position(&*game.host) {
                kit::sound(game, at, "heal", 0.8, 1.0);
            }
        }
    }
}

/// The ring of ignition's pedestal: each mob in the box has a 1 in 5 chance to burn for 3 and catch fire.
fn ignite(game: &mut Game, pos: [i32; 3]) {
    for entity in in_box(game, pos, STORM) {
        if !is_mob(game, entity) || kit::roll(game, 5) != 0 {
            continue;
        }
        let _ = entity.hurt(game.host, ON_FIRE, 3.0, None, None);
        let _ = entity.set_remaining_fire_ticks(game.host, FIRE_TICKS);
    }
}

/// Whether the watch slows the entity: item stacks and the mod's own entities are exempt.
fn slowed(game: &Game, entity: EntityRef) -> bool {
    let Some(kind) = entity.kind(&*game.host) else {
        return false;
    };
    let id = kind.id(&*game.host).to_string();
    id != "minecraft:item" && !id.starts_with("equivalent_rust_2:")
}

fn is_player(game: &Game, entity: EntityRef) -> bool {
    entity
        .kind(&*game.host)
        .is_some_and(|kind| kind.id(&*game.host) == "minecraft:player")
}

/// A living entity that is not a player.
fn is_mob(game: &Game, entity: EntityRef) -> bool {
    game.host.living(entity).is_some() && !is_player(game, entity)
}

/// The entities within `half` blocks of `pos` on each axis.
fn in_box(game: &Game, pos: [i32; 3], half: f64) -> Vec<EntityRef> {
    let centre = pos.map(f64::from);
    game.level
        .entities_in(
            &*game.host,
            centre.map(|c| c - half),
            centre.map(|c| c + half),
        )
        .unwrap_or_default()
}

/// Drops an item that is not a pedestal item, as the original does.
fn drop_item(game: &mut Game, pos: [i32; 3], item: &Item) {
    if let Some(engine) = kit::made(game, item) {
        let stack = game.stack(&engine);
        game.pop_resource(pos, stack);
    }
}

/// The pedestal's block: its facing, the right click and the sneak screen, and its block entity.
struct PedestalBlock;

#[mod_api::horizon_part]
impl BlockPart for PedestalBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        condenser::facing_player(level, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let (pos, uuid) = (event.click.pos, event.click.player);
        let mut game = Game::new(host)?.with_player(uuid, None);
        if game.is_sneaking() {
            let player = game.host.player(uuid)?;
            game.open_menu(pos, player);
        } else {
            activate(&mut game, pos);
        }
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PedestalBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        kit::ticked(host, event, tick);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        // the one slot at (80, 20) of the original's 175 x 135 gui; the player's inventory at (8, 54)
        Some(kit::screen([175.0, 135.0], &[[80.0, 20.0]], [8.0, 54.0]))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        Page::new(
            event.draw,
            event.origin,
            "equivalent_rust_2:gui/pedestal",
            [175.0, 135.0],
        );
    }
}

pub fn register(r: &mut dyn Registrar) {
    let name = "dark_matter_pedestal";
    let entity = r.block_entity_type(name).blocks(&[name]).build();
    if let Err(error) = r.block_entity_part(&entity, PedestalBlock) {
        log::error!("equivalent_rust_2:{name}: {error:?}");
    }
    let slot = [0usize];
    kit::container(r, name, 1, [slot.as_slice(); 3]);
}
