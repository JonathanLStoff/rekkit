//! The arcane bore in the game: standing on its base, turning, its two slots, and whether it runs.
//!
//! The state's `wand` follows the slot, so that the box grows with it. Whether it runs is in the entity's `data`,
//! which is not saved, and goes to the clients as [`RUNNING`] for the head.

use std::sync::{PoisonError, RwLock};

use mod_api::*;
use rekkit_hooks::Game;
use tc::arcane_bore::{
    BLOCK, FACING, HUNG, INVENTORY, PICKAXE_SLOT, PICKAXES, PLACES, SCREEN, SLOTS, WAND, WAND_ITEM,
    WAND_SLOT, Wear, base_pos, beside, powered, steep, takes, tools_ready, toward, turns,
};
use tc::arcane_bore_base;
use tc::crystal_cluster::facing_name;
use tc::items::wand_vis::CastingWand;

use super::arcane_bore_base::{clicked, turn};
use super::arcane_bore_dig::{self, Bore as DiggingBore, side_named};

/// In the update tag: 1 while it has power and two good tools.
pub const RUNNING: &str = "running";

/// The items of `#minecraft:pickaxes`: `can_place_item` has no host to ask.
static PICKAXE_ITEMS: RwLock<Vec<ItemKey>> = RwLock::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, Bore);
    let entity = r.block_entity_type("arcane_bore");
    let entity = entity.blocks(&["arcane_bore"]).build();
    let wand = r.item_key(WAND_ITEM);
    if let Err(error) = r.block_entity_part(&entity, BoreEntity { wand }) {
        log::error!("{BLOCK}: {error:?}");
    }
    let wand = r.item_key(WAND_ITEM);
    r.menu_part(BLOCK, BoreEntity { wand });
    let all: Vec<usize> = (0..SLOTS).collect();
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            faces: std::array::from_fn(|_| all.clone()),
            inputs: all.clone(),
            outputs: all,
            menu: Some(BLOCK.into()),
        },
    );
    for wand in CastingWand::ALL {
        let item = r.item_key(wand.id());
        r.item_part(item, OnBore);
    }
}

/// `tags_updated`, on both sides.
pub fn data_changed(host: &dyn Host) {
    let tags = host.tags();
    let key = Identifier::parse(PICKAXES).ok();
    let key = key.and_then(|id| tags.key(&id));
    if let Some(items) = key.and_then(|key| tags.items(key)) {
        let mut known = PICKAXE_ITEMS
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        *known = items;
    }
}

fn is_base(level: &(impl LevelHost + ?Sized), pos: [i32; 3]) -> bool {
    let state = level.block_state(pos);
    state.and_then(|state| level.state_block(state)) == Some(arcane_bore_base::BLOCK)
}

/// Whether the bore `state` has its base; `None` where that is not loaded.
fn holds(level: &(impl LevelHost + ?Sized), pos: BlockPos, state: BlockState) -> Option<bool> {
    let hung = level.state_property(state, HUNG) == Some("true");
    let base = base_pos([pos.x, pos.y, pos.z], hung);
    level.is_loaded(base).then(|| is_base(level, base))
}

struct Bore;

#[mod_api::horizon_part]
impl BlockPart for Bore {
    /// Dust turns to its four sides (`BlockWoodenDevice#canConnectRedstone`), so that it powers the bore.
    fn should_redstone_wire_connect_to(
        &self,
        _: &dyn LevelHost,
        event: &mut ShouldRedstoneWireConnectToEvent,
    ) {
        event.connected = event.direction.is_some();
    }

    /// Only on the top or bottom of a base (`BlockWoodenDeviceItem:83-92`).
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let context = &event.context;
        let hung = match context.face {
            Direction::Up => false,
            Direction::Down => true,
            _ => return Some(None),
        };
        let BlockPos { x, y, z } = context.pos;
        if !is_base(level, base_pos([x, y, z], hung)) {
            return Some(None);
        }
        let states = level.block_states();
        let side = facing_name(toward(context.yaw));
        let state = event.state.with(&states, FACING, side).ok();
        let hung = if hung { "true" } else { "false" };
        Some(state.and_then(|state| state.with(&states, HUNG, hung).ok()))
    }

    /// Only here is it known where the player stands, which the rule for a steep look needs.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let feet = event.placer.and_then(|placer| placer.position(&*host));
        if let Some(side) = feet.and_then(|feet| steep(feet, event.pos)) {
            let mut game = Game::at(host, event.level);
            game.native_set_block_property(event.pos, FACING, facing_name(side));
        }
    }

    /// A command that names no `hung` may still have put it under a base.
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        let pos = [x, y, z];
        if holds(level, event.pos, event.state) == Some(false)
            && is_base(level, base_pos(pos, true))
            && let Some(state) = level.state_with_property(event.state, HUNG, "true")
        {
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            level.set_block(pos, state, flags);
        }
        Flow::Continue
    }

    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        holds(level, event.pos, event.state)
    }

    /// Air makes the game break the bore; its container drops the tools.
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let BlockPos { x, y, z } = event.pos;
        // Asked before it is in the world too: `can_survive` answers for that.
        let placed = level.block_state([x, y, z])?;
        if placed.block() != event.state.block()
            || holds(level, event.pos, event.state) != Some(false)
        {
            return None;
        }
        level.block_state_id("minecraft:air")
    }
}

