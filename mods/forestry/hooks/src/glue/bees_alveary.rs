//! The alveary on the engine. Every block has a block entity; the centre one runs the whole.

use super::bees::{self, Nest, bee_item, bee_of};
use super::bees_world::{self, Around};
use super::machines::{PipeRules, pipe_items};
use super::{bees_book, bees_hives};
use super::{engine_stack, held};
use fo::bees::alveary::{self, Change, ENTRANCE, Hygro, PLAIN, Part, Site, Swarmer, TANK};
use fo::bees::housing::{DRONE, Housing, Kind, PRODUCTS, QUEEN};
use fo::bees::{Bee, Caste};
use fo::genetics::climate;
use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_core::util::XorShift64;
use rekkit_hooks::game::{self, Other};
use rekkit_hooks::page::Page;
use rekkit_hooks::power::{MJ, MjReceiver, MjStore};
use rekkit_hooks::rf::{RF, RfReceiver, RfStore};
use rekkit_hooks::{Entity, Game, Stack, machine};
use std::collections::BTreeSet;
use std::sync::Mutex;

const FORMED: &str = "formed";
const CHANGE: &str = "change";
const ENERGY: &str = "energy";
const HEATING: &str = "heating";
const SIEVE: &str = "sieve";
/// RF in a Minecraft Joule.
const RF_PER_MJ: f64 = 10.0;
const WIDTH: f32 = 176.0;

/// Blocks whose neighbour changed; they look round themselves in their next tick.
static STALE: Mutex<BTreeSet<[i32; 3]>> = Mutex::new(BTreeSet::new());
/// Blocks near a changed one, that look round themselves too.
static NEAR: Mutex<BTreeSet<[i32; 3]>> = Mutex::new(BTreeSet::new());

pub fn register(r: &mut dyn Registrar) {
    for part in Part::ALL {
        let name = part.name();
        let id = format!("forestry:{name}");
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, AlvearyBlock(part)) {
            log::error!("{id}: {error:?}");
        }
        let block = r.block_key(&id);
        let slots = part.slots();
        if slots > 0 {
            let (inputs, outputs) = match part {
                Part::Plain => (vec![QUEEN, DRONE], PRODUCTS.collect()),
                Part::Sieve => (vec![4], (0..4).collect()),
                Part::Hygroregulator => (vec![0], vec![0]),
                _ => ((0..slots).collect(), Vec::new()),
            };
            r.block_container(
                &block,
                ModContainer {
                    slots,
                    menu: Some(id.as_str().into()),
                    inputs,
                    outputs,
                    faces: std::array::from_fn(|_| (0..slots).collect()),
                },
            );
            r.menu_part(&id, AlvearySlots(part));
        }
        if slots > 0 || part == Part::Entrance {
            r.block_entity_capability_before_game(&ITEMS, &entity, move |host, at| {
                doors(part, host, at)
            });
        }
        if part == Part::Hygroregulator {
            let mut tanks = ModFluidTanks::default();
            tanks.tanks = vec![TANK as i32];
            tanks.inputs = vec![0];
            tanks.outputs = vec![0];
            tanks.faces = std::array::from_fn(|_| vec![0]);
            tanks.filters = vec![alveary::fluids().map(String::from).collect()];
            r.block_fluids(&block, tanks);
        }
        if part.climatiser().is_some() {
            r.block_entity_capability(&MJ, &entity, |_, at| Some(Box::new(Power(at))));
            r.block_entity_capability(&RF, &entity, |_, at| Some(Box::new(Power(at))));
        }
    }
}

/// The blocks of the cube round `middle`.
fn cube([x, y, z]: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    (-1..=1).flat_map(move |dx| {
        (-1..=1).flat_map(move |dy| (-1..=1).map(move |dz| [x + dx, y + dy, z + dz]))
    })
}

/// Whether all that an alveary at or next to `pos` reads is loaded.
fn loaded(game: &Game, [x, y, z]: [i32; 3]) -> bool {
    let corners = [[-3, -3], [-3, 3], [3, -3], [3, 3]];
    corners
        .iter()
        .all(|[dx, dz]| game.is_loaded([x + dx, y, z + dz]))
}

