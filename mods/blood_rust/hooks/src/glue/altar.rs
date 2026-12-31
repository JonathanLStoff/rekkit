use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use blood_rust::altar::comparator;
<<<<<<< HEAD
use rekkit_hooks::energies::{LIFE_ESSENCE, LifeTank};
=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use blood_rust::altar::cycle::{CYCLE_TICKS, Cycle, CycleEnv, Recipe, fill_capacity};
use blood_rust::altar::recipes;
use blood_rust::altar::tank::AltarTank;
use blood_rust::altar::tiers::{self, Tier};
use blood_rust::altar::upgrades::{Multipliers, Upgrades, upgrades};
use blood_rust::network::Binding;
use blood_rust::omega::bloodpack::pour;
use mod_api::*;
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_core::inventory::ItemStack as CoreStack;
use rekkit_hooks::Game;
use rekkit_hooks::game::{Stack, seen};
use rekkit_hooks::{bridge, machine};

use super::{acts, network, registry};

const ALTAR: &str = "blood_rust:blood_altar";
const LIFE: &str = "blood_rust:life_essence";

const CAPACITY: i32 = 10000;

const BUFFER_MB: i32 = 1000;

type MultsKey = (String, [i32; 3]);
type MultsEntry = (Multipliers, u64);
static MULTS: LazyLock<Mutex<HashMap<MultsKey, MultsEntry>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

const FORGET_TICKS: u64 = 2 * CYCLE_TICKS;

struct State {
    tank: AltarTank,
    tier: u8,
    cycle: Cycle,

    demon_blood: i32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tank: AltarTank {
                capacity: CAPACITY,
                buffer_capacity: BUFFER_MB,
                ..AltarTank::default()
            },
            tier: 1,
            cycle: Cycle::default(),
            demon_blood: 0,
        }
    }
}

fn int(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(v)) => Some(*v),
        _ => None,
    }
}

fn flag(nbt: &Compound, key: &str) -> Option<bool> {
    match nbt.get(&key.into()) {
        Some(Tag::Byte(v)) => Some(*v != 0),
        _ => None,
    }
}

fn put_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

fn put_multipliers(nbt: &mut Compound, mult: &Multipliers) {
    for (key, value) in [
        ("ConsumptionMultiplier", mult.consumption),
        ("EfficiencyMultiplier", mult.efficiency),
        ("SacrificeEfficiencyMultiplier", mult.sacrifice),
        ("SelfSacrificeEfficiencyMultiplier", mult.self_sacrifice),
        ("CapacityMultiplier", mult.capacity),
        ("OrbCapacityMultiplier", mult.orb_capacity),
        ("DislocationMultiplier", mult.dislocation),
    ] {
        nbt.insert(key.into(), Tag::Float(value.to_bits()));
    }
    put_int(nbt, "AccelerationUpgrades", mult.acceleration as i32);
}

fn put_flag(nbt: &mut Compound, key: &str, value: bool) {
    nbt.insert(key.into(), Tag::Byte(i8::from(value)));
}

impl State {
    fn load(nbt: &Compound) -> Self {
        let mut state = Self::default();
        state.tank.main = int(nbt, "LifeEssence").unwrap_or(0);
        state.tank.input = int(nbt, "InputLP").unwrap_or(0);
        state.tank.output = int(nbt, "OutputLP").unwrap_or(0);
        state.tank.capacity = int(nbt, "Capacity").unwrap_or(CAPACITY);
        state.tank.buffer_capacity = int(nbt, "BufferCapacity").unwrap_or(BUFFER_MB);
        state.tank.lockdown = int(nbt, "Lockdown").unwrap_or(0);
        state.tier = int(nbt, "Tier").map_or(1, |tier| tier.clamp(1, 6) as u8);
        state.cycle.active = flag(nbt, "Active").unwrap_or(false);
        state.cycle.progress = int(nbt, "Progress").unwrap_or(0);
        state.cycle.liquid_required = int(nbt, "LiquidRequired").unwrap_or(0);
        state.cycle.can_be_filled = flag(nbt, "CanBeFilled").unwrap_or(false);
        state.cycle.consumption = int(nbt, "Consumption").unwrap_or(0);
        state.cycle.drain = int(nbt, "Drain").unwrap_or(0);
        state.cycle.cooldown = int(nbt, "Cooldown").unwrap_or(0);
        state.demon_blood = int(nbt, "DemonBlood").unwrap_or(0);
        state
    }

