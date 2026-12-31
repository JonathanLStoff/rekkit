//! Puts the mod's things into the game's chests: what is where, and how often, is `ox::base::loot`.

use mod_api::serde_json::{Value, json};
use mod_api::*;
use ox::base::config::{Settings, settings};
use ox::base::loot::{Chest, Thing, WEIGHT};

use crate::decor::donation_station::STATION;
use crate::gadgets::sound_events::SONIC_GLASSES;
use crate::imaginary::block_entity::IMAGINARY;
use crate::paint::canvas::STENCIL;
use crate::paint::{paint_brush, stencil};

const TECHNICOLOR_GLASSES: &str = "openblocks:technicolor_glasses";

/// Whether the loot is wanted and the thing itself is not switched off.
fn is_on(thing: Thing, settings: &Settings) -> bool {
    let Settings { loot, switches, .. } = settings;
    match thing {
        Thing::DonationStation => loot.donation_station && switches.has(STATION),
        Thing::SonicGlasses => loot.sonic_glasses && switches.has(SONIC_GLASSES),
        // The original asks for the crayons too.
        Thing::TechnicolorGlasses => {
            loot.technicolor_glasses && switches.has(TECHNICOLOR_GLASSES) && switches.has(IMAGINARY)
        }
        Thing::PaintBrush => loot.paint_brush && switches.has(paint_brush::BRUSH),
        Thing::Stencil => loot.stencil && switches.has(STENCIL),
    }
}

fn entries(thing: Thing) -> Vec<Value> {
    let plain = |item: &str| vec![json!({ "type": "minecraft:item", "name": item })];
    match thing {
        Thing::DonationStation => plain(STATION),
        Thing::SonicGlasses => plain(SONIC_GLASSES),
        Thing::TechnicolorGlasses => plain(TECHNICOLOR_GLASSES),
        Thing::PaintBrush => paint_brush::in_chests(),
        Thing::Stencil => stencil::in_chests(),
    }
}

/// Asked when the tables load: a change of a setting counts from the next `/reload` on.
pub fn loot_table_load(event: &mut LootTableLoadEvent<'_>) {
    let Some(chest) = Chest::of(event.id) else {
        return;
    };
    let settings = settings();
    let things: Vec<_> = Thing::ALL
        .into_iter()
        .filter(|&thing| thing.is_in(chest) && is_on(thing, &settings))
        .map(entries)
        .map(|entries| (WEIGHT * entries.len() as u32, entries))
        .collect();
    if things.is_empty() {
        return;
    }
    let ours = things.iter().map(|(weight, _)| weight).sum();
    let Some(pools) = event.table.get_mut("pools").and_then(Value::as_array_mut) else {
        log::warn!("{} has no pools: nothing of OpenBlocks is in it", event.id);
        return;
    };
    pools.extend(things.into_iter().map(|(weight, entries)| {
        let chance = chest.chance(weight, ours);
        json!({
            "rolls": 1,
            "condition": { "type": "minecraft:random_chance", "chance": chance },
            "entries": entries,
        })
    }));
}
