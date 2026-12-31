//! The sprinkler in the world: it drinks from the block under it and feeds the plants around it.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::machines::autoanvil_render::axis;
use ox::machines::sprinkler::{
    LAVA, Rates, SLOTS, WATER, Work, capacity, carries, hardened, takes, wets,
};
use ox::machines::sprinkler_rates::{cells, draws, hits, offset};
use ox::xp::tank_fluid::{FluidTank, accepts, fill_column};
use rekkit_hooks::game::Game;

use super::sides::{send_tank, space, write_tank};
use crate::paint::paint_brush::number;
use crate::world::acts::{as_player, no_screen_when_sneaking};
use crate::xp::tank::{self, SAVED};

pub const SPRINKLER: &str = "openblocks:sprinkler";
const BONE_MEAL: &str = "minecraft:bone_meal";
const AXIS: &str = "axis";
const TICKS: &str = "ticks";
const ENABLED: &str = "enabled";
const BOOSTED: &str = "hasBonemeal";
/// The game time at which its count of ticks was 0, for the clients.
const SINCE: &str = "since";
/// The hiss of lava that hardens.
const FIZZ: i32 = 1501;

pub fn register(r: &mut dyn Registrar, ctx: &RegistrationContext) {
    let bone_meal = r.item_key(BONE_MEAL);
    let air = r.block_key("minecraft:air");
    let entity = r
        .block_entity_type("sprinkler")
        .blocks(&["sprinkler"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Sprinkler { bone_meal, air }) {
        log::error!("{SPRINKLER}: {error:?}");
        return;
    }
    r.block_entity_capability(&FLUIDS, &entity, |_, at| Some(Box::new(Tank(at))));
    let block = r.block_key(SPRINKLER);
    let all: Vec<usize> = (0..SLOTS).collect();
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(SPRINKLER.into()),
            inputs: all.clone(),
            outputs: all.clone(),
            faces: std::array::from_fn(|_| all.clone()),
        },
    );
    r.menu_part(SPRINKLER, Rules { bone_meal });
    super::sprinkler_draw::register(r);
    super::sprinkler_screen::register(r, ctx);
}

/// What a sprinkler has besides its slots.
#[derive(Clone, PartialEq)]
pub struct State {
    pub work: Work,
    pub tank: FluidTank,
    pub since: i64,
}

pub fn read(data: &Compound) -> State {
    let flag = |name| number(data, name).unwrap_or(0) != 0;
    State {
        work: Work {
            ticks: number(data, TICKS).unwrap_or(0),
            enabled: flag(ENABLED),
            boosted: flag(BOOSTED),
        },
        tank: held(data),
        since: match data.get(&SINCE.into()) {
            Some(Tag::Long(at)) => *at,
            _ => 0,
        },
    }
}

fn write(data: &mut Compound, state: &State) {
    data.insert(TICKS.into(), Tag::Int(state.work.ticks));
    data.insert(ENABLED.into(), Tag::Byte(state.work.enabled.into()));
    data.insert(BOOSTED.into(), Tag::Byte(state.work.boosted.into()));
    data.insert(SINCE.into(), Tag::Long(state.since));
    write_tank(data, &state.tank);
}

/// Its tank; a fluid it never takes is none.
fn held(data: &Compound) -> FluidTank {
    let size = capacity(settings().sprinkler.internal_tank_capacity);
    let held = match data.get(&SAVED.into()) {
        Some(Tag::Compound(saved)) => tank::saved(saved, size),
        _ => FluidTank::new(size),
    };
    if held.fluid_id().is_none_or(takes) {
        held
    } else {
        FluidTank::new(size)
    }
}

struct Rules {
    bone_meal: ItemKey,
}

#[mod_api::horizon_part]
impl MenuPart for Rules {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place &= event.stack.item() == self.bone_meal;
        }
    }
}

struct Sprinkler {
    bone_meal: ItemKey,
    air: BlockKey,
}

#[mod_api::horizon_part]
impl BlockPart for Sprinkler {
    /// Only on top of a solid block, clicked from above.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let context = &event.context;
        if context.face != Direction::Up || !stands(level, context.pos) {
            return Some(None);
        }
        let state = event.state;
        Some(
            state
                .with(&level.block_states(), AXIS, axis(context.yaw))
                .ok(),
        )
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if event.direction != Direction::Down || stands(level, event.pos) {
            return None;
        }
        BlockState::of(&level.block_states(), self.air, &[]).ok()
    }

    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        harden(level, event.pos);
        Flow::Continue
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        harden(level, event.pos);
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        no_screen_when_sneaking(host, event)
    }
}

fn stands(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos) -> bool {
    let below = [x, y - 1, z];
    let Some(state) = level.block_state(below) else {
        return false;
    };
    let sturdy = level.face_sturdy(below, BlockFace::Up, SupportType::Full) == Some(true);
    let full = level.block_states().is_redstone_conductor(state) == Some(true);
    let block = level.state_block(state);
    block.is_some_and(|block| carries(block, sturdy, full))
}

