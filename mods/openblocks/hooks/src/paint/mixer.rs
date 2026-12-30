//! The paint mixer in the world: its slots, its tick, what it drops, and how it is drawn.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::facing::towards_player;
use ox::decor::donation_station::turn;
use ox::paint::mixer::{Held, Ink, MODEL, Mixer, PAINT_SLOT, SLOTS, TEXTURE, can, mark};
use ox::paint::paintcan::Paint;
use rekkit_hooks::game::Game;
use rekkit_hooks::model_box::ModelBox;

use super::paint_brush::{COLOUR, colour_of, item_data, number};
use super::paintcan::{AMOUNT, CAN, read as read_paint, stack_of};
use crate::decor::mirrored;
use crate::world::acts::no_screen_when_sneaking;

pub const MIXER: &str = "openblocks:paintmixer";
const MILK: &str = "minecraft:milk_bucket";
const SPRITE: &str = "openblocks:models/paintmixer";

const FACING: &str = "facing";
const CAN_COLOUR: &str = "canColor";
const PROGRESS: &str = "progress";
const FLAGS: &str = "flags";
/// The original forgets this one, and a loaded mixer shakes on without ever being done.
const WORKING: &str = "working";
/// Not in the original: how often its colour was set, and what was in the slots at the last tick.
const TOLD: &str = "colorSet";
const SEEN: &str = "slotsSeen";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let paint = [r.item_key(CAN), r.item_key(MILK)];
    let entity = r
        .block_entity_type("paintmixer")
        .blocks(&["paintmixer"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Block { paint }) {
        log::error!("{MIXER}: {error:?}");
    }
    let block = r.block_key(MIXER);
    let all: Vec<usize> = (0..SLOTS).collect();
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(MIXER.into()),
            inputs: all.clone(),
            outputs: all.clone(),
            faces: std::array::from_fn(|_| all.clone()),
        },
    );
    r.menu_part(MIXER, Slots);
}

fn level(data: &Compound, name: &str) -> f32 {
    match data.get(&name.into()) {
        Some(Tag::Float(level)) => f32::from_bits(*level),
        Some(Tag::Double(level)) => f64::from_bits(*level) as f32,
        _ => 0.0,
    }
}

pub fn read(data: &Compound) -> Mixer {
    let plain = Mixer::default();
    let colour = |name: &str, plain: u32| number(data, name).map_or(plain, |colour| colour as u32);
    let mixer = Mixer {
        colour: colour(COLOUR, plain.colour),
        can_colour: colour(CAN_COLOUR, plain.can_colour),
        progress: number(data, PROGRESS).unwrap_or(0),
        working: number(data, WORKING).unwrap_or(0) != 0,
        has_paint: number(data, FLAGS).unwrap_or(0) & 1 != 0,
        levels: Ink::ALL.map(|ink| level(data, ink.saved_as())),
        told: number(data, TOLD).unwrap_or(0),
    };
    mixer.checked()
}

fn write(data: &mut Compound, mixer: &Mixer) {
    data.insert(COLOUR.into(), Tag::Int(mixer.colour as i32));
    for (ink, level) in Ink::ALL.into_iter().zip(mixer.levels) {
        data.insert(ink.saved_as().into(), Tag::Float(level.to_bits()));
    }
    data.insert(CAN_COLOUR.into(), Tag::Int(mixer.can_colour as i32));
    data.insert(PROGRESS.into(), Tag::Int(mixer.progress));
    data.insert(WORKING.into(), Tag::Byte(mixer.working.into()));
    data.insert(FLAGS.into(), Tag::Byte(mixer.has_paint.into()));
    data.insert(TOLD.into(), Tag::Int(mixer.told));
}

/// Only a can nothing was taken from counts, as only that one had no damage.
fn is_full(can: &ItemStack) -> bool {
    match item_data(can).filter(|data| data.contains_key(&AMOUNT.into())) {
        Some(data) => read_paint(&data).damage() == 0,
        None => can.damage() == 0,
    }
}

