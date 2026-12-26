//! The nuclear reactor and its chambers (`TileEntityNuclearReactor`, `TileEntityReactorChamber`).

use super::blast::{self, Charge};
use super::{eu, kit, net};
use ic2::Direction;
use ic2::energy::net::next;
use ic2::reactor::component::{Kind, Slot};
use ic2::reactor::{Grid, HullEffect, Reactor, columns_for};
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, machine};

const REACTOR: &str = "inrustrialcraft_2:nuclear_reactor";
const CHAMBER: &str = "inrustrialcraft_2:reactor_chamber";
const SIZE: [f32; 2] = [176.0, 222.0];
const ROWS: usize = 6;
const COLUMNS: usize = 9;
/// `getTickRate`.
const EVERY: i64 = 20;
/// `energyGeneratorNuclear`: EU for each pulse.
const EU_PER_PULSE: i32 = 5;

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("nuclear_reactor")
        .blocks(&["nuclear_reactor"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, ReactorBlock) {
        log::error!("{REACTOR}: {error:?}");
    }
    eu::joins(r, &entity, eu::nowhere);
    let block = r.block_key(REACTOR);
    let own: Vec<_> = (0..ROWS * COLUMNS).collect();
    r.block_container(
        &block,
        ModContainer {
            slots: own.len(),
            menu: Some("inrustrialcraft_2:generic_9x6".into()),
            inputs: own.clone(),
            outputs: own.clone(),
            faces: std::array::from_fn(|_| own.clone()),
        },
    );
    let entity = r
        .block_entity_type("reactor_chamber")
        .blocks(&["reactor_chamber"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, ChamberBlock) {
        log::error!("{CHAMBER}: {error:?}");
    }
    eu::joins(r, &entity, eu::nowhere);
}

pub fn takes(id: &str) -> bool {
    Kind::from_id(id).is_some()
}

fn beside(game: &Game, pos: [i32; 3], block: &str) -> Vec<[i32; 3]> {
    let sides = Direction::ALL.into_iter().map(|side| next(pos, side));
    sides.filter(|&at| game.native_block(at) == block).collect()
}

struct ReactorBlock;

#[mod_api::horizon_part]
impl BlockPart for ReactorBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for ReactorBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        kit::ticked(host, event, tick);
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    /// While the reactor makes power: its loop, and the geiger counter by how much.
    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let state = host.block_state_string(event.state).unwrap_or_default();
        for (name, on) in [
            (
                "generators.nuclear_reactor.nuclear_reactor_loop",
                !state.is_empty() && !state.contains("geiger=off"),
            ),
            (
                "generators.nuclear_reactor.geiger_low_eu",
                state.contains("geiger=low"),
            ),
            (
                "generators.nuclear_reactor.geiger_med_eu",
                state.contains("geiger=med"),
            ),
            (
                "generators.nuclear_reactor.geiger_high_eu",
                state.contains("geiger=high"),
            ),
        ] {
            kit::hum(host, event.pos, on, name);
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let place = |i: usize| {
            [
                8.0 + 18.0 * (i % COLUMNS) as f32,
                18.0 + 18.0 * (i / COLUMNS) as f32,
            ]
        };
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: (0..ROWS * COLUMNS).map(|i| Some(place(i))).collect(),
            inventory_x: 8.0,
            inventory_y: 140.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let columns = event
            .data
            .first()
            .map_or(COLUMNS as f32, |&columns| columns as f32);
        let texture = "inrustrialcraft_2:gui/gui6by9";
        let mut page = Page::new(event.draw, event.origin, texture, SIZE);
        // The original has a panel for each width; the slots of this one stand still, so the
        // columns that no chamber opens are covered.
        let closed = (COLUMNS as f32 - columns) * 18.0;
        if closed > 0.0 {
            page.fill([7.0 + 18.0 * columns, 17.0, closed, 108.0], 0xFFC6_C6C6);
        }
        page.title("Nuclear Reactor", SIZE[0], 6.0);
        page.text("Inventory", [8.0, 128.0], LABEL);
    }
}

fn read(game: &Game, entity: &Entity, columns: usize) -> Grid {
    let mut grid = Grid::new(columns);
    for (i, item) in entity.items.iter().enumerate().take(ROWS * COLUMNS) {
        let Some(item) = item else { continue };
        let Some(kind) = Kind::from_id(&game.item_id(item.item())) else {
            continue;
        };
        grid.cells[i % COLUMNS][i / COLUMNS] = Some(Slot {
            damage: item.damage() as i32,
            count: item.count() as i32,
            ..Slot::new(kind)
        });
    }
    grid
}

fn engine(game: &Game, slot: &Slot) -> Option<ItemStack> {
    let count = u32::try_from(slot.count).ok().filter(|&count| count > 0)?;
    let mut item = game.engine(&kit::made(
        &format!("inrustrialcraft_2:{}", slot.kind.id()),
        count,
    ))?;
    if slot.damage != 0 {
        item.set_damage(slot.damage.max(0) as u32);
    }
    Some(item)
}

fn write(game: &Game, entity: &mut Entity, before: &Grid, grid: &Grid) {
    for i in 0..ROWS * COLUMNS {
        let (x, y) = (i % COLUMNS, i / COLUMNS);
        if grid.cells[x][y] != before.cells[x][y]
            && let Some(own) = entity.items.get_mut(i)
        {
            *own = grid.cells[x][y]
                .as_ref()
                .and_then(|slot| engine(game, slot));
        }
    }
}