fn number(nbt: &Compound, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(number)) => *number,
        _ => 0,
    }
}

/// The controller of the formed alveary that holds the block at `pos`.
fn controller(game: &mut Game, pos: [i32; 3]) -> Option<[i32; 3]> {
    if !loaded(game, pos) {
        return None;
    }
    cube(pos).find(|&at| {
        game.native_block(at) == PLAIN
            && game.native_with_mod_block_entity(at, |other| number(&other.nbt, FORMED)) == Some(1)
    })
}

struct Look<'a, 'b>(&'a Game<'b>);

impl Site for Look<'_, '_> {
    fn block(&self, pos: [i32; 3]) -> String {
        self.0.native_block(pos)
    }

    fn slab(&self, pos: [i32; 3]) -> bool {
        let block = self.0.level.block(&*self.0.host, pos);
        let wooden =
            block.and_then(|block| self.0.host.block_in_tag(block, "minecraft:wooden_slabs"));
        wooden == Some(true)
            && self.0.native_block_property(pos, "type").as_deref() == Some("bottom")
    }

    fn opaque(&self, pos: [i32; 3]) -> bool {
        let state = self.0.level.block_state(&*self.0.host, pos);
        let solid = state.and_then(|state| self.0.host.block_states().is_solid_render(state));
        solid == Some(true)
    }
}

/// The top layer of a formed alveary: entrances and the corners' walls.
fn dress(game: &mut Game, [x, y, z]: [i32; 3]) {
    for dx in -1..=1 {
        for dz in -1..=1 {
            let at = [x + dx, y + 1, z + dz];
            match alveary::wall(dx, dz) {
                Some(wall) => {
                    game.native_set_block_property(at, "wall", wall);
                }
                // A block that once was a controller may still hold bees: it is not swapped.
                None => {
                    if game.native_block(at) == PLAIN
                        && game.item_slots(at).iter().all(Option::is_none)
                    {
                        game.set_block(at, ENTRANCE);
                    }
                }
            }
        }
    }
}

/// A block of no formed alveary goes back to how it was placed.
fn undress(game: &mut Game, pos: [i32; 3], part: Part) {
    match part {
        Part::Entrance => {
            game.set_block(pos, PLAIN);
        }
        Part::Plain => {
            game.native_set_block_property(pos, "wall", "none");
        }
        Part::Fan | Part::Heater | Part::Swarmer => {
            game.native_set_block_property(pos, "active", "false");
        }
        _ => {}
    }
}

/// One of a slot's stack is used up; false if the slot could not be written.
fn use_one(game: &mut Game, at: [i32; 3], slot: u32, mut stack: Held) -> bool {
    stack.count -= 1;
    let left = (stack.count > 0)
        .then(|| engine_stack(game, &stack))
        .flatten();
    game.set_item_slot(at, slot, left)
}

fn swarm(game: &mut Game, at: [i32; 3], queen: Option<&Bee>, rng: &mut XorShift64) {
    let Some(mut swarmer) = game.native_with_mod_block_entity(at, |other| {
        machine::load::<Swarmer>(&other.nbt).unwrap_or_default()
    }) else {
        return;
    };
    let lit = !swarmer.pending.is_empty();
    game.native_set_block_property(at, "active", if lit { "true" } else { "false" });
    if lit && game.game_time() % 1000 == 0 {
        pending(game, at, |game, bee| bees_hives::settle(game, at, bee, rng));
        return;
    }
    let Some(queen) = queen.filter(|_| game.game_time() % 500 == 0) else {
        return;
    };
    for slot in 0..Part::Swarmer.slots() as u32 {
        let Some(stack) = game.item_slot(at, slot) else {
            continue;
        };
        let stack = held(game, &stack);
        if stack.item_id == alveary::JELLY {
            if use_one(game, at, slot, stack) {
                swarmer.induce(queen, rng);
                game.native_with_mod_block_entity(at, |other| {
                    machine::store(&mut other.nbt, &swarmer);
                });
            }
            return;
        }
    }
}

