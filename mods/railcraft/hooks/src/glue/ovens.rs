//! The coke oven, the blast furnace and the steam oven. Every block keeps a block entity with its
//! link; the master of the structure runs the tick, and the blocks show its items, tanks and screen.

use super::owner;
use super::{machines, screens, structures};
use mod_api::*;
use rail::factory::{self, BlastFurnace, CokeOven, Pile, Slot, SteamOven};
use rekkit_hooks::{Entity, Game, machine};

/// Coke oven: 64000 mB of creosote.
const COKE_CAPACITY: u32 = 64_000;
/// Steam oven: 8000 mB of steam.
const STEAM_CAPACITY: u32 = 8_000;
/// One bucket or bottle of creosote.
const CONTAINER_MB: f32 = 1_000.0;
const CREOSOTE: &str = "railcraft:creosote";
const STEAM: &str = "railcraft:steam";
/// The original's `machine.steamburst` is not a game sound; this is the closest vanilla one, the hiss
/// of steam.
const STEAM_BURST: &str = "minecraft:block.fire.extinguish";
const STEAM_IN: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 7, 8];
const STEAM_OUT: &[usize] = &[9, 10, 11, 12, 13, 14, 15, 16, 17];
const STEAM_ALL: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17];

#[derive(Clone, Copy)]
enum Oven {
    Coke,
    Blast,
    Steam,
}

impl Oven {
    const ALL: [(&'static str, Oven); 3] = [
        ("coke_oven", Oven::Coke),
        ("blast_furnace", Oven::Blast),
        ("steam_oven", Oven::Steam),
    ];

    fn block(self) -> &'static str {
        match self {
            Oven::Coke => "coke_oven",
            Oven::Blast => "blast_furnace",
            Oven::Steam => "steam_oven",
        }
    }

    fn sheet(self) -> &'static screens::Sheet {
        screens::sheet(self.block()).expect("every oven has a screen row")
    }

    /// The slots reached from below, from above and from the four sides.
    fn sides(self) -> [&'static [usize]; 3] {
        match self {
            Oven::Coke => [&[3], &[0], &[1, 2]],
            Oven::Blast => [&[1], &[0], &[2]],
            Oven::Steam => [STEAM_OUT, STEAM_IN, STEAM_OUT],
        }
    }

    /// Whether `slot` is one a player or a hopper may only take from.
    fn output(self, slot: usize) -> bool {
        match self {
            Oven::Coke => slot == factory::COKE_OUTPUT,
            Oven::Blast => slot == factory::BLAST_OUTPUT,
            Oven::Steam => slot >= 9,
        }
    }
}

fn coke_slots(side: Option<Direction>) -> &'static [usize] {
    match side {
        Some(Direction::Down) => &[3],
        Some(Direction::Up) => &[0],
        Some(_) => &[1, 2],
        None => &[0, 1, 2, 3],
    }
}

fn blast_slots(side: Option<Direction>) -> &'static [usize] {
    match side {
        Some(Direction::Down) => &[1],
        Some(Direction::Up) => &[0],
        Some(_) => &[2],
        None => &[0, 1, 2],
    }
}

fn steam_slots(side: Option<Direction>) -> &'static [usize] {
    match side {
        Some(Direction::Up) => STEAM_IN,
        Some(_) => STEAM_OUT,
        None => STEAM_ALL,
    }
}

fn one_tank(_: Option<Direction>) -> &'static [usize] {
    &[0]
}

/// The steam oven's facing from the player, as `BlockElectric#onBlockPlacedBy` gives it.
pub fn facing_toward(yaw: f32) -> &'static str {
    match (yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
        0 => "north",
        1 => "east",
        2 => "south",
        _ => "west",
    }
}

/// Moves one empty bucket or bottle in slot 3 to a creosote one in slot 2, taking 1000 mB from the
/// tank. Nothing moves when slot 2 has no room, so neither the liquid nor the item is lost.
fn fill_containers(game: &Game, slots: &mut [Slot], tank: &mut f32) {
    let Some(empty) = slots[3].as_ref() else {
        return;
    };
    let full = match empty.id.as_str() {
        "minecraft:bucket" => "railcraft:creosote_bucket",
        "minecraft:glass_bottle" => "railcraft:creosote_bottle",
        _ => return,
    };
    if *tank < CONTAINER_MB {
        return;
    }
    let room = match &slots[2] {
        None => true,
        Some(made) => made.id == full && made.extra == empty.extra && made.count < made.most,
    };
    if !room {
        return;
    }
    let made = Pile {
        id: full.to_string(),
        count: 1,
        most: machines::stack_size(game, full),
        extra: empty.extra.clone(),
    };
    *tank -= CONTAINER_MB;
    if let Some(empty) = slots[3].as_mut() {
        empty.count -= 1;
        if empty.count == 0 {
            slots[3] = None;
        }
    }
    match slots[2].as_mut() {
        Some(made_slot) => made_slot.count += 1,
        None => slots[2] = Some(made),
    }
}

/// Each tick of a coke oven, from the master only.
fn tick_coke(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let Some(link) = structures::own(&entity.nbt).filter(|link| link.master == pos) else {
        return;
    };
    let clock = game.game_time();
    let mut state = machine::load::<CokeOven>(&entity.nbt).unwrap_or_default();
    let mut slots = machines::piles(game, &entity.items);
    let before = slots.clone();
    let mut creosote = machines::tank_mb(&entity.nbt, COKE_CAPACITY);
    if clock % 8 == 0 {
        fill_containers(game, &mut slots, &mut creosote);
    }
    let out = {
        let mut world = machines::Asked(&mut *game);
        state.tick(clock, &mut slots, &mut creosote, &mut world)
    };
    machines::write_back(game, &before, &slots, &mut entity.items);
    machines::eject(game, pos, &out);
    machines::set_tank_mb(&mut entity.nbt, CREOSOTE, creosote, COKE_CAPACITY);
    if out.lit_changed {
        let lit = if state.cooking { "true" } else { "false" };
        structures::show(game, &link, "lit", lit);
    }
    let fluid = if creosote >= 1.0 { 3 } else { 0 };
    entity.data = vec![
        if state.cooking { 12 } else { 0 },
        state.scaled(20) as i32,
        fluid,
        machines::height(creosote, COKE_CAPACITY, 47.0),
    ];
    machine::store(&mut entity.nbt, &state);
}

