//! The tank in the world: what it holds is in its block entity, under the original's names, and
//! pipes, buckets and the machines of this mod reach it as a column of tanks.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::xp::tank::{drink, points_in_level};
use ox::xp::tank_fluid::{self, BUCKET, FluidTank, Rhythm, capacity, comparator, stored};
use ox::xp::xpjuice::{self, id_of, saved_name};
use rekkit_hooks::game::{Game, Stack};

pub const TANK: &str = "openblocks:tank";
/// Where a tank's block entity and item keep it.
pub const SAVED: &str = "tank";
const FLUID: &str = "FluidName";
const AMOUNT: &str = "Amount";
const EMPTY: &str = "Empty";
const BUCKET_ITEM: &str = "minecraft:bucket";

/// The dimension's id and the place in it.
type Place = (String, [i32; 3]);

static RHYTHMS: LazyLock<Mutex<HashMap<Place, Rhythm>>> = LazyLock::new(Mutex::default);

fn rhythms() -> MutexGuard<'static, HashMap<Place, Rhythm>> {
    RHYTHMS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How bright the tank is, in its state: a player's game works light out from the blocks it is
/// told of, and is told nothing of a tank that only fills.
const LIGHT: &str = "light";

/// Tanks whose light has to be looked at again. Not in their own tick: the level does not have a
/// block entity while it ticks, so the tank would be asked for its fluid and have none.
static DARK: Mutex<Vec<Place>> = Mutex::new(Vec::new());

fn dark() -> MutexGuard<'static, Vec<Place>> {
    DARK.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn server_stopped() {
    rhythms().clear();
    dark().clear();
}

/// After `level` has ticked.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    let mut dark = dark();
    if dark.is_empty() {
        return;
    }
    let here = level.dimension_id().to_string();
    let mine: Vec<Place> = dark.extract_if(.., |(there, _)| *there == here).collect();
    drop(dark);
    for (_, pos) in mine {
        shine(host, level, pos);
    }
}

