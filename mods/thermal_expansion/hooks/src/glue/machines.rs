//! The four item machines: each keeps its slots in the engine's container, its `Machine` in the
//! block entity, ticks it on the server and takes RF from any side.

use super::screens;
use super::sides;
use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_core::util::XorShift64;
use rekkit_hooks::rf::{RF, RfReceiver, RfStore};
use rekkit_hooks::{Entity, Game, machine};
use thermal::machine::{Kind, Machine, Step, TickInput};

/// The machine blocks, by name, and their kind.
pub const KINDS: [(&str, Kind); 4] = [
    ("furnace", Kind::Furnace),
    ("pulverizer", Kind::Pulverizer),
    ("sawmill", Kind::Sawmill),
    ("smelter", Kind::Smelter),
];

/// One machine block, of one kind.
pub struct MachineBlock(pub Kind);

/// The front of the block faces the placer (the same yaw rule as the other mods' machines).
fn facing_toward(yaw: f32) -> &'static str {
    match (yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
        0 => "north",
        1 => "east",
        2 => "south",
        _ => "west",
    }
}

/// Whether a player may put something into `slot` by hand: outputs and the charge slot take nothing.
fn refuses(kind: Kind, slot: usize) -> bool {
    let spec = kind.spec();
    spec.output_slots.contains(&slot) || slot == spec.charge_slot
}

#[mod_api::horizon_part]
impl BlockPart for MachineBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let facing = facing_toward(event.context.yaw);
        Some(event.state.with(&states, "facing", facing).ok())
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        if Game::at(host, level)
            .with_player(event.click.player, None)
            .is_sneaking()
        {
            return None;
        }
        Game::at(host, level)
            .open_menu(event.click.pos, player)
            .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for MachineBlock {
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
        Some(screens::screen(screens::sheet(self.0)))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        screens::draw(screens::sheet(self.0), event);
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        refuses(self.0, event.slot as usize).then_some(false)
    }
}

/// The machine's own menu rules: the player's items go into inputs only.
pub struct SlotRules;

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        let (MenuContainer::Main, Some(pos)) = (event.container, event.context.pos) else {
            return;
        };
        let player = event.context.player.and_then(|id| host.player(id));
        let level = player.and_then(|player| player.level(host));
        let block = level
            .and_then(|level| level.block(host, pos))
            .map(|key| key.id(host));
        let Some(name) = block
            .as_deref()
            .and_then(|id| id.strip_prefix("thermal_expansion:"))
        else {
            return;
        };
        if let Some((_, kind)) = KINDS.iter().find(|(block, _)| *block == name) {
            event.may_place &= !refuses(*kind, event.slot);
        }
    }
}

/// One server tick of a machine. Its slots are the engine's container: they are copied in, the
/// tick and the auto transfers work on the copy, and only the changed ones are written back.
fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: Kind) {
    let mut machine = sides::from_nbt(kind, &entity.nbt);
    let before: Vec<Option<Held>> = entity
        .items
        .iter()
        .map(|item| item.as_ref().map(|item| sides::held_of(game, item)))
        .collect();
    machine.inventory.slots = before.clone();
    let recipe = sides::recipe(game, &machine);
    let powered = game.native_neighbor_signal(pos) > 0;
    let clock = game.game_time();
    let start_check = clock % 8 == 0;
    let seed = clock.unsigned_abs()
        ^ (u64::from(pos[0] as u32) << 40)
        ^ (u64::from(pos[1] as u32) << 20)
        ^ u64::from(pos[2] as u32);
    let mut rng = XorShift64::new(seed);
    let input = TickInput {
        powered,
        start_check,
        recipe: recipe.as_ref(),
    };
    let step = machine.tick(input, &mut rng);
    if step == Step::Finished || (step == Step::Idle && start_check) {
        sides::auto_output(game, pos, &mut machine);
        sides::auto_input(game, pos, &mut machine);
    }
    for (slot, (was, now)) in before.iter().zip(&machine.inventory.slots).enumerate() {
        if was == now {
            continue;
        }
        let Some(item) = entity.items.get_mut(slot) else {
            continue;
        };
        match now {
            None => *item = None,
            Some(held) => {
                if let Some(made) = sides::engine_stack(game, held) {
                    *item = Some(made);
                }
            }
        }
    }
    // The items live in the container only: nothing of them stays in the machine's state.
    for slot in machine.inventory.slots.iter_mut() {
        *slot = None;
    }
    let active = machine.is_active();
    let shown = game.native_block_property(pos, "active").as_deref() == Some("true");
    if shown != active {
        game.native_set_block_property(pos, "active", if active { "true" } else { "false" });
    }
    let energy = machine.energy;
    let scaled_energy = match energy.capacity_rf {
        0 => 0,
        capacity => energy.stored_rf * 100 / capacity,
    };
    entity.data = vec![
        scaled_energy as i32,
        machine.progress_scaled(24) as i32,
        machine.speed_scaled(16) as i32,
    ];
    machine::store(&mut entity.nbt, &machine);
}

/// The RF a machine takes in. Machines never give RF out.
struct Power {
    kind: Kind,
    at: BlockSide,
}

impl RfReceiver for Power {
    fn store(&self, host: &mut dyn ServerHost) -> RfStore {
        let kind = self.kind;
        Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |other| {
                let energy = sides::from_nbt(kind, &other.nbt).energy;
                RfStore {
                    stored: energy.stored_rf,
                    capacity: energy.capacity_rf,
                    max_receive: energy.max_receive_rf,
                    max_extract: 0,
                }
            })
            .unwrap_or_default()
    }

    fn receive_rf(&self, host: &mut dyn ServerHost, rf: u64, simulate: bool) -> u64 {
        let kind = self.kind;
        Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |other| {
                let mut machine: Machine = sides::from_nbt(kind, &other.nbt);
                let energy = &mut machine.energy;
                let take = rf
                    .min(energy.max_receive_rf)
                    .min(energy.capacity_rf.saturating_sub(energy.stored_rf));
                if !simulate && take > 0 {
                    energy.stored_rf += take;
                    machine::store(&mut other.nbt, &machine);
                }
                take
            })
            .unwrap_or(0)
    }

    fn extract_rf(&self, _: &mut dyn ServerHost, _: u64, _: bool) -> u64 {
        0
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in KINDS {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, MachineBlock(kind)) {
            log::error!("thermal_expansion:{name}: {error:?}");
        }
        screens::container(r, name, kind);
        r.block_entity_capability_before_game(&ITEMS, &entity, move |host, at| {
            sides::provide(kind, host, at)
        });
        r.block_entity_capability(&RF, &entity, move |_, at| {
            Some(Box::new(Power { kind, at }))
        });
    }
    for slots in screens::MENUS {
        r.menu_part(&format!("thermal_expansion:slots_{slots}"), SlotRules);
    }
}
