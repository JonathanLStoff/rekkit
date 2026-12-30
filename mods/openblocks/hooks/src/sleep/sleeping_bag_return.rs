//! Into the sleeping bag and out of it again: the two items change places, never one twice. What the
//! bag remembers is on the bag; where its player lay down is on the player, so that a death forgets
//! it. In the original it was on the bag too, and brought whoever wore the bag next to that place.

use mod_api::*;
use ox::sleep::sleeping_bag_return::{Back, OFF_HAND, There, back, room, slot, wakes_at};

use super::sleeping_bag::{is_bag, worn};

const CUSTOM_DATA: &str = "minecraft:custom_data";
const SLOT: &str = "Slot";
const SLEEPING: &str = "Sleeping";
/// The chest by `Inventory`'s numbers.
const CHEST: u32 = 38;
const CURSE: &str = "minecraft:binding_curse";

/// Where a player lay down.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bed {
    pub dimension: String,
    pub at: [f64; 3],
}

pub static BED: AttachmentType<Bed> = AttachmentType {
    namespace: "openblocks",
    name: "sleeping_bag",
    default: Bed::default,
    codec: Some(AttachmentCodec {
        encode: |bed| {
            let mut saved = Compound::new();
            saved.insert(
                "dimension".into(),
                Tag::String(bed.dimension.as_str().into()),
            );
            for (key, at) in ["x", "y", "z"].into_iter().zip(bed.at) {
                saved.insert(key.into(), Tag::Double(at.to_bits()));
            }
            Ok(saved)
        },
        decode: |saved| {
            let at = ["x", "y", "z"].map(|key| match saved.get(&key.into()) {
                Some(&Tag::Double(at)) => Some(f64::from_bits(at)).filter(|at| at.is_finite()),
                _ => None,
            });
            let dimension = match saved.get(&"dimension".into()) {
                Some(Tag::String(id)) => id.to_string().ok(),
                _ => None,
            };
            // A broken one names no dimension: then nobody is moved.
            Ok(match (dimension, at) {
                (Some(dimension), [Some(x), Some(y), Some(z)]) => Bed {
                    dimension,
                    at: [x, y, z],
                },
                _ => Bed::default(),
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// What a bag remembers, under the original's names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bag {
    /// Where it was before it was worn.
    pub slot: Option<u32>,
    pub slept_in: bool,
}

fn data(stack: &ItemStack) -> Compound {
    match stack
        .components()
        .map(|all| all.as_nbt().get(&CUSTOM_DATA.into()))
    {
        Some(Some(Tag::Compound(data))) => data.clone(),
        _ => Compound::default(),
    }
}

impl Bag {
    pub fn of(stack: &ItemStack) -> Self {
        let data = data(stack);
        Self {
            slot: match data.get(&SLOT.into()) {
                Some(&Tag::Int(saved)) => slot(saved),
                _ => None,
            },
            slept_in: matches!(data.get(&SLEEPING.into()), Some(Tag::Byte(1))),
        }
    }

    pub fn write(self, stack: &mut ItemStack) {
        let mut data = data(stack);
        data.remove(&SLOT.into());
        data.remove(&SLEEPING.into());
        if let Some(slot) = self.slot {
            data.insert(SLOT.into(), Tag::Int(slot as i32));
        }
        if self.slept_in {
            data.insert(SLEEPING.into(), Tag::Byte(1));
        }
        let mut all = stack
            .components()
            .map_or_else(Compound::default, |all| all.as_nbt().clone());
        all.remove(&CUSTOM_DATA.into());
        if !data.is_empty() {
            all.insert(CUSTOM_DATA.into(), Tag::Compound(data));
        }
        if let Err(error) = stack.set_components(all) {
            log::error!("a sleeping bag remembers nothing: {error:?}");
        }
    }
}

type Slots = Vec<(u32, ItemStack)>;

fn held(slots: &Slots, slot: u32) -> Option<&ItemStack> {
    slots.iter().find(|(at, _)| *at == slot).map(|(_, it)| it)
}

/// Writes all of `new`, or nothing.
fn set(host: &mut dyn ServerHost, player: PlayerRef, new: [(u32, Option<ItemStack>); 2]) -> bool {
    let done = host.transaction(|host, _| {
        for (slot, stack) in new {
            player.set_inventory_slot(host, slot, stack)?;
        }
        Ok::<_, PlayerDataRefusal>(())
    });
    if let Err(error) = &done {
        log::error!("a sleeping bag stays where it is: {error:?}");
    }
    done.is_ok()
}

/// A right click: the bag onto the chest, what was there into the hand.
pub fn put_on(
    host: &mut dyn ServerHost,
    player: u128,
    hand: Hand,
    stack: &ItemStack,
) -> Option<()> {
    let player = host.player(player)?;
    let slot = match hand {
        Hand::Off => OFF_HAND,
        _ => player.selected_slot(&*host)? as u32,
    };
    let living = host.living(player.entity())?;
    let cursed = living.enchantment_level(&*host, EquipmentSlot::Chest, CURSE);
    if cursed.is_some_and(|level| level > 0) && player.is_creative(&*host) != Some(true) {
        return None;
    }
    let mut bag = stack.clone();
    bag.set_count(1).ok()?;
    let fresh = Bag {
        slot: Some(slot),
        slept_in: false,
    };
    fresh.write(&mut bag);
    let before = living.equipment(&*host, EquipmentSlot::Chest);
    // More than one in a hand only by a command.
    let more = stack.clone().shrink(1);
    let (into_hand, beside) = match more {
        Some(more) => (Some(more), before),
        None => (before, None),
    };
    if set(host, player, [(slot, into_hand), (CHEST, Some(bag))])
        && let Some(beside) = beside
        && let Err(error) = player.give_stack(host, beside)
    {
        log::error!("what was worn before a sleeping bag is lost: {error:?}");
    }
    Some(())
}

/// The bag off again, and what was worn before it back on.
pub fn take_off(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let mut bag = worn(&*host, player.entity())?;
    let from = Bag::of(&bag).slot;
    Bag::default().write(&mut bag);
    let slots = player.inventory_slots(&*host)?;
    let there = from.and_then(|slot| held(&slots, slot)).cloned();
    let kind = match &there {
        None => There::Empty,
        Some(stack) if is_chestpiece(&*host, stack) => There::Chestpiece,
        Some(_) => There::Other,
    };
    match back(from, kind) {
        Back::Swap(slot) => {
            set(host, player, [(CHEST, there), (slot, Some(bag))]);
        }
        Back::Slot(slot) => {
            set(host, player, [(CHEST, None), (slot, Some(bag))]);
        }
        Back::Items => {
            let done = host.transaction(|host, _| {
                player.set_inventory_slot(host, CHEST, None)?;
                // What has no room lies at the player's feet then.
                player.give_stack(host, bag)
            });
            if let Err(error) = done {
                log::error!("a sleeping bag stays on: {error:?}");
            }
        }
    }
    Some(())
}

/// Whether it is worn on the chest, and no bag: an elytra too.
fn is_chestpiece(host: &dyn Host, stack: &ItemStack) -> bool {
    !is_bag(host, stack)
        && ItemResource::of(stack).equippable_slot(host).as_deref() == Some("chest")
}

/// Where a player wakes who lay down at `from`.
pub fn wakes(host: &dyn Host, level: LevelRef, from: [f64; 3]) -> [f64; 3] {
    wakes_at(from, |at| {
        level.has_collisions(host, room(at)) == Some(false)
    })
}