/// Offers a swarmer's next ignoble princess to `place`; she leaves the queue only if it took her.
fn pending(game: &mut Game, at: [i32; 3], place: impl FnOnce(&mut Game, &Bee) -> bool) -> bool {
    let Some(mut swarmer) = game.native_with_mod_block_entity(at, |other| {
        machine::load::<Swarmer>(&other.nbt).unwrap_or_default()
    }) else {
        return false;
    };
    let Some(princess) = swarmer.pending.pop() else {
        return false;
    };
    if !place(game, &princess) {
        return false;
    }
    let kept = game.native_with_mod_block_entity(at, |other| {
        machine::store(&mut other.nbt, &swarmer);
    });
    kept.is_some()
}

/// A fan's or a heater's tick, asked by the controller.
fn blow(game: &mut Game, at: [i32; 3]) -> bool {
    let ran = game.native_with_mod_block_entity(at, |other| {
        let mut rf = number(&other.nbt, ENERGY);
        let mut working = number(&other.nbt, HEATING);
        let changes = alveary::climatise(&mut rf, &mut working);
        if changes {
            other.nbt.insert(ENERGY.into(), Tag::Int(rf));
            other.nbt.insert(HEATING.into(), Tag::Int(working));
        }
        (changes, working > 0)
    });
    let (changes, lit) = ran.unwrap_or_default();
    game.native_set_block_property(at, "active", if lit { "true" } else { "false" });
    changes
}

/// A hygroregulator's tick: (change of humidity, change of temperature).
fn regulate(game: &mut Game, at: [i32; 3]) -> Option<(f32, f32)> {
    let drain = game.game_time() % 20 == 0;
    let container = game.item_slot(at, 0).filter(|_| drain);
    let container = container.map(|stack| held(game, &stack));
    let (changes, empty) = game.native_with_mod_block_entity(at, |other| {
        let mut tank = machine::tank(&other.nbt, 0, TANK);
        let mut state: Hygro = machine::load(&other.nbt).unwrap_or_default();
        // A stack of containers is drained only when nothing is left of one.
        let empty = container.as_ref().and_then(|stack| {
            let mut after = tank.clone();
            let empty = alveary::pour(&mut after, &stack.item_id)?;
            if stack.count > 1 && empty.is_some() {
                return None;
            }
            tank = after;
            Some(empty)
        });
        let changes = state.run(&mut tank);
        machine::set_tanks(&mut other.nbt, &[&tank]);
        machine::store(&mut other.nbt, &state);
        (changes, empty)
    })?;
    if let (Some(empty), Some(stack)) = (empty, container) {
        match empty {
            Some(empty) => {
                let empty = engine_stack(game, &Held::new(empty, 1));
                game.set_item_slot(at, 0, empty);
            }
            None => {
                use_one(game, at, 0, stack);
            }
        }
    }
    changes
}