/// Makes the tank at `pos` as bright as its fluid.
fn shine(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<()> {
    let state = level.block_state(&*host, pos)?;
    let states = host.block_states();
    let old = state.property(&states, LIGHT).ok().flatten()?;
    let bright = if settings().tanks.emit_light {
        brightness(host, level, pos).unwrap_or(0).min(15)
    } else {
        0
    };
    let new = bright.to_string();
    if *old != *new {
        let state = state.with(&states, LIGHT, &new).ok()?;
        level
            .set_block(host, pos, state, BlockUpdateFlags::CLIENTS)
            .ok()?;
    }
    Some(())
}

/// The light of the fluid in the tank at `pos`.
fn brightness(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<u8> {
    let data = host.block_entity(level, pos)?.data(host)?;
    let fluid = host.fluid_key(read(&data).fluid_id()?)?;
    Some(host.fluid_states().type_properties(fluid)?.light_level)
}

pub fn size() -> u32 {
    capacity(settings().tanks.buckets_per_tank)
}

/// The tank saved under `tank` in `data`, empty where there is none.
pub fn read(data: &Compound) -> FluidTank {
    match data.get(&SAVED.into()) {
        Some(Tag::Compound(tank)) => saved(tank, size()),
        _ => FluidTank::new(size()),
    }
}

/// The tank of `size` mB that `saved` is, as `FluidTank.readFromNBT` has it.
pub fn saved(saved: &Compound, size: u32) -> FluidTank {
    let fluid = match saved.get(&FLUID.into()) {
        Some(Tag::String(name)) => String::from_utf16_lossy(&name.0),
        _ => String::new(),
    };
    let amount = match saved.get(&AMOUNT.into()) {
        Some(Tag::Int(mb)) => i64::from(*mb),
        Some(Tag::Long(mb)) => *mb,
        Some(Tag::Short(mb)) => i64::from(*mb),
        _ => 0,
    };
    let fluid = if fluid.is_empty() {
        fluid
    } else {
        id_of(&fluid).into_owned()
    };
    stored(&fluid, amount, size)
}

pub fn write(data: &mut Compound, tank: &FluidTank) {
    let mut saved = Compound::new();
    save(&mut saved, tank);
    data.insert(SAVED.into(), Tag::Compound(saved));
}

/// `tank` as `FluidTank.writeToNBT` has it, in the place of the one `saved` was.
pub fn save(saved: &mut Compound, tank: &FluidTank) {
    for key in [FLUID, AMOUNT, EMPTY] {
        saved.remove(&key.into());
    }
    match &tank.contents {
        Some(held) => {
            let name = saved_name(&held.fluid_id);
            saved.insert(FLUID.into(), Tag::String(name.into()));
            let amount = i32::try_from(held.amount_mb).unwrap_or(i32::MAX);
            saved.insert(AMOUNT.into(), Tag::Int(amount));
        }
        None => {
            saved.insert(EMPTY.into(), Tag::String("".into()));
        }
    }
}

/// The tank at `pos`, None where there is none.
fn at(game: &mut Game, pos: [i32; 3]) -> Option<FluidTank> {
    if game.native_block(pos) != TANK {
        return None;
    }
    game.native_with_mod_block_entity(pos, |entity| read(&entity.nbt))
}

fn store(game: &mut Game, pos: [i32; 3], tank: &FluidTank) {
    game.native_with_mod_block_entity(pos, |entity| write(&mut entity.nbt, tank));
}

fn up([x, y, z]: [i32; 3], by: i32) -> [i32; 3] {
    [x, y + by, z]
}

/// The tank at `pos` and those on it, one above the other.
fn column(game: &mut Game, pos: [i32; 3]) -> Vec<FluidTank> {
    let (lowest, height) = game.native_world_height();
    (0..)
        .take_while(|by| pos[1] + by < lowest + height)
        .map_while(|by| at(game, up(pos, by)))
        .collect()
}

/// Changes the column at `pos`, writing only the tanks that did change.
fn with_column<R>(game: &mut Game, pos: [i32; 3], change: impl FnOnce(&mut [FluidTank]) -> R) -> R {
    let before = column(game, pos);
    let mut now = before.clone();
    let out = change(&mut now);
    for (by, (was, is)) in (0..).zip(before.iter().zip(&now)) {
        if was != is {
            store(game, up(pos, by), is);
        }
    }
    out
}

fn fluid_id(host: &mut dyn ServerHost, fluid: &FluidResource) -> Option<String> {
    fluid.fluid().key().map(|key| key.id(&*host))
}

pub fn resource(host: &mut dyn ServerHost, tank: &FluidTank) -> Option<FluidResource> {
    let key = host.fluid_key(tank.fluid_id()?)?;
    Some(FluidResource::of(&FluidStack::new(key, 1)))
}

/// A tank for whoever fills and drains it from outside: every side takes and gives, and a full
/// tank passes on to the one above.
struct Column(BlockSide);

impl Column {
    fn tanks(&self, host: &mut dyn ServerHost) -> Vec<FluidTank> {
        column(&mut Game::at(host, self.0.level), self.0.pos)
    }
}

impl ResourceHandler<FluidResource> for Column {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, _: usize) -> Option<FluidResource> {
        let own = at(&mut Game::at(host, self.0.level), self.0.pos)?;
        resource(host, &own)
    }

    fn amount(&self, host: &mut dyn ServerHost, _: usize) -> u32 {
        tank_fluid::column_amount(&self.tanks(host))
    }

    fn capacity(&self, host: &mut dyn ServerHost, _: usize, fluid: &FluidResource) -> u32 {
        let tanks = self.tanks(host);
        fluid_id(host, fluid).map_or(0, |fluid| tank_fluid::column_size(&tanks, &fluid))
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        let Some(fluid) = fluid_id(host, fluid) else {
            return 0;
        };
        with_column(&mut Game::at(host, self.0.level), self.0.pos, |tanks| {
            tank_fluid::fill_column(tanks, &fluid, amount)
        })
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        let Some(fluid) = fluid_id(host, fluid) else {
            return 0;
        };
        with_column(&mut Game::at(host, self.0.level), self.0.pos, |tanks| {
            tank_fluid::drain_column(tanks, &fluid, amount)
        })
    }
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let entity = r.block_entity_type("tank").blocks(&["tank"]).build();
    if let Err(error) = r.block_entity_part(&entity, Tank) {
        log::error!("{TANK}: {error:?}");
        return;
    }
    r.block_entity_capability(&FLUIDS, &entity, |_, at| Some(Box::new(Column(at))));
    super::tank_item::register(r);
}

struct Tank;

#[mod_api::horizon_part]
impl BlockPart for Tank {
    /// A tank item with fluid places a tank with it.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        // Whatever stood here before told others of its own fluid.
        let place = (event.level.dimension_id().to_string(), event.pos);
        rhythms().remove(&place);
        let Some(held) = event.stack.map(super::tank_item::contents) else {
            return;
        };
        if held.contents.is_some() {
            store(&mut Game::at(host, event.level), event.pos, &held);
        }
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // The original has no off hand.
        if event.click.hand != Hand::Main {
            return None;
        }
        let stack = event.click.stack?;
        pour(host, event.click, stack).then_some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.stack.is_some() {
            return None;
        }
        let player = host.player(event.click.player)?;
        drink_from(host, player, event.click.pos).then_some(InteractionResult::Success)
    }

    fn neighbor_changed_v2(&self, _: &mut dyn LevelWriteHost, event: &mut NeighborChangedV2Event) {
        let BlockPos { x, y, z } = event.pos;
        // One not known yet looks around in its first tick anyway.
        if let Some(rhythm) = rhythms().get_mut(&(event.dimension.key().to_string(), [x, y, z])) {
            rhythm.force();
        }
    }

    fn has_analog_output(&self, _: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let BlockPos { x, y, z } = event.pos;
        let data = level.block_entity_data_at([x, y, z]);
        event.output = data.map_or(0, |data| comparator(&read(&data)).into());
    }

    /// As bright as its fluid.
    fn light_emission(&self, host: &dyn Host, event: &mut LightEmissionEvent) -> Option<u8> {
        let states = host.block_states();
        let light = event.state.property(&states, LIGHT).ok().flatten()?;
        light.parse().ok()
    }

    /// Picking one that holds something gives a full one, as the original does.
    fn clone_item_stack(
        &self,
        host: &dyn Host,
        event: &mut CloneItemStackEvent<'_>,
    ) -> Option<ItemStack> {
        let BlockPos { x, y, z } = event.pos;
        let level = host.level(&event.dimension.key().to_string())?;
        let data = host.block_entity(level, [x, y, z])?.data(host)?;
        let held = read(&data);
        let mut full = FluidTank::new(size());
        full.contents = held.contents.map(|mut fluid| {
            fluid.amount_mb = full.capacity_mb;
            fluid
        });
        full.contents.as_ref()?;
        let plain = ItemStack::new(host.item_key(&Identifier::parse(TANK).ok()?)?, 1)?;
        super::tank_item::with_contents(&plain, &full)
    }
}

