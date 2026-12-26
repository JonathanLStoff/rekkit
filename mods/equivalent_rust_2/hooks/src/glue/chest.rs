//! The alchemical chest on the engine: its contents as switches (repair, attraction, interdiction),
//! the repair pass, the pull and grab of items, its light, facing and screen. It keeps no energy
//! and pushes nothing: the interdiction is the light, and the push belongs to the placed torch.

use super::{condenser, density, furnaces, kit};
use ee2::charge;
use ee2::chest::{self, Chest, SHOWN, SLOTS};
use ee2::item::Item;
use mod_api::*;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Entity, Game, machine};

/// One server tick: the switches from the contents, then repair and pull.
fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut state = machine::load::<Chest>(&entity.nbt).unwrap_or_default();
    let mut slots = furnaces::load(game, entity);
    let flags = chest::flags(
        slots
            .iter()
            .flatten()
            .map(|item| (item.id(), u32::from(item.stack.damage))),
    );
    kit::set_flag(game, pos, "interdicting", flags.interdiction);
    if flags.repair && chest::repair_due(&mut state.repair_timer) {
        repair(&mut slots);
    }
    if flags.attraction {
        condenser::attract(game, pos, &mut slots, chest::add);
    }
    density::condense_in(game, &mut slots, 0);
    if furnaces::store(game, entity, &slots) {
        furnaces::switch_rings(game, entity, &slots);
        machine::store(&mut entity.nbt, &state);
    }
}

/// `doRepair`: every damaged, uncharged item in the chest gets one point back.
fn repair(slots: &mut [Option<Item>]) {
    for item in slots.iter_mut().flatten() {
        let charged = charge::kind(item.id()).is_some();
        if chest::mends(u32::from(item.stack.damage), item.max_damage, charged) {
            item.stack.damage -= 1;
        }
    }
}

/// The chest's block entity: its facing, its tick and its screen.
struct ChestBlock;

#[mod_api::horizon_part]
impl BlockPart for ChestBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        condenser::facing_player(level, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ChestBlock {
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
        // eight rows of thirteen from (12, 5), 18 apart; the last nine slots have no place on the screen
        let mut places = Vec::with_capacity(SHOWN);
        for row in 0u8..8 {
            for col in 0u8..13 {
                places.push([12.0 + 18.0 * f32::from(col), 5.0 + 18.0 * f32::from(row)]);
            }
        }
        let mut screen = kit::screen([255.0, 230.0], &places, [48.0, 152.0]);
        screen.slots.resize(SLOTS, None);
        Some(screen)
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        Page::new(
            event.draw,
            event.origin,
            "equivalent_rust_2:gui/alchest",
            [255.0, 230.0],
        );
    }
}

pub fn register(r: &mut dyn Registrar) {
    let name = "alchemical_chest";
    let entity = r.block_entity_type(name).blocks(&[name]).build();
    if let Err(error) = r.block_entity_part(&entity, ChestBlock) {
        log::error!("equivalent_rust_2:{name}: {error:?}");
    }
    let all: Vec<usize> = (0..SLOTS).collect();
    kit::container(r, name, SLOTS, [all.as_slice(); 3]);
}
