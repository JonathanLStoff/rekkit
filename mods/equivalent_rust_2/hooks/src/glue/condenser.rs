//! The energy condenser on the engine: its slots and stored EMC, the receive of EMC from the network,
//! the pull and grab of dropped items (shared with the alchemical chest), its gauge, its facing and its lid sounds.

use super::{density, furnaces, kit, net};
use ee2::condenser::{self, Condenser, GRAB_MAX, GRAB_MIN, PULL_RADIUS, SLOTS};
use ee2::item::{Item, Slots};
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, machine};

/// The two devices whose lids the viewers open and close.
const LIDS: [&str; 2] = [
    "equivalent_rust_2:energy_condenser",
    "equivalent_rust_2:alchemical_chest",
];

/// Whether the item is a block with a block entity: the condenser keeps those out.
pub(super) fn tile_block(game: &Game, id: &str) -> bool {
    if !game.is_block(id) {
        return false;
    }
    let mut name = Compound::default();
    name.insert("Name".into(), Tag::String(id.into()));
    let Some(state) = game.host.block_state_from_nbt(&name) else {
        return false;
    };
    game.host.block_states().has_block_entity(state) == Some(true)
}

/// `receiveEnergy` of the condenser: the EMC goes into its stored energy while there is a target.
pub(super) fn receive(game: &mut Game, pos: [i32; 3], amount: i32, simulate: bool) -> bool {
    let mut state: Condenser = net::load(game, pos);
    let slots = kit::slots(game, pos);
    let taken = state.receive(amount, simulate, &slots);
    if taken && !simulate {
        net::store(game, pos, &state);
    }
    taken
}

/// One server tick of the condenser: condense, absorb, then pull and grab when a ring is in.
/// The energy is read from the saved state at the start, so what the network put in between ticks stays.
fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut state = machine::load::<Condenser>(&entity.nbt).unwrap_or_default();
    let mut slots = furnaces::load(game, entity);
    let view: &Game = game;
    let valid = |item: &Item| !tile_block(view, item.id());
    state.tick(&mut slots, &valid);
    if condenser::attracts(&slots) {
        attract(game, pos, &mut slots, condenser::add);
    }
    density::condense_in(game, &mut slots, 1);
    let gauge = state.gauge(&slots);
    let latent = i32::try_from(state.latent()).unwrap_or(i32::MAX);
    if furnaces::store(game, entity, &slots) {
        furnaces::switch_rings(game, entity, &slots);
        machine::store(&mut entity.nbt, &state);
    }
    entity.data = vec![gauge, latent];
}

/// `doAttraction`: dropped items near `pos` move toward it, and those in the grab box go in through `insert`.
pub(super) fn attract(
    game: &mut Game,
    pos: [i32; 3],
    slots: &mut Slots,
    insert: fn(&mut Slots, Item) -> Option<Item>,
) {
    let centre = pos.map(|p| f64::from(p) + 0.5);
    let reach = pos.map(|p| f64::from(p) - PULL_RADIUS);
    let far = pos.map(|p| f64::from(p) + PULL_RADIUS);
    for entity in within(game, reach, far) {
        if game.host.item_entity(entity).is_none() {
            continue;
        }
        let Some(at) = entity.position(&*game.host) else {
            continue;
        };
        let Some(motion) = entity.velocity(&*game.host) else {
            continue;
        };
        let pull = condenser::pull(at, centre);
        entity.set_velocity(game.host, std::array::from_fn(|i| motion[i] + pull[i]));
    }
    let low = pos.map(|p| f64::from(p) + GRAB_MIN);
    let high = pos.map(|p| f64::from(p) + GRAB_MAX);
    for entity in within(game, low, high) {
        grab(game, entity, slots, insert);
    }
}

fn within(game: &Game, low: [f64; 3], high: [f64; 3]) -> Vec<EntityRef> {
    game.level
        .entities_in(game.host, low, high)
        .unwrap_or_default()
}