/// The controller's tick, in the original's order: swarmers, bees, climate, fading.
fn run(game: &mut Game, centre: [i32; 3], entity: &mut Entity) {
    let mut state: Housing = machine::load(&entity.nbt).unwrap_or_default();
    let mut change: Change = machine::get(&entity.nbt, CHANGE).unwrap_or_default();
    let items = entity.items.iter();
    state.slots = items
        .map(|item| item.as_ref().map(|item| bees::slot(game, item)))
        .collect();
    let before = state.slots.clone();
    let [x, y, z] = centre.map(|v| u64::from(v as u32));
    let mut rng = super::rolls(game.game_time().unsigned_abs() ^ x << 40 ^ y << 20 ^ z);

    let parts: Vec<([i32; 3], Part)> = cube(centre)
        .filter_map(|at| Some((at, Part::of(&game.native_block(at))?)))
        .collect();
    let queen = before.get(QUEEN).and_then(|item| bee_of(item.as_ref()?));
    let queen = queen
        .filter(|(caste, bee)| *caste == Caste::Queen && bee.mate.is_some())
        .map(|(_, bee)| bee);
    for &(at, part) in &parts {
        if part == Part::Swarmer {
            swarm(game, at, queen.as_ref(), &mut rng);
        }
    }

    let stabilised = parts.iter().any(|&(_, part)| part == Part::Stabiliser);
    let above = [centre[0], centre[1] + 1, centre[2]];
    let hellish = bees_world::hellish(game, above);
    let mut around = Around {
        game: &mut *game,
        pos: above,
        change: (change.temperature, change.humidity),
        hellish,
        // Over the slabs: two above the top centre.
        sky: [above[0], above[1] + 2, above[2]],
        owner: bees_book::owner(&entity.nbt),
        sieves: parts
            .iter()
            .filter(|(_, part)| *part == Part::Sieve)
            .map(|&(at, _)| at)
            .collect(),
    };
    let modifier = alveary::modifier(stabilised);
    state.tick(Kind::Alveary, &modifier, &mut around, &Nest, &mut rng);

    let biome = game.level.biome_at(&*game.host, centre);
    let (warmth, rain) = biome.map_or((0.5, 0.5), |id| climate::of_biome(&id));
    for &(at, part) in &parts {
        if let Some((by, bounds)) = part.climatiser() {
            if blow(game, at) {
                change.heat(by, bounds, warmth);
            }
        } else if part == Part::Hygroregulator
            && let Some((humidity, temperature)) = regulate(game, at)
        {
            change.wet(humidity, [0.0, 1.0], rain);
            change.heat(temperature, [0.0, 2.0], warmth);
        }
    }
    change.fade();

    for (at, (was, now)) in before.iter().zip(&state.slots).enumerate() {
        if was == now {
            continue;
        }
        let made = now.as_ref().and_then(|now| {
            let made = engine_stack(game, now);
            if made.is_none() {
                log::error!("there is no item {}", now.item_id);
            }
            made
        });
        if let Some(item) = entity.items.get_mut(at) {
            *item = made;
        }
    }
    entity.data = bees::data(&state);
    machine::store(&mut entity.nbt, &state);
    machine::put(&mut entity.nbt, CHANGE, &change);
}

/// `onPickupFromSlot`, seen a tick later.
fn sift(entity: &mut Entity) {
    let filled = |items: &Entity| {
        let pollen = items.items.iter().take(4).flatten().count();
        (items.items.get(4).is_some_and(Option::is_some), pollen)
    };
    let had = machine::get(&entity.nbt, SIEVE).unwrap_or_default();
    let (silk, pollen) = alveary::sieve(had, filled(entity));
    for (at, item) in entity.items.iter_mut().enumerate() {
        if (at == 4 && silk) || (at < 4 && pollen) {
            *item = None;
        }
    }
    let now = filled(entity);
    machine::put(&mut entity.nbt, SIEVE, &now);
}

/// The alveary blocks round `pos` look round themselves in their next tick.
fn warn(game: &Game, pos: [i32; 3]) {
    let Ok(mut near) = NEAR.lock() else {
        return;
    };
    near.extend(cube(pos).filter(|&at| at != pos && Part::of(&game.native_block(at)).is_some()));
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, part: Part) {
    let turn = i64::from(pos[0] * 31 + pos[1] * 17 + pos[2] * 7);
    let stale = STALE.lock().is_ok_and(|mut stale| stale.remove(&pos));
    if stale {
        warn(game, pos);
    }
    let near = NEAR.lock().is_ok_and(|mut near| near.remove(&pos));
    let due = stale || near || (game.game_time() + turn).rem_euclid(20) == 0;
    match part {
        Part::Sieve => sift(entity),
        Part::Hygroregulator => {
            let tank = machine::tank(&entity.nbt, 0, TANK);
            let fluid = alveary::fluids().position(|id| tank.fluid_id() == Some(id));
            let fluid = fluid.map_or(0, |at| at as i32 + 1);
            entity.data = vec![fluid, (tank.amount_mb() * 58 / TANK) as i32];
        }
        // Remembers the item, for the drops of a broken swarmer.
        Part::Swarmer => {
            game.key(Caste::Princess.item());
        }
        _ => {}
    }
    // Nothing runs while a part of it may be unloaded.
    let was = part == Part::Plain && number(&entity.nbt, FORMED) == 1;
    let formed = was;
    if !(due || formed) || !loaded(game, pos) {
        return;
    }
    if part == Part::Plain {
        let formed = if due {
            let whole = alveary::whole(&Look(game), pos);
            entity.nbt.insert(FORMED.into(), Tag::Int(i32::from(whole)));
            if whole {
                dress(game, pos);
            } else if was {
                warn(game, pos);
            }
            whole
        } else {
            formed
        };
        if formed {
            run(game, pos, entity);
            return;
        }
    }
    // Its own saved `formed` may be a tick old.
    if due && controller(game, pos).is_none_or(|centre| centre == pos) {
        undress(game, pos, part);
    }
}