/// Lava at its sides hardens as beside water, and lava above makes stone of it (`BlockLiquid`).
fn harden(level: &mut dyn LevelWriteHost, BlockPos { x, y, z }: BlockPos) {
    let above = level.block_state([x, y + 1, z]);
    if above.and_then(|state| level.state_block(state)) == Some(LAVA) {
        turn(level, [x, y, z], "minecraft:stone");
        return;
    }
    for [east, south] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
        let at = [x + east, y, z + south];
        let Some(state) = level.block_state(at) else {
            continue;
        };
        if level.state_block(state) != Some(LAVA) {
            continue;
        }
        let depth = level.state_property(state, "level");
        let depth = depth.and_then(|depth| depth.parse().ok());
        let stone = depth.and_then(hardened);
        if let Some(stone) = stone {
            turn(level, at, stone);
        }
    }
}

/// Lava and water have met at `at` and leave `stone` there.
fn turn(level: &mut dyn LevelWriteHost, at: [i32; 3], stone: &str) {
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    if let Some(stone) = level.block_state_id(stone)
        && level.set_block(at, stone, flags)
    {
        level.level_event(FIZZ, at, 0);
    }
}

/// Water does not wash a sprinkler away, being water to it, and lava from above turns it into
/// stone (`harden`). Lava from a side takes its place.
pub fn block_spread(level: &dyn LevelHost, event: &BlockSpreadEvent<'_>) -> Flow {
    if event.kind != "fluid" {
        return Flow::Continue;
    }
    let is = |BlockPos { x, y, z }: BlockPos, block| {
        let state = level.block_state([x, y, z]);
        state.and_then(|state| level.state_block(state)) == Some(block)
    };
    let from_side = event.from.y <= event.to.y;
    if !is(event.to, SPRINKLER) || from_side && is(event.from, LAVA) {
        return Flow::Continue;
    }
    Flow::Cancel
}

#[mod_api::horizon_part]
impl BlockEntityPart for Sprinkler {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut data = Compound::default();
        write(&mut data, &read(&Compound::default()));
        Some(data)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let state = read(&event.entity.nbt);
        let mut sent = Compound::default();
        sent.insert(ENABLED.into(), Tag::Byte(state.work.enabled.into()));
        sent.insert(SINCE.into(), Tag::Long(state.since));
        send_tank(&mut sent, &state.tank);
        Some(sent)
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(event.stack.item() == self.bone_meal)
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let settings = settings().sprinkler.clone();
        wet(&mut game, pos);
        let mut state = read(&event.entity.nbt);
        if state.tank.contents.is_none() {
            drink(&mut game, pos, &mut state.tank);
        }
        let rates = Rates {
            bonemeal: settings.bonemeal_consume_rate,
            water: settings.water_consume_rate,
        };
        let items = &mut event.entity.items[..];
        let bone_meal = self.bone_meal;
        let tell = state.work.tick(rates, &mut state.tank, || {
            let mut slots = items.iter_mut();
            let slot = slots.find(|slot| {
                let held = slot.as_ref();
                held.is_some_and(|held| held.item() == bone_meal)
            });
            slot.is_some_and(|slot| {
                *slot = slot.take().and_then(|held| held.shrink(1));
                true
            })
        });
        state.since = game.game_time() + 1 - i64::from(state.work.ticks);
        write(&mut event.entity.nbt, &state);
        *event.reply = BlockEntityTickReply::Changed;
        if tell {
            game.sync(pos);
        }
        if state.work.enabled {
            let chance = if state.work.boosted {
                settings.bonemeal_fertilize_chance
            } else {
                settings.fertilize_chance
            };
            self.feed(&mut game, pos, chance, settings.effective_range);
        }
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        super::sprinkler_draw::spray(host, event);
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        super::sprinkler_draw::draw(host, event);
    }
}

impl Sprinkler {
    /// Now and then gives bone meal to one cell around, as a player who has some.
    fn feed(&self, game: &mut Game, pos: [i32; 3], chance: i32, range: i32) {
        let level = game.level;
        let drawn = level.with_random(game.host, |random| {
            if !hits(chance, random.next_double()) {
                return None;
            }
            let mut draw = || random.next_int_bound(draws(range)).ok();
            Some([offset(range, draw()?), offset(range, draw()?)])
        });
        let Some(Some(way)) = drawn else {
            return;
        };
        let mut cells = cells(pos, way).into_iter();
        cells.find(|cell| self.fed(game, *cell));
    }