/// A casting wand used on a bore (`ItemWandCasting#onItemUseFirst:191-198`). It never opens the screen, whether it
/// turns the bore or not.
struct OnBore;

#[mod_api::horizon_part]
impl ItemPart for OnBore {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let level = host.level(click.dimension.key().id())?;
        let mut game = Game::at(host, level);
        if game.native_block(click.pos) != BLOCK {
            return None;
        }
        let side = clicked(click)?;
        let hung = game.native_block_property(click.pos, HUNG).as_deref() == Some("true");
        let front = game.native_block(beside(click.pos, side));
        let free = matches!(
            front.as_str(),
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
        );
        if !turns(side, hung, free) {
            return Some(InteractionResult::Consume);
        }
        turn(&mut game, click.pos, FACING, side, click.player);
        arcane_bore_dig::turned(click.dimension.key().id(), click.pos);
        Some(InteractionResult::SuccessServer)
    }
}

struct BoreEntity {
    wand: ItemKey,
}

impl BoreEntity {
    fn takes(&self, slot: usize, item: ItemKey) -> bool {
        let pickaxes = PICKAXE_ITEMS.read().unwrap_or_else(PoisonError::into_inner);
        takes(slot, item == self.wand, pickaxes.contains(&item))
    }

    /// The wear of the tool in a slot; a command can put anything there, which does not count.
    fn wear(&self, host: &dyn Host, items: &[Option<ItemStack>], slot: usize) -> Option<Wear> {
        let stack = items.get(slot)?.as_ref()?;
        self.takes(slot, stack.item()).then(|| Wear {
            damage: stack.damage(),
            max: host.max_damage(stack.item()).unwrap_or(0),
        })
    }
}

#[mod_api::horizon_part]
impl BlockPart for BoreEntity {}

#[mod_api::horizon_part]
impl MenuPart for BoreEntity {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place &= self.takes(event.slot, event.stack.item());
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BoreEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let (level, pos) = (game.level, event.pos);
        let wand = self.wear(&*game.host, &event.entity.items, WAND_SLOT);
        let pickaxe = self.wear(&*game.host, &event.entity.items, PICKAXE_SLOT);
        let has_wand = if wand.is_some() { "true" } else { "false" };
        game.native_set_block_property(pos, WAND, has_wand);

        let hung = game.native_block_property(pos, HUNG).as_deref() == Some("true");
        let running = tools_ready(wand, pickaxe)
            && powered(
                level.has_neighbor_signal(&*game.host, pos),
                level.has_neighbor_signal(&*game.host, base_pos(pos, hung)),
            );
        let facing = side_named(game.native_block_property(pos, FACING).as_deref());
        let bore = DiggingBore {
            pos,
            facing: facing.unwrap_or(rekkit_core::side::Direction::Up),
            hung,
            running,
            tools: [wand.is_some(), pickaxe.is_some()],
        };
        let running = i32::from(running);
        // The first number is `running`, the rest is what the digging remembers.
        let mut memory = event.entity.data.get(1..).unwrap_or_default().to_vec();
        let worked = arcane_bore_dig::tick(&mut game, &bore, &mut event.entity.items, &mut memory);
        let switched = event.entity.data.first() != Some(&running);
        if worked || switched {
            memory.insert(0, running);
            event.entity.data = memory;
            *event.reply = BlockEntityTickReply::Changed;
        }
        if switched {
            game.sync(pos);
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let running = event.entity.data.first() == Some(&1);
        let mut tag = Compound::default();
        tag.insert(RUNNING.into(), Tag::Byte(i8::from(running)));
        Some(tag)
    }

    /// Hoppers and other insertions; clicks ask `menu_slot_rules`.
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(self.takes(event.slot as usize, event.stack.item()))
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SCREEN[0],
            height: SCREEN[1],
            slots: PLACES.into_iter().map(Some).collect(),
            inventory_x: INVENTORY[0],
            inventory_y: INVENTORY[1],
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        super::arcane_bore_screen::draw(host, event);
    }
}