fn held(host: &dyn Host, stack: Option<&ItemStack>) -> Option<Held> {
    let stack = stack?;
    match stack.item().id(host).as_ref() {
        CAN if is_full(stack) => Some(Held::Can(colour_of(stack).unwrap_or(0))),
        MILK => Some(Held::Milk),
        _ => None,
    }
}

fn is_dye(host: &dyn Host, item: ItemKey, ink: Ink) -> bool {
    let tags = host.tags();
    let tag = Identifier::parse(&ink.dyes()).ok();
    let tag = tag.and_then(|tag| tags.key(&tag));
    tag.and_then(|tag| tags.is_in_tag(item, tag)) == Some(true)
}

/// The dyes of each ink, for what puts them in and cannot ask for a tag itself. Tags may change
/// while the game runs.
static DYES: Mutex<[Vec<ItemKey>; 4]> = Mutex::new([const { Vec::new() }; 4]);

fn dyes() -> MutexGuard<'static, [Vec<ItemKey>; 4]> {
    DYES.lock().unwrap_or_else(PoisonError::into_inner)
}

fn learn_dyes(host: &dyn Host) {
    let tags = host.tags();
    let found = Ink::ALL.map(|ink| {
        let tag = Identifier::parse(&ink.dyes()).ok();
        let tag = tag.and_then(|tag| tags.key(&tag));
        tag.and_then(|tag| tags.items(tag)).unwrap_or_default()
    });
    *dyes() = found;
}

struct Slots;

#[mod_api::horizon_part]
impl MenuPart for Slots {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        event.may_place &= match Ink::of_slot(event.slot) {
            Some(ink) => is_dye(host, event.stack.item(), ink),
            None => event.slot == PAINT_SLOT && held(host, Some(event.stack)).is_some(),
        };
    }
}

struct Block {
    /// The can and the milk.
    paint: [ItemKey; 2],
}