/// `TileEntityNuclearReactor#g`.
fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut state = machine::load::<Reactor>(&entity.nbt).unwrap_or_default();
    let chambers = beside(game, pos, CHAMBER);
    if state.output > 0 {
        let mut left = net::emit(game, pos, &Direction::ALL, state.output * EU_PER_PULSE);
        for &chamber in &chambers {
            if left > 0 {
                left = net::emit(game, chamber, &Direction::ALL, left);
            }
        }
    }
    let columns = columns_for(chambers.len());
    entity.data = vec![columns as i32];
    let turn = i64::from(pos[0] ^ pos[2]);
    if (game.game_time() + turn).rem_euclid(EVERY) != 0 {
        return;
    }
    let powered = game.native_neighbor_signal(pos) > 0;
    let before = read(game, entity, columns);
    let mut grid = before.clone();
    let ejected = state.cycle(&mut grid, powered, &mut |n| kit::roll(game, n));
    for slot in ejected {
        if let Some(item) = engine(game, &slot) {
            let stack = game.stack(&item);
            game.pop_resource(pos, stack);
        }
    }
    for effect in state.hull_effects() {
        if matches!(effect, HullEffect::Explode) {
            let power = state.explosion_power(&grid);
            entity.items.iter_mut().for_each(|item| *item = None);
            for chamber in chambers {
                game.set_block(chamber, "minecraft:air");
            }
            log::info!("Nuclear Reactor at {pos:?} melted (explosion power {power})");
            game.set_block(pos, "minecraft:air");
            let charge = Charge {
                power,
                drops: 0.01,
                damage: super::blast::NUKE,
            };
            blast::explode(game, pos.map(|c| f64::from(c) + 0.5), &charge);
            return;
        }
        hurt(game, pos, &effect);
    }
    write(game, entity, &before, &grid);
    kit::set_active(game, pos, state.active());
    let geiger = match state.output {
        ..=0 => "off",
        1..40 => "low",
        40..80 => "med",
        _ => "high",
    };
    if game.native_block_property(pos, "geiger").as_deref() != Some(geiger) {
        game.native_set_block_property(pos, "geiger", geiger);
    }
    machine::store(&mut entity.nbt, &state);
}

fn chance(game: &mut Game, chance: f32) -> bool {
    (kit::roll(game, 10_000) as f32) / 10_000.0 <= chance
}

/// `getRandCoord`: a place near the reactor that is not its own.
fn near(game: &mut Game, pos: [i32; 3], radius: i32) -> Option<[i32; 3]> {
    let at = pos.map(|c| c + kit::roll(game, 2 * radius as u32 + 1) as i32 - radius);
    (at != pos).then_some(at)
}

/// What a hot hull does to the world around it.
fn hurt(game: &mut Game, pos: [i32; 3], effect: &HullEffect) {
    match *effect {
        HullEffect::Explode => {}
        HullEffect::Melt {
            chance: part,
            radius,
        } => {
            if !chance(game, part) {
                return;
            }
            let Some(at) = near(game, pos, radius) else {
                return;
            };
            let state = game.level.block_state(game.host, at);
            let hard = state.and_then(|state| game.host.block_states().destroy_speed(state));
            if game.native_block(at) == "minecraft:air" {
                game.set_block(at, "minecraft:fire");
            } else if hard.is_some_and(|hard| hard <= -1.0) {
                // As the original has it: only what cannot be mined melts.
                game.set_block(at, "minecraft:lava");
                game.native_set_block_property(at, "level", "15");
            }
        }
        HullEffect::Radiate { hem, radius } => {
            let low = pos.map(|c| f64::from(c - radius));
            let high = pos.map(|c| f64::from(c + radius + 1));
            for entity in game
                .level
                .entities_in(game.host, low, high)
                .unwrap_or_default()
            {
                let damage = (kit::roll(game, 4) as f32 * hem) as i32;
                if damage > 0 && game.host.living(entity).is_some() {
                    entity.hurt(
                        game.host,
                        "inrustrialcraft_2:radiation",
                        damage as f32,
                        None,
                        None,
                    );
                }
            }
        }
        HullEffect::ClearAir {
            chance: part,
            radius,
        } => {
            if chance(game, part)
                && let Some(at) = near(game, pos, radius)
                && game.native_block(at) == "minecraft:water"
            {
                game.set_block(at, "minecraft:air");
            }
        }
        HullEffect::ClearBlocks {
            chance: part,
            radius,
        } => {
            if chance(game, part)
                && let Some(at) = near(game, pos, radius)
                && kit::burns(&game.native_block(at))
            {
                game.set_block(at, "minecraft:fire");
            }
        }
    }
}

struct ChamberBlock;

#[mod_api::horizon_part]
impl BlockPart for ChamberBlock {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let game = Game::new(host)?;
        let mut game = game.with_player(event.click.player, event.click.stack);
        if game.is_sneaking() {
            return None;
        }
        let reactor = beside(&game, event.click.pos, REACTOR).pop()?;
        game.open_menu(reactor, player)
            .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ChamberBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    /// A chamber stands by one reactor, or not at all.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        if let Some(mut game) = Game::new(host)
            && beside(&game, pos, REACTOR).len() != 1
        {
            let drops = game.block_drops(pos);
            game.set_block(pos, "minecraft:air");
            for drop in drops {
                game.pop_resource(pos, drop);
            }
        }
    }
}