    fn store(&self, nbt: &mut Compound) {
        put_int(nbt, "LifeEssence", self.tank.main);
        put_int(nbt, "InputLP", self.tank.input);
        put_int(nbt, "OutputLP", self.tank.output);
        put_int(nbt, "Capacity", self.tank.capacity);
        put_int(nbt, "BufferCapacity", self.tank.buffer_capacity);
        put_int(nbt, "Lockdown", self.tank.lockdown);
        put_int(nbt, "Tier", i32::from(self.tier));
        put_flag(nbt, "Active", self.cycle.active);
        put_int(nbt, "Progress", self.cycle.progress);
        put_int(nbt, "LiquidRequired", self.cycle.liquid_required);
        put_flag(nbt, "CanBeFilled", self.cycle.can_be_filled);
        put_int(nbt, "Consumption", self.cycle.consumption);
        put_int(nbt, "Drain", self.cycle.drain);
        put_int(nbt, "Cooldown", self.cycle.cooldown);
        put_int(nbt, "DemonBlood", self.demon_blood);
    }
}

fn lp_in(tank: &FluidTank) -> i32 {
    if tank.fluid_id() == Some(LIFE) {
        tank.amount_mb() as i32
    } else {
        0
    }
}

fn set_lp(tank: &mut FluidTank, lp: i32) {
    tank.contents = (lp > 0).then(|| FluidStack::new(LIFE, lp as u32));
}

pub(super) fn fill_main(game: &mut Game<'_>, pos: [i32; 3], amount: i32) -> Option<i32> {
    if game.native_block(pos) != ALTAR {
        return None;
    }
    game.native_with_mod_block_entity(pos, |other| {
        let mut state = State::load(&other.nbt);
        if state.cycle.active {
            return None;
        }
        let (moved, _) = pour(amount, state.tank.capacity - state.tank.main);
        state.tank.main += moved;
        state.store(&mut other.nbt);
        Some(moved)
    })
    .flatten()
}

fn remembered(dim: &str, pos: [i32; 3]) -> Option<Multipliers> {
    let all = MULTS.lock().ok()?;
    all.get(&(dim.to_owned(), pos)).map(|(mult, _)| *mult)
}

fn remember(dim: &str, pos: [i32; 3], mult: Multipliers, tick: u64) {
    if let Ok(mut all) = MULTS.lock() {
        all.retain(|_, (_, seen)| tick.saturating_sub(*seen) < FORGET_TICKS);
        all.insert((dim.to_owned(), pos), (mult, tick));
    }
}

static READINGS: Mutex<Vec<(String, [i32; 3])>> = Mutex::new(Vec::new());