struct AlvearyBlock(Part);

#[mod_api::horizon_part]
impl BlockPart for AlvearyBlock {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        bees_book::claim(host, event);
    }

    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        if let Ok(mut stale) = STALE.lock() {
            stale.insert([x, y, z]);
        }
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if game.is_sneaking() {
            return None;
        }
        let centre = controller(&mut game, event.click.pos)?;
        let at = match self.0 {
            Part::Swarmer | Part::Hygroregulator | Part::Sieve => event.click.pos,
            _ => centre,
        };
        game.open_menu(at, player)
            .then_some(InteractionResult::Success)
    }
}

/// (where the player's inventory starts, the slots) of a part's own screen.
fn layout(part: Part) -> Option<(f32, &'static [[f32; 2]])> {
    match part {
        Part::Swarmer => Some((
            87.0,
            &[[79.0, 52.0], [100.0, 39.0], [58.0, 39.0], [79.0, 26.0]],
        )),
        Part::Hygroregulator => Some((84.0, &[[56.0, 38.0]])),
        Part::Sieve => Some((
            87.0,
            &[
                [94.0, 52.0],
                [115.0, 39.0],
                [73.0, 39.0],
                [94.0, 26.0],
                [43.0, 39.0],
            ],
        )),
        _ => None,
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for AlvearyBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(&mut game, event.pos, &mut entity, self.0);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        if self.0 == Part::Plain {
            return Some(bees::housing_screen(Kind::Alveary));
        }
        let (inventory_y, places) = layout(self.0)?;
        Some(Screen {
            width: WIDTH,
            height: inventory_y + 82.0,
            slots: places.iter().copied().map(Some).collect(),
            inventory_x: 8.0,
            inventory_y,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        if self.0 == Part::Plain {
            let sheet = "forestry:gui/alveary";
            bees::draw_housing(event.draw, event.origin, event.data, sheet, "Alveary");
            return;
        }
        let Some((inventory_y, _)) = layout(self.0) else {
            return;
        };
        let (sheet, title) = match self.0 {
            Part::Swarmer => ("forestry:gui/swarmer", "Swarmer"),
            Part::Sieve => ("forestry:gui/sieve", "Alveary Sieve"),
            _ => ("forestry:gui/hygroregulator", "Alveary Hygroregulator"),
        };
        let at = |i: usize| event.data.get(i).copied().unwrap_or(0);
        let (fluid, height) = (at(0), at(1));
        let size = [WIDTH, inventory_y + 82.0];
        let mut page = Page::new(event.draw, event.origin, sheet, size);
        page.title(title, WIDTH, 6.0);
        if self.0 == Part::Hygroregulator {
            let at = usize::try_from(fluid - 1).ok();
            if let Some(id) = at.and_then(|at| alveary::fluids().nth(at)) {
                page.fluid(id, [104.0, 17.0 + 58.0], height as f32);
            }
            page.part([104.0, 17.0], [176.0, 0.0], [16.0, 60.0]);
        }
    }

    /// A broken swarmer drops the princesses it still holds.
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if self.0 != Part::Swarmer {
            return;
        }
        let swarmer: Swarmer = machine::load(&event.entity.nbt).unwrap_or_default();
        event.drops.extend(swarmer.pending.iter().filter_map(|bee| {
            let item = bee_item(Caste::Princess, bee);
            let stack = Stack {
                item: item.item_id,
                count: 1,
                damage: 0,
                extra: item.extra,
            };
            game::build(game::known_key(&stack.item)?, &stack)
        }));
    }
}

/// What a player may put in each slot.
struct AlvearySlots(Part);

#[mod_api::horizon_part]
impl MenuPart for AlvearySlots {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if matches!(event.container, MenuContainer::Main) {
            let id = event.stack.item().id(host).to_string();
            event.may_place &= self.0.accepts(event.slot, &id);
        }
    }
}