/// A click with a bucket: a full one is poured into the column, an empty one filled from it. False
/// for an item that is no bucket, which then does what it does on any block.
fn pour(host: &mut dyn ServerHost, click: &BlockClick<'_>, stack: &ItemStack) -> bool {
    let item = stack.item();
    let poured = host.bucket_fluid(item).map(|key| key.id(&*host));
    let Some(player) = host.player(click.player) else {
        return false;
    };
    let Some(level) = player.level(&*host) else {
        return false;
    };
    let mut game = Game::at(host, level).with_player(click.player, Some(stack));
    if let Some(fluid) = poured {
        let went = with_column(&mut game, click.pos, |tanks| {
            tank_fluid::fill_column(tanks, &fluid, BUCKET)
        });
        // The original gives the empty bucket back for whatever went in.
        if went > 0 && !game.is_creative() {
            hand_over(&mut game, stack.count(), BUCKET_ITEM);
        }
        return true;
    }
    if game.held().is_none_or(|held| held.item != BUCKET_ITEM) {
        // Other mods' containers. A tank in the hand is there to be placed.
        return game.held().is_some_and(|held| held.item != TANK)
            && fluid_util::interact_with_fluid_handler(
                game.host, player, click.hand, level, click.pos, None,
            );
    }
    let own = at(&mut game, click.pos).unwrap_or_else(|| FluidTank::new(0));
    // Only as much as the tank clicked holds itself, though it then comes from the top one.
    if own.amount_mb() < BUCKET {
        return true;
    }
    let Some(fluid) = own.fluid_id() else {
        return true;
    };
    let bucket = game.host.fluid_bucket(fluid);
    let bucket = bucket.map(|item| item.id(&*game.host));
    // One that is switched off is no bucket for the fluid.
    let Some(bucket) = bucket.filter(|id| settings().switches.has(id)) else {
        return true;
    };
    with_column(&mut game, click.pos, |tanks| {
        tank_fluid::drain_column(tanks, fluid, BUCKET)
    });
    if game.is_creative() {
        // Today's buckets: the empty one stays, the full one is added.
        game.give(&one(&bucket));
    } else {
        hand_over(&mut game, stack.count(), &bucket);
    }
    true
}

fn one(item: &str) -> Stack {
    Stack {
        item: item.to_owned(),
        count: 1,
        damage: 0,
        extra: None,
    }
}

/// Puts `item` in the place of one of the `count` buckets in the hand.
fn hand_over(game: &mut Game, count: u32, item: &str) {
    let one = one(item);
    if count <= 1 {
        game.set_held(&one);
    } else if game.consume_held() {
        game.give(&one);
    }
}