pub(super) fn reading_changed(dim: String, pos: [i32; 3]) {
    if let Ok(mut all) = READINGS.lock() {
        all.push((dim, pos));
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let dim = level.dimension_id().to_string();
    let changed: Vec<(String, [i32; 3])> = match READINGS.lock() {
        Ok(mut all) if !all.is_empty() => all.extract_if(.., |(at, _)| *at == dim).collect(),
        _ => return,
    };
    for (_, pos) in changed {
        if let Some(state) = level.block_state(&*host, pos) {
            let _ = level.update_neighbors(host, pos, state, NeighbourUpdate::OutputSignal);
        }
    }
}

fn forget(dim: &str, pos: [i32; 3]) {
    if let Ok(mut all) = MULTS.lock() {
        all.remove(&(dim.to_owned(), pos));
    }
}

pub fn stopped() {
    if let Ok(mut all) = READINGS.lock() {
        all.clear();
    }
    if let Ok(mut all) = MULTS.lock() {
        all.clear();
    }
}

pub(super) fn sacrifice_to_altar(
    game: &mut Game<'_>,
    feet: [f64; 3],
    amount: i32,
    is_sacrifice: bool,
) -> bool {
    altar_near(game, feet).is_some_and(|pos| sacrifice_at(game, pos, amount, is_sacrifice))
}

const DEMON_BLOOD: i32 = 50;

pub(super) fn notify_of_demon(game: &mut Game<'_>, feet: [f64; 3]) {
    if let Some(pos) = altar_near(game, feet) {
        game.native_with_mod_block_entity(pos, |other| {
            let blood = int(&other.nbt, "DemonBlood").unwrap_or(0);
            put_int(
                &mut other.nbt,
                "DemonBlood",
                blood.saturating_add(DEMON_BLOOD),
            );
        });
    }
}

pub(super) fn demon_blood(game: &Game<'_>, pos: [i32; 3]) -> bool {
    game.native_block(pos) == ALTAR
        && game
            .host
            .block_entity(game.level, pos)
            .and_then(|entity| entity.data(&*game.host))
            .and_then(|nbt| int(&nbt, "DemonBlood"))
            .is_some_and(|blood| blood > 0)
}

fn altar_near(game: &Game<'_>, feet: [f64; 3]) -> Option<[i32; 3]> {
    let base = feet.map(|c| c.floor() as i32);
    (-2..=2)
        .flat_map(|i| {
            (-2..=2)
                .flat_map(move |j| (-2..=1).map(move |k| [base[0] + i, base[1] + k, base[2] + j]))
        })
        .find(|pos| game.native_block(*pos) == ALTAR)
}

fn check(game: &mut Game<'_>, dim: &str, pos: [i32; 3], tick: u64) -> Option<(u8, Multipliers)> {
    let view = acts::view(&mut *game.host, game.level);
    let built = match tiers::tier_at(&view, pos) {
        Tier::Built(tier) => upgrades(&view, pos, tier).map(|found| (tier, found.multipliers())),
        Tier::NotLoaded => None,
    };
    let mult = built.map(|(_, mult)| mult).or_else(|| remembered(dim, pos));
    let mult = mult.unwrap_or_else(|| Upgrades::default().multipliers());
    remember(dim, pos, mult, tick);
    built
}

fn rebuild(state: &mut State, tier: u8, mult: &Multipliers) {
    state.tier = tier;
    if tier > 1 {
        state.tank.resize(mult);
    }
}

pub(super) fn sacrifice_at(
    game: &mut Game<'_>,
    pos: [i32; 3],
    amount: i32,
    is_sacrifice: bool,
) -> bool {
    if game.native_block(pos) != ALTAR {
        return false;
    }
    let dim = game.level.dimension_id().to_string();
    let stack = game.item_slot(pos, 0).map(|slot| game.stack(&slot));
    let mult = remembered(&dim, pos).unwrap_or_else(|| Upgrades::default().multipliers());
    let tick = game.game_time() as u64;
    let built = check(game, &dim, pos, tick);
    game.native_with_mod_block_entity(pos, |other| {
        let mut state = State::load(&other.nbt);

        let mut tanks =
            [0, 1].map(|i| machine::tank(&other.nbt, i, state.tank.buffer_capacity as u32));
        state.tank.input = lp_in(&tanks[0]);
        state
            .tank
            .sacrificial_dagger_call(amount, is_sacrifice, &mult);
        set_lp(&mut tanks[0], state.tank.input);
        machine::set_tanks(&mut other.nbt, &[&tanks[0], &tanks[1]]);

        if let Some((tier, found)) = built {
            rebuild(&mut state, tier, &found);
            put_multipliers(&mut other.nbt, &found);
        }
        let next = stack.as_ref().and_then(|s| recipe(s, state.tier));
        state.cycle.start(state.tank.main, next);
        state.store(&mut other.nbt);
    });
    true
}

fn bound_orb(game: &Game<'_>, slot: Option<&ItemStack>) -> Option<(u8, Binding)> {
    let stack = slot?;
    let tier = registry::tier_of(&game.item_id(stack.item()))?;
    Some((tier, network::owner_of(stack)?))
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(ALTAR);
    let entity = r
        .block_entity_type("blood_altar")
        .blocks(&["blood_altar"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, AltarBlock) {
        log::error!("{ALTAR}: {error:?}");
    }

    r.block_container(
        &block,
        ModContainer {
            slots: 1,
            faces: std::array::from_fn(|_| vec![0]),
            inputs: vec![0],
            outputs: vec![0],
            menu: None,
        },
    );
    let mut own = ModFluidTanks::default();
    own.tanks = vec![BUFFER_MB, BUFFER_MB];
    own.inputs = vec![0];
    own.outputs = vec![1];
    own.filters = vec![vec![LIFE.to_string()]; 2];
    own.faces = std::array::from_fn(|_| vec![0, 1]);
    r.block_fluids(&block, own);
    r.block_entity_capability(&LIFE_ESSENCE, &entity, |_, at| Some(Box::new(Basin(at))));
}

struct Basin(BlockSide);

impl LifeTank for Basin {
    fn fill(&self, host: &mut dyn ServerHost, lp: i32) -> i32 {
        fill_main(&mut Game::at(host, self.0.level), self.0.pos, lp).unwrap_or(0)
    }
}

const INFUSED: [&str; 4] = [
    "blood_rust:blank_slate",
    "blood_rust:reinforced_slate",
    "blood_rust:imbued_slate",
    "blood_rust:demonic_slate",
];

const GREY: u32 = 0xFFAA_AAAA;

pub(crate) fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    if !INFUSED.contains(&seen(host, event.stack).item.as_str()) {
        return;
    }
    for line in ["Infused stone inside of", "a blood altar"] {
        event.lines.push((Text::literal(line), GREY));
    }
}

fn recipe(stack: &Stack, tier: u8) -> Option<Recipe> {
    recipes::recipe(&stack.item, tier)
}

fn crafted(stack: &CoreStack, tier: u8) -> Option<CoreStack> {
    let (id, count) = recipes::result(&stack.item_id, tier)?;
    Some(CoreStack::new(id, count))
}

const PLACED_SIGILS: [&str; 4] = [
    "blood_rust:water_sigil",
    "blood_rust:lava_sigil",
    "blood_rust:fluid_sigil",
    "blood_rust:void_sigil",
];

fn passes_on(id: &str) -> bool {
    id == "blood_rust:sigil_of_sight" || (id.ends_with("_sigil") && !PLACED_SIGILS.contains(&id))
}

struct AltarBlock;

#[mod_api::horizon_part]
impl BlockPart for AltarBlock {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let held = event.click.stack.as_ref()?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        if game.native_block(pos) != ALTAR || game.is_sneaking() {
            return None;
        }
        if passes_on(&game.item_id(held.item())) {
            return None;
        }

        if event.click.hand != Hand::Main || game.item_slot(pos, 0).is_some() {
            return game.answer();
        }
        let one = Stack {
            count: 1,
            ..game.stack(held)
        };
        let engine = game.engine(&one)?;
        if !game.consume_held() {
            return None;
        }
        if !game.set_item_slot(pos, 0, Some(engine)) {
            game.give(&one);
            return game.answer();
        }
        let dim = game.level.dimension_id().to_string();
        let tick = game.game_time() as u64;
        let built = check(&mut game, &dim, pos, tick);
        game.native_with_mod_block_entity(pos, |other| {
            let mut state = State::load(&other.nbt);
            if let Some((tier, found)) = built {
                rebuild(&mut state, tier, &found);
                put_multipliers(&mut other.nbt, &found);
            }
            state.cycle.start(state.tank.main, recipe(&one, state.tier));
            state.store(&mut other.nbt);
        });
        game.answer()
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;

        if event.click.stack.is_some_and(|held| held.count() > 0) {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if game.native_block(pos) != ALTAR || game.is_sneaking() {
            return None;
        }
        let slot = game.item_slot(pos, 0)?;
        let stack = game.stack(&slot);

        if !game.set_item_slot(pos, 0, None) {
            return None;
        }
        game.set_held(&stack);
        game.native_with_mod_block_entity(pos, |other| {
            let mut state = State::load(&other.nbt);
            state.cycle.active = false;
            state.store(&mut other.nbt);
        });
        Some(InteractionResult::Success)
    }

    fn has_analog_output(&self, _: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let BlockPos { x, y, z } = event.pos;
        let Some(nbt) = level.block_entity_data_at([x, y, z]) else {
            return;
        };
        event.output = int(&nbt, "Comparator").unwrap_or(0);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for AltarBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        State::default().store(&mut nbt);
        Some(nbt)
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let dim = game.level.dimension_id().to_string();
        if game.native_block(pos) != ALTAR {
            forget(&dim, pos);
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let tick = game.game_time() as u64;
        let before = event.entity.nbt.clone();
        let mut nbt = before.clone();
        let mut state = State::load(&nbt);
        let mut tanks = [
            machine::tank(&nbt, 0, BUFFER_MB as u32),
            machine::tank(&nbt, 1, BUFFER_MB as u32),
        ];

        if (remembered(&dim, pos).is_none() || tick.is_multiple_of(CYCLE_TICKS))
            && let Some((tier, mult)) = check(&mut game, &dim, pos, tick)
        {
            rebuild(&mut state, tier, &mult);
        }
        let mult = remembered(&dim, pos).unwrap_or_else(|| Upgrades::default().multipliers());

        state.demon_blood = (state.demon_blood - 1).max(0);
        if state.demon_blood > 0 {
            acts::blood_particle(&mut game, pos);
        }

        tanks[0] = machine::tank(&nbt, 0, state.tank.buffer_capacity as u32);

        state.tank.input = state.tank.input.max(lp_in(&tanks[0]));

        tanks[1] = machine::tank(&nbt, 1, state.tank.buffer_capacity as u32);
        state.tank.output = lp_in(&tanks[1]);
        state.tank.syphon(tick, &mult);
        state.tank.tick_lockdown();

        let slot = event.entity.items.first().cloned().flatten();
        if state.cycle.due(tick) {
            let found = slot
                .as_ref()
                .and_then(|s| recipe(&game.stack(s), state.tier));
            state.cycle.start(state.tank.main, found);
        }

        let mut core = slot.as_ref().map(|s| bridge::stack(&game.stack(s)));
        let core_before = core.clone();
        let bound = bound_orb(&game, slot.as_ref());

        let output_ready = state.cycle.can_be_filled
            || core
                .as_ref()
                .and_then(|c| crafted(c, state.tier))
                .is_some_and(|out| game.engine(&bridge::engine_stack(&out)).is_some());

        let fill_ready = state.cycle.can_be_filled
            && state.tank.main >= 1
            && bound.as_ref().is_some_and(|(tier, owner)| {
                let capacity = fill_capacity(*tier, &mult);
                network::read(|net| net.lp(owner.owner) < capacity).unwrap_or(false)
            });
        if state.cycle.active && core.is_some() && output_ready {
            let env = CycleEnv {
                mult: &mult,
                tier: state.tier,
                bound_orb: bound.as_ref().map(|(tier, owner)| (*tier, owner)),
            };
            let output = |stack: &CoreStack| crafted(stack, env.tier);
            if fill_ready {
                network::update(|net| {
                    state
                        .cycle
                        .tick(&mut core, &mut state.tank, Some(net), &env, &output);
                });
            } else {
                state
                    .cycle
                    .tick(&mut core, &mut state.tank, None, &env, &output);
            }
        } else if !state.cycle.active && state.cycle.cooldown > 0 {
            state.cycle.cooldown -= 1;
        }
        let mut slot_changed = false;
        if core != core_before {
            let next = match &core {
                Some(c) => game.engine(&bridge::engine_stack(c)),
                None => None,
            };
            if (core.is_none() || next.is_some())
                && let Some(own) = event.entity.items.first_mut()
            {
                *own = next;
                slot_changed = true;
            }
        }

        let level = network::read(|net| {
            comparator::level(net, bound.as_ref().map(|(tier, owner)| (*tier, owner)))
        })
        .map_or_else(|| int(&nbt, "Comparator").unwrap_or(0), i32::from);

        if int(&nbt, "Comparator").unwrap_or(0) != level {
            reading_changed(dim, pos);
        }
        set_lp(&mut tanks[0], state.tank.input);
        set_lp(&mut tanks[1], state.tank.output);
        state.store(&mut nbt);
        put_multipliers(&mut nbt, &mult);
        put_int(&mut nbt, "Comparator", level);
        machine::set_tanks(&mut nbt, &[&tanks[0], &tanks[1]]);
        if nbt == before && !slot_changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        } else {
            event.entity.nbt = nbt;
            *event.reply = BlockEntityTickReply::Changed;
        }
    }
}