/// The slots as pipes see them. A plain block or an entrance shows the controller's, and nothing
/// while it is part of no alveary.
fn doors(
    part: Part,
    host: &mut dyn ServerHost,
    mut at: BlockSide,
) -> Option<Box<dyn ResourceHandler<ItemResource>>> {
    let (part, shut) = if matches!(part, Part::Plain | Part::Entrance) {
        let centre = controller(&mut Game::at(host, at.level), at.pos);
        at.pos = centre.unwrap_or(at.pos);
        (Part::Plain, centre.is_none())
    } else {
        (part, false)
    };
    pipe_items(Doors { part, shut }, host, at)
}

struct Doors {
    part: Part,
    shut: bool,
}

impl PipeRules for Doors {
    fn takes(&self, host: &mut dyn ServerHost, at: &BlockSide, slot: usize, item: ItemKey) -> bool {
        !self.shut
            && self
                .part
                .accepts(slot, &Game::at(host, at.level).item_id(item))
    }

    fn gives(&self, host: &mut dyn ServerHost, at: &BlockSide, slot: usize, item: ItemKey) -> bool {
        !self.shut
            && match self.part {
                Part::Plain => PRODUCTS.contains(&slot),
                Part::Sieve => slot < 4,
                Part::Hygroregulator => !self
                    .part
                    .accepts(slot, &Game::at(host, at.level).item_id(item)),
                _ => true,
            }
    }
}

/// The energy a fan or a heater takes, as RF or as MJ, kept as RF.
struct Power(BlockSide);

impl Power {
    fn with<R>(&self, host: &mut dyn ServerHost, f: impl FnOnce(&mut Other) -> R) -> Option<R> {
        Game::at(host, self.0.level).native_with_mod_block_entity(self.0.pos, f)
    }

    /// The RF taken of `offered`.
    fn take(&self, host: &mut dyn ServerHost, offered: i32, simulate: bool) -> i32 {
        let took = self.with(host, |other| {
            let stored = number(&other.nbt, ENERGY);
            let took = offered
                .min(alveary::RF_IN)
                .min(alveary::RF_CAPACITY - stored)
                .max(0);
            if !simulate {
                other.nbt.insert(ENERGY.into(), Tag::Int(stored + took));
            }
            took
        });
        took.unwrap_or(0)
    }

    fn stored(&self, host: &mut dyn ServerHost) -> i32 {
        let stored = self.with(host, |other| number(&other.nbt, ENERGY));
        stored.unwrap_or(0).max(0)
    }
}

impl MjReceiver for Power {
    fn store(&self, host: &mut dyn ServerHost) -> MjStore {
        MjStore {
            stored: f64::from(self.stored(host)) / RF_PER_MJ,
            capacity: f64::from(alveary::RF_CAPACITY) / RF_PER_MJ,
            min_in: 0.0,
            max_in: f64::from(alveary::RF_IN) / RF_PER_MJ,
        }
    }

    fn receive(&self, host: &mut dyn ServerHost, mj: f64) {
        self.take(host, (mj * RF_PER_MJ).round() as i32, false);
    }
}

impl RfReceiver for Power {
    fn store(&self, host: &mut dyn ServerHost) -> RfStore {
        RfStore {
            stored: self.stored(host) as u64,
            capacity: alveary::RF_CAPACITY as u64,
            max_receive: alveary::RF_IN as u64,
            max_extract: 0,
        }
    }

    fn receive_rf(&self, host: &mut dyn ServerHost, rf: u64, simulate: bool) -> u64 {
        let offered = rf.min(alveary::RF_IN as u64) as i32;
        self.take(host, offered, simulate) as u64
    }

    fn extract_rf(&self, _: &mut dyn ServerHost, _: u64, _: bool) -> u64 {
        0
    }
}