/// An empty hand takes XP juice as points, up to the next level.
fn drink_from(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3]) -> bool {
    let Some(level) = player.level(&*host) else {
        return false;
    };
    let mut game = Game::at(host, level);
    let tanks = column(&mut game, pos);
    if tanks.first().and_then(FluidTank::fluid_id) != Some(xpjuice::ID) {
        return false;
    }
    let host = &mut *game.host;
    let (Some(now), Some(next)) = (
        player.experience(&*host),
        player.xp_needed_for_next_level(&*host),
    ) else {
        return false;
    };
    let next = u32::try_from(next).unwrap_or(0);
    let has = points_in_level(now.progress, next);
    let ratio = settings().features.xp_to_liquid_ratio;
    let held = tank_fluid::column_amount(&tanks);
    let Some((points, mb)) = drink(held, next.saturating_sub(has), ratio) else {
        return false;
    };
    // The points go to the level alone: nothing is mended from a tank.
    let given = if has + points >= next {
        player.set_experience_levels(host, now.level.saturating_add(1))
            && player.set_experience_points(host, 0)
    } else {
        player.set_experience_points(host, (has + points) as i32)
    };
    if given {
        with_column(&mut game, pos, |tanks| {
            tank_fluid::drain_column(tanks, xpjuice::ID, mb)
        });
    }
    given
}

/// Lets the fluid of `own` at `pos` run down, then sideways. True when some ran down.
fn run(game: &mut Game, pos: [i32; 3], own: &mut FluidTank, threshold: i32) -> bool {
    if own.contents.is_none() {
        return false;
    }
    let below = up(pos, -1);
    let mut fell = false;
    if let Some(mut under) = at(game, below) {
        fell = tank_fluid::fall(own, &mut under);
        if fell {
            store(game, below, &under);
        }
    }
    let [x, y, z] = pos;
    let sides = [[x, y, z - 1], [x, y, z + 1], [x + 1, y, z], [x - 1, y, z]];
    let mut beside: Vec<_> = sides
        .into_iter()
        .filter_map(|side| Some((side, at(game, side)?)))
        .collect();
    let before = beside.clone();
    let mut tanks: Vec<_> = beside.iter_mut().map(|(_, tank)| tank).collect();
    tank_fluid::balance(own, &mut tanks, threshold);
    for ((side, now), (_, was)) in beside.iter().zip(&before) {
        if now != was {
            store(game, *side, now);
        }
    }
    fell
}

#[mod_api::horizon_part]
impl BlockEntityPart for Tank {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut data = Compound::default();
        write(&mut data, &FluidTank::new(size()));
        Some(data)
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let key = (game.level.dimension_id().to_string(), pos);
        let mut own = read(&event.entity.nbt);
        let mut rhythm = rhythms().remove(&key).unwrap_or_else(|| {
            let [x, y, z] = pos;
            Rhythm::new((x ^ y ^ z).unsigned_abs())
        });

        // Told first, of what the level has by now: this tick's changes are not in it yet.
        let due = rhythm.tick(&own);
        let level = game.level;
        let state = level.block_state(&*game.host, pos);
        for (due, what) in [
            (due.comparators, NeighbourUpdate::OutputSignal),
            (due.neighbours, NeighbourUpdate::Neighbours),
        ] {
            if let Some(state) = state.filter(|_| due) {
                let _ = level.update_neighbors(game.host, pos, state, what);
            }
        }
        if due.light {
            dark().push(key.clone());
        }
        if due.clients {
            game.sync(pos);
        }

        let tanks = &settings().tanks;
        if rhythm.looks() && tanks.tank_ticks {
            let before = own.clone();
            let threshold = tanks.fluid_difference_update_threshold;
            let fell = run(&mut game, pos, &mut own, threshold);
            rhythm.ran(&own, fell);
            if own != before {
                write(&mut event.entity.nbt, &own);
                *event.reply = BlockEntityTickReply::Changed;
            }
        }
        rhythms().insert(key, rhythm);
    }

    /// Every entry each time: a client keeps those it is not sent.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let own = read(&event.entity.nbt);
        let mut sent = Compound::new();
        let fluid = own.fluid_id().map_or("", saved_name);
        sent.insert(FLUID.into(), Tag::String(fluid.into()));
        sent.insert(AMOUNT.into(), Tag::Int(own.amount_mb() as i32));
        let mut data = Compound::new();
        data.insert(SAVED.into(), Tag::Compound(sent));
        Some(data)
    }

    fn block_entity_view_distance(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityViewDistanceEvent<'_>,
    ) {
        event.distance = super::tank_render::VIEW;
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        super::tank_render::draw(host, event);
    }
}
