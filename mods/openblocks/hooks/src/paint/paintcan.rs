//! The paint can in the world and in an item.

use std::sync::Arc;

use mod_api::*;
use ox::base::facing::towards_player;
use ox::paint::paintcan::{Dip, Paint};
use rekkit_hooks::game::Game;

use super::paint_brush::{
    BRUSH, COLOUR, colour_line, colour_of, item_data, number, set_colour, set_item_data,
};

pub const CAN: &str = "openblocks:paintcan";

const FACING: &str = "facing";
pub const AMOUNT: &str = "amount";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let item = r.item_key(CAN);
    r.item_part(item, Held);
    let entity = r
        .block_entity_type("paintcan")
        .blocks(&["paintcan"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Can) {
        log::error!("{CAN}: {error:?}");
    }
}

/// The lid of a standing can has the colour of the paint.
pub fn register_block_tint_sources(event: &mut RegisterBlockTintSourcesEvent<'_>) {
    let lid = TintLayer::Source(Arc::new(Lid));
    event.sources.register(vec![lid], vec![CAN.into()]);
}

struct Lid;

impl BlockTintSource for Lid {
    fn color(&self, _: &BlockState, _: &dyn BlockMetadata) -> u32 {
        0xFF00_0000 | Paint::default().colour
    }

    fn color_in_world(
        &self,
        _: &BlockState,
        _: &dyn BlockMetadata,
        level: &dyn BlockAndTintGetter,
        pos: [i32; 3],
    ) -> u32 {
        let paint = level.model_data(pos).map(read).unwrap_or_default();
        0xFF00_0000 | paint.colour
    }
}

pub fn read(data: &Compound) -> Paint {
    let colour = number(data, COLOUR).unwrap_or(0);
    Paint::new(colour as u32, number(data, AMOUNT).unwrap_or(0))
}

fn write(data: &mut Compound, paint: Paint) {
    data.insert(COLOUR.into(), Tag::Int(paint.colour as i32));
    data.insert(AMOUNT.into(), Tag::Int(paint.amount));
}

/// `ItemPaintCan.createStack`: a can with this paint in it.
pub fn stack_of(host: &dyn Host, paint: Paint) -> Option<ItemStack> {
    let item = host.item_key(&Identifier::parse(CAN).ok()?)?;
    let mut stack = ItemStack::new(item, 1)?;
    fill(&mut stack, paint);
    Some(stack)
}

fn fill(stack: &mut ItemStack, paint: Paint) {
    let mut data = item_data(stack).unwrap_or_default();
    write(&mut data, paint);
    set_item_data(stack, data);
    stack.set_damage(paint.damage());
}

/// The loot table copies the paint; what is gone of it shows as damage.
pub fn block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    if level.state_block(event.state) != Some(CAN) {
        return;
    }
    for drop in event.drops.iter_mut() {
        if let Some(data) = item_data(&drop.stack).filter(|data| data.contains_key(&AMOUNT.into()))
        {
            fill(&mut drop.stack, read(&data));
        }
    }
}

struct Can;

#[mod_api::horizon_part]
impl BlockPart for Can {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = towards_player(event.context.yaw);
        Some(event.state.with(&level.block_states(), FACING, facing).ok())
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let paint = event.stack.and_then(item_data).as_ref().map(read);
        let mut game = Game::at(host, event.level);
        game.native_with_mod_block_entity(event.pos, |entity| {
            write(&mut entity.nbt, paint.unwrap_or_default());
        });
        game.sync(event.pos);
    }

    /// Asked for every item and for an empty hand.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // The original has no off hand.
        if event.click.hand != Hand::Main {
            return None;
        }
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        let brush = event
            .click
            .stack
            .filter(|stack| game.item_id(stack.item()) == BRUSH);
        let (colour, dip) = game.native_with_mod_block_entity(pos, |entity| {
            let paint = read(&entity.nbt);
            let dip = paint.clicked(brush.is_some());
            if let Dip::Painted(left) = dip {
                write(&mut entity.nbt, left);
            }
            (paint.colour, dip)
        })?;
        let painted = match dip {
            Dip::Nothing => false,
            Dip::Painted(_) => {
                game.sync(pos);
                true
            }
            Dip::Empty { painted } => {
                if let Some(bucket) = game.key("minecraft:bucket").map(ItemStack::of) {
                    let _ = game.level.pop_resource(game.host, pos, bucket);
                }
                game.set_block(pos, "minecraft:air");
                painted
            }
        };
        let mut brush = brush.filter(|_| painted)?.clone();
        set_colour(&mut brush, Some(colour));
        brush.set_damage(0);
        let player = game.host.player(event.click.player)?.entity();
        let living = game.host.living(player)?;
        let _ = living.set_hand_item(game.host, event.click.hand, Some(brush));
        super::heard(&mut game, "minecraft:entity.generic.splash", 0.1, 1.2);
        Some(InteractionResult::Success)
    }

    fn clone_item_stack(
        &self,
        host: &dyn Host,
        event: &mut CloneItemStackEvent<'_>,
    ) -> Option<ItemStack> {
        let BlockPos { x, y, z } = event.pos;
        let level = host.level(&event.dimension.key().to_string())?;
        let data = host.block_entity(level, [x, y, z])?.data(host)?;
        stack_of(host, read(&data))
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Can {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut data = Compound::default();
        write(&mut data, Paint::default());
        Some(data)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        write(&mut sent, read(&event.entity.nbt));
        Some(sent)
    }
}

struct Held;

#[mod_api::horizon_part]
impl ItemPart for Held {
    /// The original asks the can for its damage each time; today's bar reads what is written down.
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let data = item_data(event.stack).filter(|data| data.contains_key(&AMOUNT.into()));
        let Some(damage) = data.map(|data| read(&data).damage()) else {
            return;
        };
        if event.stack.damage() != damage {
            wear(host, event.slot, damage);
        }
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let colour = colour_of(event.stack).unwrap_or_default();
        colour_line(event, colour);
    }

    // Two cans side by side would come out as one without its colour.
    fn is_combine_repairable(&self, _: &dyn LoopContext, event: &mut IsCombineRepairableEvent<'_>) {
        event.repairable = false;
    }

    fn can_grindstone_repair(&self, _: &dyn LoopContext, event: &mut CanGrindstoneRepairEvent<'_>) {
        event.can_repair = false;
    }
}

fn wear(host: &mut dyn ServerHost, slot: i32, damage: u32) -> Option<()> {
    let player = host.acting_player()?.entity().uuid(host)?;
    let place = ItemPlace::PlayerSlot { player, slot };
    let written = host.transaction(|host, tx| {
        let done = place.edit(host, tx, |stack| stack.set_damage(damage));
        if done { Ok(()) } else { Err(()) }
    });
    written.ok()
}
