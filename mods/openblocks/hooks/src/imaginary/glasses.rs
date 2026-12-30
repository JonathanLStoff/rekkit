//! The four pairs of glasses on a head (`ItemImaginationGlasses`). What they show is
//! `ox::imaginary::rule`.

use mod_api::*;
use ox::imaginary::rule::Helmet;

use super::block_entity::colour;
use super::item::{colour_line, custom_data, with_data};

const CRAYON: &str = "openblocks:crayon_glasses";
const DYED: &str = "minecraft:dyed_color";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let crayon = r.item_key(CRAYON);
    r.item_part(crayon, Coloured);
}

/// Crayon glasses of a colour.
pub fn coloured(item: ItemKey, colour: i32) -> Option<ItemStack> {
    let mut stack = with_data(&ItemStack::new(item, 1)?, |data| {
        data.insert("Color".into(), Tag::Int(colour));
    })?;
    stack.apply_components(&dye(colour)).ok()?;
    Some(stack)
}

fn colour_of(stack: &ItemStack) -> i32 {
    custom_data(stack)
        .and_then(|data| colour(&data))
        .unwrap_or(0)
}

struct Coloured;

#[mod_api::horizon_part]
impl ItemPart for Coloured {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        const GREY: u32 = 0xFFAA_AAAA;
        event
            .lines
            .push((colour_line(colour_of(event.stack)), GREY));
    }
}

/// The dye of the worn layer, which only the game's own component can give. A pair that came without
/// it, from a command, gets it on the head.
fn dye(colour: i32) -> Compound {
    let mut patch = Compound::default();
    patch.insert(DYED.into(), Tag::Int(colour & 0x00FF_FFFF));
    patch
}

pub fn player_tick_pre(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let living = host.living(player.entity())?;
    let worn = living.equipment(&*host, EquipmentSlot::Head)?;
    if worn.item().id(&*host) != CRAYON {
        return None;
    }
    let colour = colour_of(&worn);
    let dyed = worn.components().is_some_and(|patch| {
        patch.as_nbt().get(&DYED.into()) == Some(&Tag::Int(colour & 0x00FF_FFFF))
    });
    if dyed {
        return None;
    }
    let mut dyed = worn;
    dyed.apply_components(&dye(colour)).ok()?;
    let _ = living.set_equipment(host, EquipmentSlot::Head, Some(dyed));
    None
}

fn of(host: &dyn Host, worn: Option<ItemStack>) -> Helmet {
    let Some(worn) = worn else {
        return Helmet::Other;
    };
    let id = worn.item().id(host).to_string();
    match id.strip_prefix("openblocks:") {
        Some("pencil_glasses") => Helmet::Pencil,
        Some("crayon_glasses") => Helmet::Crayon(colour_of(&worn)),
        Some("technicolor_glasses") => Helmet::Technicolor,
        Some("serious_glasses") => Helmet::Serious,
        _ => Helmet::Other,
    }
}

/// What a player wears, on the server.
pub fn worn(host: &dyn ServerHost, player: PlayerRef) -> Helmet {
    let worn = host
        .living(player.entity())
        .and_then(|living| living.equipment(host, EquipmentSlot::Head));
    of(host, worn)
}

/// What the player of this client wears.
pub fn own(host: &dyn ClientHost) -> Helmet {
    of(host, host.local_equipment(EquipmentSlot::Head))
}