#[mod_api::horizon_part]
impl BlockPart for Block {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = towards_player(event.context.yaw);
        Some(event.state.with(&level.block_states(), FACING, facing).ok())
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(data) = event.stack.and_then(item_data) else {
            return;
        };
        let mut game = Game::at(host, event.level);
        game.native_with_mod_block_entity(event.pos, |entity| {
            write(&mut entity.nbt, &read(&data));
        });
        game.sync(event.pos);
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        no_screen_when_sneaking(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Block {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut data = Compound::default();
        write(&mut data, &Mixer::default());
        Some(data)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        write(&mut sent, &read(&event.entity.nbt));
        Some(sent)
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let item = event.stack.item();
        let slot = event.slot as usize;
        let [can, milk] = self.paint;
        Some(match Ink::of_slot(slot) {
            Some(ink) => dyes()[ink as usize].contains(&item),
            None => slot == PAINT_SLOT && (item == milk || item == can && is_full(event.stack)),
        })
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        const LEARN_EVERY: u32 = 64;
        static TICKS: AtomicU32 = AtomicU32::new(0);
        if TICKS
            .fetch_add(1, Ordering::Relaxed)
            .is_multiple_of(LEARN_EVERY)
        {
            learn_dyes(&*host);
        }
        let before = read(&event.entity.nbt);
        let seen = number(&event.entity.nbt, SEEN);
        let mut mixer = before;
        let items = &mut event.entity.items;
        let paint = held(&*host, items.get(PAINT_SLOT).and_then(Option::as_ref));
        if seen.unwrap_or_else(|| mark([])) != slots_mark(&*host, items) {
            mixer.slots_changed(paint);
        }
        let made = mixer.tick(paint, |ink| {
            let Some(place) = items.get_mut(ink.slot()) else {
                return false;
            };
            let dye = place.take_if(|stack| is_dye(&*host, stack.item(), ink));
            let is_there = dye.is_some();
            if let Some(dye) = dye {
                *place = dye.shrink(1);
            }
            is_there
        });
        // As in the original, whatever was in the slot is gone.
        if let (Some(colour), Some(place)) = (made, items.get_mut(PAINT_SLOT)) {
            *place = stack_of(&*host, Paint::full(colour));
        }
        let now = slots_mark(&*host, items);
        if mixer == before && seen == Some(now) {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        write(&mut event.entity.nbt, &mixer);
        event.entity.nbt.insert(SEEN.into(), Tag::Int(now));
        host.block_entity_sync(event.pos);
    }

    /// The button's number is the colour.
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let mut mixer = read(&event.entity.nbt);
        mixer.mix(event.context.id as u32);
        write(&mut event.entity.nbt, &mixer);
        host.block_entity_sync(event.context.pos);
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let mixer = read(&event.entity.nbt);
        let state = host.block_state_string(event.state).unwrap_or_default();
        let facing = state
            .split_once("facing=")
            .map_or("", |(_, rest)| rest.split([',', ']']).next().unwrap_or(""));
        let draw = &mut *event.draw;
        draw.push();
        // The model is made upside down.
        draw.translate([0.5, 1.0, 0.5]);
        draw.rotate_about([1.0, 0.0, 0.0], 180.0, [0.0; 3]);
        draw.rotate_about([0.0, 1.0, 0.0], turn(facing), [0.0; 3]);
        for part in &MODEL {
            draw.push();
            draw.translate(part.pivot.map(|v| v / 16.0));
            let [x, y, _] = part.turn.map(f32::to_degrees);
            draw.rotate_about([0.0, 1.0, 0.0], y, [0.0; 3]);
            draw.rotate_about([1.0, 0.0, 0.0], x, [0.0; 3]);
            let shape = ModelBox {
                texture: [TEXTURE; 2],
                ..ModelBox::new(part.at, part.size, part.offset)
            };
            for (corners, uv) in mirrored(shape) {
                draw.quad(SPRITE, corners, uv, 0x00FF_FFFF);
            }
            draw.pop();
        }
        if mixer.has_paint {
            draw_can(draw, &mixer);
        }
        draw.pop();
    }
}

fn slots_mark(host: &dyn Host, items: &[Option<ItemStack>]) -> i32 {
    let held = held(host, items.first().and_then(Option::as_ref));
    let slots = items.iter().enumerate().filter_map(|(slot, stack)| {
        let stack = stack.as_ref()?;
        Some(format!(
            "{slot} {} {}",
            stack.count(),
            stack.item().id(host)
        ))
    });
    mark(slots.chain(held.map(|held| format!("{held:?}"))))
}

fn draw_can(draw: &mut dyn BlockEntityDrawContext, mixer: &Mixer) {
    draw.push();
    draw.translate([0.05, 0.5, 0.0]);
    draw.rotate_about([0.0, 0.0, -1.0], 150.0, [0.0; 3]);
    draw.rotate_about([0.0, 1.0, 0.0], 90.0, [0.0; 3]);
    draw.scale([0.8; 3]);
    if mixer.is_shaking() {
        draw.translate([0.0, chance() * 0.2, 0.0]);
    }
    // `renderInventoryBlock` turns a block by a quarter.
    draw.rotate_about([0.0, 1.0, 0.0], 90.0, [0.0; 3]);
    for (sprite, painted, corners, uv) in can() {
        let tint = if painted {
            mixer.seen_colour()
        } else {
            0x00FF_FFFF
        };
        draw.quad(sprite, corners, uv, tint);
    }
    draw.pop();
}

/// Any number from 0 up to 1, another one each time.
fn chance() -> f32 {
    static LAST: AtomicU32 = AtomicU32::new(1);
    let next = |last: u32| Some(last.wrapping_mul(1_664_525).wrapping_add(1_013_904_223));
    let last = LAST.fetch_update(Ordering::Relaxed, Ordering::Relaxed, next);
    let (Ok(drawn) | Err(drawn)) = last;
    (drawn >> 16) as f32 / 65_536.0
}