/// Moves one dropped item into the slots. Only what went in leaves the item; an item whose slots
/// cannot all be saved stays on the ground.
fn grab(
    game: &mut Game,
    entity: EntityRef,
    slots: &mut Slots,
    insert: fn(&mut Slots, Item) -> Option<Item>,
) {
    let Some(item) = game.host.item_entity(entity) else {
        return;
    };
    let Some(lying) = item.stack(game.host) else {
        // a dead item: the original discards it
        entity.discard(game.host);
        return;
    };
    let mut trial = slots.to_vec();
    let rest = insert(&mut trial, kit::seen(game, &lying));
    let kept = match &rest {
        None => None,
        Some(rest) => match kit::made(game, rest) {
            Some(stack) => Some(stack),
            None => return,
        },
    };
    if furnaces::engine_slots(game, &trial).is_none() {
        return;
    }
    match kept {
        None => {
            entity.discard(game.host);
        }
        Some(stack) => {
            if item.set_stack(game.host, stack).is_err() {
                return;
            }
        }
    }
    slots.clone_from_slice(&trial);
}

/// The lid sounds of the condenser and the alchemical chest: the first viewer opens, the last closes.
pub fn lid(host: &mut dyn ServerHost, event: &ModContainerViewersEvent<'_>) {
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    let mut game = Game::at(host, level);
    if !LIDS.contains(&game.native_block(event.pos).as_str()) {
        return;
    }
    let sound = match (event.previous, event.viewers) {
        (0, now) if now > 0 => "minecraft:block.chest.open",
        (before, 0) if before > 0 => "minecraft:block.chest.close",
        _ => return,
    };
    let at = event.pos.map(|p| f64::from(p) + 0.5);
    game.play_sound(sound, at, 0.5, 1.0);
}

/// `BlockElectric#onBlockPlacedBy` as the condenser and the chest keep it: the front looks at the player, from above or below too.
pub fn facing_player(
    level: &dyn LevelHost,
    event: &StateForPlacementEvent<'_>,
) -> Option<Option<BlockState>> {
    let pitch = event.context.pitch;
    let side = if pitch.abs() >= 65.0 {
        if pitch > 0.0 { "up" } else { "down" }
    } else {
        match (event.context.yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
            0 => "north",
            1 => "east",
            2 => "south",
            _ => "west",
        }
    };
    let states = level.block_states();
    Some(event.state.with(&states, "facing", side).ok())
}

/// The condenser's block entity: its tick, its screen and its facing.
struct CondenserBlock;

#[mod_api::horizon_part]
impl BlockPart for CondenserBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        facing_player(level, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CondenserBlock {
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
        // the target at (12, 6), then the 13 x 7 input grid in index order
        let mut places = vec![[12.0, 6.0]];
        for row in 0u8..7 {
            for col in 0u8..13 {
                places.push([12.0 + 18.0 * f32::from(col), 26.0 + 18.0 * f32::from(row)]);
            }
        }
        Some(kit::screen([255.0, 233.0], &places, [48.0, 154.0]))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let at = |i: usize| event.data.get(i).copied().unwrap_or(0);
        let (gauge, latent) = (at(0) as f32, at(1));
        let mut page = Page::new(
            event.draw,
            event.origin,
            "equivalent_rust_2:gui/condenser",
            [255.0, 233.0],
        );
        // the gauge: 102 wide, from the texture's row at y 234
        page.part([33.0, 9.0], [0.0, 234.0], [gauge, 10.0]);
        page.text(&latent.to_string(), [140.0, 10.0], LABEL);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let name = "energy_condenser";
    let entity = r.block_entity_type(name).blocks(&[name]).build();
    if let Err(error) = r.block_entity_part(&entity, CondenserBlock) {
        log::error!("equivalent_rust_2:{name}: {error:?}");
    }
    net::joins(r, &entity, net::Role::Condenser);
    let all: Vec<usize> = (0..SLOTS).collect();
    kit::container(r, name, SLOTS, [all.as_slice(); 3]);
}