/// Each tick of a blast furnace, from the master only.
fn tick_blast(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let Some(link) = structures::own(&entity.nbt).filter(|link| link.master == pos) else {
        return;
    };
    let clock = game.game_time();
    let mut state = machine::load::<BlastFurnace>(&entity.nbt).unwrap_or_default();
    let mut slots = machines::piles(game, &entity.items);
    let before = slots.clone();
    let out = {
        let mut world = machines::Asked(&mut *game);
        state.tick(clock, &mut slots, &mut world)
    };
    machines::write_back(game, &before, &slots, &mut entity.items);
    machines::eject(game, pos, &out);
    let burning = state.burn > 0;
    structures::lava(game, &link, burning);
    if out.lit_changed {
        structures::show(game, &link, "lit", if burning { "true" } else { "false" });
    }
    entity.data = vec![state.flame(12) as i32, state.scaled(24) as i32];
    machine::store(&mut entity.nbt, &state);
}

/// Each tick of a steam oven, from the master only.
fn tick_steam(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    if structures::own(&entity.nbt).is_none_or(|link| link.master != pos) {
        return;
    }
    let clock = game.game_time();
    let mut state = machine::load::<SteamOven>(&entity.nbt).unwrap_or_default();
    let mut slots = machines::piles(game, &entity.items);
    let before = slots.clone();
    let mut steam = machines::tank_mb(&entity.nbt, STEAM_CAPACITY);
    let out = {
        let mut world = machines::Asked(&mut *game);
        state.tick(clock, &mut slots, &mut steam, &mut world)
    };
    machines::write_back(game, &before, &slots, &mut entity.items);
    machines::eject(game, pos, &out);
    if out.sound.is_some() {
        machines::sound(game, pos, STEAM_BURST);
    }
    machines::set_tank_mb(&mut entity.nbt, STEAM, steam, STEAM_CAPACITY);
    let fluid = if steam >= 1.0 { 2 } else { 0 };
    entity.data = vec![
        fluid,
        machines::height(steam, STEAM_CAPACITY, 47.0),
        state.scaled(49) as i32,
    ];
    machine::store(&mut entity.nbt, &state);
}

/// The block of one of the three ovens.
#[derive(Clone, Copy)]
struct OvenBlock(Oven);

#[mod_api::horizon_part]
impl BlockPart for OvenBlock {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        owner::placed(host, event);
    }

    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        if !matches!(self.0, Oven::Steam) {
            return None;
        }
        let states = level.block_states();
        let facing = facing_toward(event.context.yaw);
        Some(event.state.with(&states, "facing", facing).ok())
    }

    fn on_place(&self, _: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        machines::changed(event.dimension, [x, y, z]);
        Flow::Continue
    }

    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        machines::changed(event.dimension, [x, y, z]);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        structures::click(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        structures::open_empty(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for OvenBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        match self.0 {
            Oven::Coke => machines::ticked(host, event, tick_coke),
            Oven::Blast => machines::ticked(host, event, tick_blast),
            Oven::Steam => machines::ticked(host, event, tick_steam),
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(self.0.sheet()))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        screens::draw(self.0.sheet(), event);
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        self.0.output(event.slot as usize).then_some(false)
    }
}

/// The player's own slots in the machine menus: an output takes nothing from the player.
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
            .and_then(|id| id.strip_prefix("railcraft:"))
        else {
            return;
        };
        let oven = Oven::ALL
            .iter()
            .find(|(block, _)| *block == name)
            .map(|(_, oven)| *oven);
        if let Some(oven) = oven {
            event.may_place &= !oven.output(event.slot);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for menu in [
        "railcraft:slots_3",
        "railcraft:slots_4",
        "railcraft:slots_18",
    ] {
        r.menu_part(menu, SlotRules);
    }
    for (name, oven) in Oven::ALL {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, OvenBlock(oven)) {
            log::error!("railcraft:{name}: {error:?}");
        }
        let block = r.block_key(&super::id(name));
        let [below, above, around] = oven.sides();
        let sides: [&[usize]; 3] = [below, above, around];
        screens::container(r, name, oven.sheet(), sides);
        match oven {
            Oven::Coke | Oven::Steam => {
                let (capacity, fluid) = if matches!(oven, Oven::Coke) {
                    (COKE_CAPACITY, CREOSOTE)
                } else {
                    (STEAM_CAPACITY, STEAM)
                };
                let mut own = ModFluidTanks::default();
                own.tanks = vec![capacity as i32];
                own.inputs = vec![0];
                own.outputs = vec![0];
                own.filters = vec![vec![fluid.to_string()]];
                own.faces = std::array::from_fn(|_| vec![0]);
                r.block_fluids(&block, own);
                structures::offer_fluids(r, &entity, one_tank);
            }
            Oven::Blast => {}
        }
        let items: fn(Option<Direction>) -> &'static [usize] = match oven {
            Oven::Coke => coke_slots,
            Oven::Blast => blast_slots,
            Oven::Steam => steam_slots,
        };
        structures::offer_items(r, &entity, items);
    }
}
