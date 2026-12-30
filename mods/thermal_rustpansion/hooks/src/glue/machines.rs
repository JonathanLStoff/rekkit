//! The four item machines: each keeps its slots in the engine's container, its `Machine` in the
//! block entity, ticks it on the server and takes RF from any side.

use super::keeps;
use super::screens;
use super::sides;
use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_core::side::Direction as Side;
use rekkit_core::util::XorShift64;
use rekkit_hooks::rf::{RF, RfReceiver, RfStore};
use rekkit_hooks::{Entity, Game, bridge, game, machine};
use std::collections::HashMap;
use thermal::augment;
use thermal::machine::{AugmentError, Kind, Machine, Step, TickInput, Tier};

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
pub(super) fn facing_toward(yaw: f32) -> &'static str {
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
    /// `ItemBlockMachine` placement: the placed machine takes the tier of its item.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(stack) = event.stack else {
            return;
        };
        let kind = self.0;
        let tier = keeps::tier_of(stack);
        if let Some(mut game) = Game::new(host) {
            game.native_with_mod_block_entity(event.pos, |entity| {
                machine::store(&mut entity.nbt, &Machine::new(kind, tier));
            });
        }
    }

    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let facing = facing_toward(event.context.yaw);
        Some(event.state.with(&states, "facing", facing).ok())
    }

    /// An augment in hand is installed into the machine; a refusal says why in chat.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if let Some(done) = super::tools::tool_click(host, event.click) {
            return Some(done);
        }
        let kind = self.0;
        use_augment(host, event, |game, pos, name| {
            let augment = augment::machine_augment(name).ok_or(AugmentError::NoEffect)?;
            let mut machine = sides::load(game, kind, pos);
            machine.install_augment(augment)?;
            game.native_with_mod_block_entity(pos, |other| {
                machine::store(&mut other.nbt, &machine)
            });
            Ok(())
        })
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let kind = self.0;
        if let Some(done) = take_augment(host, event, |game, pos| {
            let mut machine = sides::load(game, kind, pos);
            let removed = machine.remove_last_augment()?;
            let name = augment::machine_item(&removed)?.to_string();
            let give = augment::machine_drop(&removed).is_some();
            game.native_with_mod_block_entity(pos, |other| {
                machine::store(&mut other.nbt, &machine)
            });
            Some((name, give))
        }) {
            return Some(done);
        }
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

    /// The broken machine drops one item of its tier (the block's loot table is empty); the installed
    /// augments come out with it, one item each.
    fn pre_remove_side_effects(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if host.is_client_side() {
            return;
        }
        let machine = sides::from_nbt(self.0, &event.entity.nbt);
        if let Some((name, _)) = KINDS.iter().find(|(_, kind)| *kind == self.0)
            && let Some(stack) = machine_item(name, machine.tier())
        {
            event.drops.push(stack);
        }
        for installed in &machine.augments {
            if let Some(stack) = augment::machine_drop(installed).and_then(drop_of) {
                event.drops.push(stack);
            }
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(screens::sheet(self.0)))
    }

    /// The engine gives a press on a block's own screen to the block, and the button to the menu.
    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if event.right {
            return None;
        }
        screens::side_click(event.at).or_else(|| screens::redstone_click(event.at))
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
            .and_then(|id| id.strip_prefix("thermal_rustpansion:"))
        else {
            return;
        };
        if let Some((_, kind)) = KINDS.iter().find(|(block, _)| *block == name) {
            event.may_place &= !refuses(*kind, event.slot);
        }
    }
}

/// The item machines' side buttons: a left click cycles that face, if the reconfig augment is in.
pub struct SideButtons;

#[mod_api::horizon_part]
impl MenuPart for SideButtons {
    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let face = screens::side_face(event.context.id);
        if face.is_none() && event.context.id != screens::REDSTONE_ID {
            return;
        }
        let Some(pos) = event.context.pos else {
            return;
        };
        let Some(player) = host.player(event.context.player) else {
            return;
        };
        let Some(level) = player.level(host) else {
            return;
        };
        let block = level.block(host, pos).map(|key| key.id(host));
        let Some(kind) = block
            .as_deref()
            .and_then(|id| id.strip_prefix("thermal_rustpansion:"))
            .and_then(|name| KINDS.iter().find(|(block, _)| *block == name))
            .map(|(_, kind)| *kind)
        else {
            return;
        };
        let Some(other) = event.entity.as_deref_mut() else {
            return;
        };
        let mut machine = sides::from_nbt(kind, &other.nbt);
        match face {
            Some(face) if machine.flags.reconfig_sides => {
                machine.cycle_side(Side::ALL[face]);
            }
            None if machine.flags.redstone_control => machine.redstone = machine.redstone.next(),
            _ => return,
        }
        machine::store(&mut other.nbt, &machine);
    }
}

