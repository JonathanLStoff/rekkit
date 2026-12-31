//! The pranks with names and looks: a silly history for a worn or held item, which its tooltip
//! tells, a hero's name for a mob, and another wool for a sheep.

use mod_api::*;
use ox::base::config::settings;
use ox::enchant::pranks::items::ARMOUR;
use ox::enchant::pranks::names::{
    DYES, REACH, SILLY_LORE, Shown, dyed, kind, lines, short_name, shown,
};
use ox::gadgets::lore;

use super::mobs::{self, below, near};
use crate::enchant::registry::Actions;
use crate::imaginary::item::{custom_data, with_data};

pub const PRANKS: Actions = &[
    ("epic-lore", epic_lore),
    ("living-rename", living_rename),
    ("sheep-dye", sheep_dye),
];

const SHEEP: &str = "minecraft:sheep";
const COLOUR: &str = "Color";
const LORE: &str = "minecraft:lore";
const HINT: &str = "openblocks.misc.hidden_lore";
const ALT: [&str; 2] = ["key.keyboard.left.alt", "key.keyboard.right.alt"];

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

fn epic_lore(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    tell_history(host, player).is_some()
}

fn tell_history(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let held = player.selected_slot(&*host).map(|slot| slot as u32);
    let mut stacks = player.inventory_slots(&*host)?;
    stacks.retain(|(slot, _)| ARMOUR.contains(slot) || Some(*slot) == held);
    if stacks.is_empty() {
        return None;
    }
    let level = player.level(&*host)?;
    let drawn = below(host, level, stacks.len())?;
    let (slot, stack) = stacks.swap_remove(drawn);
    let kind = kind_of(&*host, stack.item());
    let name = player.name(&*host)?;
    let history = level.with_random(host, |random| {
        lore::history(&mut || random.next_double(), &name, kind)
    })?;
    let told = lines(&history).into_iter();
    let told = told.map(|line| Tag::String(line.as_str().into())).collect();
    let stack = with_data(&stack, |data| {
        data.insert(SILLY_LORE.into(), Tag::List(told));
    })?;
    let done = player.set_inventory_slot(host, slot, Some(stack));
    done.inspect_err(|error| log::warn!("no history in slot {slot}: {error:?}"))
        .ok()
        .map(|_| ())
}

fn kind_of(host: &dyn Host, item: ItemKey) -> &'static str {
    let tags = host.tags();
    let in_tag = |tag: &str| {
        let tag = Identifier::parse(tag).ok().and_then(|tag| tags.key(&tag));
        tag.and_then(|tag| tags.is_in_tag(item, tag)) == Some(true)
    };
    let id = item.id(host).to_string();
    kind(&id, in_tag, host.item_block(item).is_some())
}

/// The last lines of the tooltip.
pub fn item_tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let Some(Tag::List(told)) =
        custom_data(event.stack).and_then(|data| data.get(&SILLY_LORE.into()).cloned())
    else {
        return;
    };
    let has_lore = event.stack.components().is_some_and(|patch| {
        matches!(patch.as_nbt().get(&LORE.into()), Some(Tag::List(lines)) if !lines.is_empty())
    });
    let alt = ALT.iter().any(|key| host.is_key_down(key));
    let own_colour = u32::MAX;
    match shown(settings().tomfoolery.silly_lore_display, has_lore, alt) {
        Shown::Nothing => {}
        Shown::Hint => {
            let hint = Text::translate(HINT, vec![]);
            event.lines.push((hint, own_colour));
        }
        Shown::Lines => {
            for line in &told {
                let Tag::String(line) = line else {
                    continue;
                };
                let mut line = Text::literal(line.to_string_lossy());
                line.style.color = Some("green".into());
                line.style.italic = Some(true);
                event.lines.push((line, own_colour));
            }
        }
    }
}

/// The first one without a name, in any order.
fn living_rename(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    rename_one(host, player).is_some()
}

fn rename_one(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let level = player.level(&*host)?;
    let mut mobs = near(&*host, player, REACH);
    mobs.retain(|mob| matches!(mob.custom_name(&*host), Ok(None)));
    while !mobs.is_empty() {
        let drawn = below(host, level, mobs.len())?;
        let mob = mobs.swap_remove(drawn);
        let name = level.with_random(host, |random| lore::name(&mut || random.next_double()))?;
        let name = Text::literal(short_name(name));
        match mob.set_custom_name(host, Some(name)) {
            Ok(true) => return Some(()),
            refused => log::debug!("a mob takes no name: {refused:?}"),
        }
    }
    None
}

fn sheep_dye(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    dye(host, player).is_some()
}

fn dye(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let mut sheep = near(&*host, player, REACH);
    sheep.retain(|&one| mobs::kind(&*host, one).as_deref() == Some(SHEEP));
    if sheep.is_empty() {
        return None;
    }
    let level = player.level(&*host)?;
    let chosen = sheep[below(host, level, sheep.len())?];
    let colour = match chosen.nbt(host)?.get(&COLOUR.into()) {
        Some(Tag::Byte(colour)) => *colour,
        _ => 0,
    };
    let new = dyed(colour, below(host, level, DYES as usize)? as i32);
    if new == colour {
        // The game would say that nothing was changed; the prank is played all the same.
        return Some(());
    }
    let mut change = Compound::default();
    change.insert(COLOUR.into(), Tag::Byte(new));
    chosen.merge_nbt(host, change).then_some(())
}