    /// Whether what is at `cell` took the bone meal.
    fn fed(&self, game: &mut Game, cell: [i32; 3]) -> bool {
        if !game.is_loaded(cell) || game.native_block(cell) == "minecraft:air" {
            return false;
        }
        // Today's bone meal also grows seagrass in water beside the clicked side.
        let mut sides = [
            [0, 1, 0],
            [0, -1, 0],
            [1, 0, 0],
            [-1, 0, 0],
            [0, 0, 1],
            [0, 0, -1],
        ]
        .into_iter()
        .filter(|side| game.native_block(std::array::from_fn(|i| cell[i] + side[i])) != WATER);
        let Some(face) = sides.next() else {
            return false;
        };
        let Some(one) = ItemStack::new(self.bone_meal, 1) else {
            return false;
        };
        let point: [f64; 3] =
            std::array::from_fn(|i| f64::from(cell[i]) + 0.5 + f64::from(face[i]) * 0.5);
        let eye = [point[0], point[1] + 1.0, point[2]];
        let action = PlayerAction::UseOn {
            hand: Hand::Main,
            pos: cell,
            hit: BlockHit::new(point, face, false),
        };
        let done = as_player(game, action, one, eye, [0.0, 90.0]);
        done.is_some_and(|done| done.outcome == ActionOutcome::Consumed)
    }
}

/// Fills the empty tank from the block below with the first fluid there that it takes.
fn drink(game: &mut Game, pos: [i32; 3], tank: &mut FluidTank) {
    let below = [pos[0], pos[1] - 1, pos[2]];
    if space(tank) == 0 || !game.is_loaded(below) {
        return;
    }
    let level = game.level;
    let Some(tanks) = level.capability(game.host, &FLUIDS, below, Some(Direction::Up)) else {
        return;
    };
    for i in 0..tanks.size(game.host) {
        let left = space(tank);
        if left == 0 {
            break;
        }
        let Some(fluid) = tanks.resource(game.host, i) else {
            continue;
        };
        let Some(id) = name(&*game.host, &fluid).filter(|id| takes(id) && accepts(tank, id)) else {
            continue;
        };
        let host = &mut *game.host;
        let came =
            host.transaction(|host, tx| Ok::<_, ()>(tanks.extract(host, tx, i, &fluid, left)));
        fill_column(std::slice::from_mut(tank), &id, came.unwrap_or(0));
    }
}

fn name(host: &dyn Host, fluid: &FluidResource) -> Option<String> {
    fluid.fluid().key().map(|key| key.id(host))
}

/// The tank for others: every side takes, none gives.
struct Tank(BlockSide);

impl Tank {
    fn held(&self, host: &dyn Host) -> FluidTank {
        let entity = host.block_entity(self.0.level, self.0.pos);
        let data = entity.and_then(|entity| entity.data(host));
        held(&data.unwrap_or_default())
    }
}

impl ResourceHandler<FluidResource> for Tank {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, _: usize) -> Option<FluidResource> {
        let held = self.held(&*host);
        tank::resource(host, &held)
    }

    fn amount(&self, host: &mut dyn ServerHost, _: usize) -> u32 {
        self.held(&*host).amount_mb()
    }

    fn capacity(&self, host: &mut dyn ServerHost, _: usize, fluid: &FluidResource) -> u32 {
        let held = self.held(&*host);
        let fits = name(&*host, fluid).is_some_and(|id| takes(&id) && accepts(&held, &id));
        if fits { held.capacity_mb } else { 0 }
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        let Some(id) = name(&*host, fluid).filter(|id| takes(id)) else {
            return 0;
        };
        let mut held = self.held(&*host);
        let went = fill_column(std::slice::from_mut(&mut held), &id, amount);
        if went > 0 {
            let mut game = Game::at(host, self.0.level);
            game.native_with_mod_block_entity(self.0.pos, |entity| {
                write_tank(&mut entity.nbt, &held);
            });
        }
        went
    }

    fn extract(
        &self,
        _: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        _: &FluidResource,
        _: u32,
    ) -> u32 {
        0
    }
}

/// The dimension's id and the place in it.
type Place = (String, [i32; 3]);

/// The farmland each sprinkler wets, as the engine's tickets for it. Not saved.
static WET: LazyLock<Mutex<HashMap<Place, WaterTicket>>> = LazyLock::new(Mutex::default);

fn wetted() -> MutexGuard<'static, HashMap<Place, WaterTicket>> {
    WET.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Farmland near a sprinkler is as wet as near water, whether the tank holds any or not.
fn wet(game: &mut Game, pos: [i32; 3]) {
    let place = (game.level.dimension_id().to_string(), pos);
    let mut wetted = wetted();
    if wetted.contains_key(&place) {
        return;
    }
    let [low, high] = wets(pos);
    if let Some(ticket) = game.level.add_water_ticket(game.host, low, high) {
        wetted.insert(place, ticket);
    }
}

/// After `level` has ticked: where a sprinkler went, the farmland may dry.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    let mut wetted = wetted();
    if wetted.is_empty() {
        return;
    }
    let here = level.dimension_id().to_string();
    let game = Game::at(host, level);
    let gone = |place: &Place, _: &mut WaterTicket| {
        place.0 == here && !(game.is_loaded(place.1) && game.native_block(place.1) == SPRINKLER)
    };
    let gone: Vec<_> = wetted.extract_if(gone).collect();
    for (_, ticket) in gone {
        ticket.remove(game.host);
    }
}

pub fn server_stopped() {
    wetted().clear();
}