/// Makes the item `name` (without the namespace) known to `drop_of`: a removed block's hook cannot look
/// an item up, so one that nothing has touched since the game started would drop nothing.
pub(super) fn droppable(r: &mut dyn Registrar, name: &str) {
    let id = format!("thermal_rustpansion:{name}");
    let key = r.item_key(&id);
    game::remember(&id, key);
}

/// One item stack of the item `id` (a name without the namespace), if the engine knows it.
pub fn drop_of(id: &str) -> Option<ItemStack> {
    let full = format!("thermal_rustpansion:{id}");
    let key = game::known_key(&full)?;
    let item = game::Stack {
        item: full,
        count: 1,
        damage: 0,
        extra: None,
    };
    game::build(key, &item)
}

/// The machine item a broken machine `name` of `tier` drops: its tier, and the upgrade's display name.
pub(super) fn machine_item(name: &str, tier: Tier) -> Option<ItemStack> {
    let mut stack = drop_of(name)?;
    keeps::with_tier(&mut stack, tier);
    if let Some(display) = keeps::display_name(&format!("thermal_rustpansion:{name}"), tier) {
        bridge::set_custom_data(&mut stack, &HashMap::new(), Some(display.as_str()));
    }
    Some(stack)
}

/// A click with an augment in hand: `install` puts it into the block at the click and saves the
/// block, or refuses. A used augment leaves the hand (not in creative); a refusal is said in chat.
/// None when the item in hand is not an augment, so the block's other rules still run.
pub fn use_augment(
    host: &mut dyn ServerHost,
    event: &UseItemOnEvent<'_>,
    install: impl FnOnce(&mut Game, [i32; 3], &str) -> Result<(), AugmentError>,
) -> Option<InteractionResult> {
    if event.click.hand != Hand::Main {
        return None;
    }
    let held = event.click.stack?;
    let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
    let id = game.item_id(held.item());
    let name = id.strip_prefix("thermal_rustpansion:")?;
    if !name.starts_with("augment_") {
        return None;
    }
    match install(&mut game, event.click.pos, name) {
        Ok(()) => {
            game.consume_held();
            Some(InteractionResult::Success)
        }
        Err(error) => {
            game.native_chat(refusal(error));
            Some(InteractionResult::Fail)
        }
    }
}

/// A sneak click with an empty main hand takes the block's last augment out. `take` removes it, saves
/// the block and returns the item's name with whether to give it: a default gives none, since a new
/// block starts with it again, so a break and a place would make one for free. None from `take`
/// means no augment is installed. Says in chat which one came out. None when the click is not a
/// sneak with an empty hand, so the screen still opens.
pub(super) fn take_augment(
    host: &mut dyn ServerHost,
    event: &UseWithoutItemEvent<'_>,
    take: impl FnOnce(&mut Game, [i32; 3]) -> Option<(String, bool)>,
) -> Option<InteractionResult> {
    let click = event.click;
    if click.hand != Hand::Main || click.stack.is_some() {
        return None;
    }
    let mut game = Game::new(host)?.with_player(click.player, None);
    if !game.is_sneaking() {
        return None;
    }
    match take(&mut game, click.pos) {
        Some((name, give)) => {
            if give {
                game.give(&game::Stack {
                    item: format!("thermal_rustpansion:{name}"),
                    count: 1,
                    damage: 0,
                    extra: None,
                });
            }
            game.native_chat(&format!("Took out {name}."));
        }
        None => game.native_chat("No augment is installed."),
    }
    Some(InteractionResult::Success)
}

/// Why an augment will not go into a block, in one line of chat.
pub fn refusal(error: AugmentError) -> &'static str {
    match error {
        AugmentError::NoEffect => "This augment does not work in this block.",
        AugmentError::TierTooLow => "This block's tier is too low for that augment.",
        AugmentError::Duplicate => "That augment is already installed.",
        AugmentError::ChainBroken => "An augment it needs is not installed yet.",
        AugmentError::SlotsFull => {
            "No augment slot is free. Sneak and click with an empty hand to take one out."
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
    let scaled_energy = screens::px(energy.stored_rf, energy.capacity_rf, screens::ENERGY_PX);
    entity.data = screens::with_sides(
        vec![
            scaled_energy,
            machine.progress_scaled(24) as i32,
            machine.speed_scaled(16) as i32,
        ],
        machine.sides,
        machine.flags.reconfig_sides,
    );
    entity.data.push(screens::redstone_data(
        machine.flags.redstone_control,
        machine.redstone,
    ));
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
    for id in augment::item_ids() {
        droppable(r, id);
    }
    for (name, kind) in KINDS {
        droppable(r, name);
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, MachineBlock(kind)) {
            log::error!("thermal_rustpansion:{name}: {error:?}");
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
        r.menu_part(&format!("thermal_rustpansion:slots_{slots}"), SlotRules);
    }
    for slots in [3, 5, 6] {
        r.menu_part(&format!("thermal_rustpansion:slots_{slots}"), SideButtons);
    }
}
