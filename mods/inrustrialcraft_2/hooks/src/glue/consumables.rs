//! Consumables and small tools: the scrap box, and the empty cell that takes water or lava.

use super::{barrel, kit};
use mod_api::*;
use rekkit_hooks::{Game, bridge};

const SCRAP_BOX: &str = "inrustrialcraft_2:scrap_box";
const EMPTY_CELL: &str = "inrustrialcraft_2:empty_cell";
const WATER_CELL: &str = "inrustrialcraft_2:water_cell";
const LAVA_CELL: &str = "inrustrialcraft_2:lava_cell";
/// `ItemCell`: how far a click reaches for a water or lava source, in blocks.
const REACH: f64 = 5.0;

/// The drops of `ItemScrapbox#init` with their weights, in the original's order. The machines that
/// spill scrap boxes and the dispenser use the same table.
pub(super) const DROPS: &[(&str, f32)] = &[
    ("minecraft:wooden_hoe", 5.01),
    ("minecraft:dirt", 5.0),
    ("minecraft:stick", 4.0),
    ("minecraft:grass_block", 3.0),
    ("minecraft:gravel", 3.0),
    ("minecraft:netherrack", 2.0),
    ("minecraft:rotten_flesh", 2.0),
    ("minecraft:apple", 1.5),
    ("minecraft:bread", 1.5),
    ("inrustrialcraft_2:filled_tin_can", 1.5),
    ("minecraft:wooden_sword", 1.0),
    ("minecraft:wooden_shovel", 1.0),
    ("minecraft:wooden_pickaxe", 1.0),
    ("minecraft:soul_sand", 1.0),
    ("minecraft:oak_sign", 1.0),
    ("minecraft:leather", 1.0),
    ("minecraft:feather", 1.0),
    ("minecraft:bone", 1.0),
    ("minecraft:cooked_porkchop", 0.9),
    ("minecraft:cooked_beef", 0.9),
    ("minecraft:pumpkin", 0.9),
    ("minecraft:cooked_chicken", 0.9),
    ("minecraft:minecart", 0.9),
    ("minecraft:redstone", 0.9),
    ("minecraft:glowstone_dust", 0.8),
    ("minecraft:slime_ball", 0.6),
    ("minecraft:iron_ore", 0.5),
    ("minecraft:golden_helmet", 0.5),
    ("minecraft:gold_ore", 0.5),
    ("minecraft:cake", 0.5),
    ("minecraft:diamond", 0.1),
    ("minecraft:emerald", 0.05),
    ("minecraft:copper_ore", 0.7),
    ("inrustrialcraft_2:rubber", 0.8),
    ("inrustrialcraft_2:coal_dust", 0.8),
    ("inrustrialcraft_2:copper_dust", 0.8),
    ("inrustrialcraft_2:tin_dust", 0.8),
    ("inrustrialcraft_2:plantball", 0.7),
    ("inrustrialcraft_2:single_use_battery", 0.7),
    ("inrustrialcraft_2:iron_dust", 0.7),
    ("inrustrialcraft_2:gold_dust", 0.7),
    ("inrustrialcraft_2:tin_ore", 0.7),
];

/// One of `ItemScrapbox#getDrop`'s rolls: 2^24 steps across the total weight.
const STEPS: u32 = 1 << 24;

pub fn register(r: &mut dyn Registrar) {
    let scrap = r.item_key(SCRAP_BOX);
    r.item_part(scrap, ScrapBox);
    let can = r.item_key(FILLED_TIN);
    r.item_part(can, TinCan);
    let cell = r.item_key(EMPTY_CELL);
    r.item_part(cell, EmptyCell);
}

struct ScrapBox;

#[mod_api::horizon_part]
impl ItemPart for ScrapBox {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if !game.consume_held() {
            return None;
        }
        if let Some(item) = drop(&mut game) {
            game.give(&kit::made(item, 1));
        }
        Some(InteractionResult::Success)
    }
}

/// `ItemScrapbox#getDrop`: the first drop whose running weight reaches the roll.
pub(super) fn drop(game: &mut Game) -> Option<&'static str> {
    let total: f32 = DROPS.iter().map(|&(_, weight)| weight).sum();
    let roll = kit::roll(game, STEPS) as f32 / STEPS as f32 * total;
    let mut upper = 0.0;
    for &(item, weight) in DROPS {
        upper += weight;
        if upper >= roll {
            return Some(item);
        }
    }
    None
}

const BOOZE: &str = "inrustrialcraft_2:booze_mug";
const COFFEE: &str = "inrustrialcraft_2:coffee";
const DARK_COFFEE: &str = "inrustrialcraft_2:dark_coffee";
const MILK_COFFEE: &str = "inrustrialcraft_2:coffee_with_milk";
const TERRA_WART: &str = "inrustrialcraft_2:terra_wart";
const FILLED_TIN: &str = "inrustrialcraft_2:filled_tin_can";
/// What the terra wart ends (`ItemTerraWart`).
const CURED: [&str; 5] = [
    "minecraft:nausea",
    "minecraft:mining_fatigue",
    "minecraft:hunger",
    "minecraft:slowness",
    "minecraft:weakness",
];

/// The kind of a filled can (`canner::can_kind`).
pub fn can_kind(can: &ItemStack) -> i32 {
    let data = bridge::custom_data(can);
    let kind = data.get(super::canner::CAN_KIND);
    kind.and_then(|kind| kind.parse().ok()).unwrap_or(0)
}

/// `ItemTinCan`: a heart back, and the effect of the food that was canned.
pub fn canned(game: &mut Game, living: LivingRef, kind: i32) {
    living.heal(game.host, 2.0);
    let effects: &[(&str, i32, i32)] = match kind {
        1 if kit::roll(game, 10) < 8 => &[("minecraft:hunger", 300, 0)],
        2 => &[("minecraft:poison", 100, 0)],
        3 if kit::roll(game, 10) < 3 => &[("minecraft:hunger", 600, 0)],
        4 => &[("minecraft:regeneration", 50, 0)],
        5 => &[
            ("minecraft:regeneration", 300, 3),
            ("minecraft:resistance", 3000, 0),
            ("minecraft:fire_resistance", 3000, 0),
        ],
        _ => &[],
    };
    for &(key, duration, amplifier) in effects {
        give(game, living, key, duration, amplifier);
    }
}

/// A can of what was bad food says so.
struct TinCan;

#[mod_api::horizon_part]
impl ItemPart for TinCan {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if (1..=3).contains(&can_kind(event.stack)) {
            let line = Text::literal("This looks bad...");
            event.lines.push((line, 0xAA_AAAA));
        }
    }
}
/// What a drink or a food does once it is finished (`onFoodEaten`): its effects come now, not when
/// the use starts. The eaten item's nutrition is its food component's, the game's.
pub fn finished(host: &mut dyn ServerHost, stack: &ItemStack) {
    let Some(player) = host.acting_player() else {
        return;
    };
    let Some(mut game) = Game::new(host).map(|game| game.with_player(player.uuid(), Some(stack)))
    else {
        return;
    };
    let Some(living) = kit::player(&game) else {
        return;
    };
    match game.item_id(stack.item()).as_str() {
        BOOZE => barrel::drink(&mut game, living, barrel::value_of(stack)),
        COFFEE => coffee(&mut game, living, 0),
        DARK_COFFEE => coffee(&mut game, living, 1),
        MILK_COFFEE => coffee(&mut game, living, 2),
        TERRA_WART => {
            for key in CURED {
                if let Some(key) = game.host.effect_key(key) {
                    living.remove_effect(game.host, key);
                }
            }
        }
        FILLED_TIN => canned(&mut game, living, can_kind(stack)),
        _ => {}
    }
}

/// `ItemMugCoffee.onFoodEaten`: speed and haste go up, the cold coffee (meta 0) less; a strong one
/// (meta 2) two levels less. From level 3 it brings nausea, from 4 instant damage.
fn coffee(game: &mut Game, living: LivingRef, meta: i32) {
    let max = match meta {
        0 => 1,
        1 => 5,
        _ => 6,
    };
    let mut highest = 0;
    for key in ["minecraft:speed", "minecraft:haste"] {
        highest = highest.max(amplify(game, living, key, meta, max));
    }
    if meta == 2 {
        highest -= 2;
    }
    if highest >= 3 {
        give(game, living, "minecraft:nausea", (highest - 2) * 200, 0);
        if highest >= 4 {
            give(game, living, "minecraft:instant_damage", 1, highest - 3);
        }
    }
}

/// `ItemMugCoffee.amplifyEffect`: one level more up to `max`, and time added; a new effect lasts 300
/// ticks. Returns the level the effect is at now.
fn amplify(game: &mut Game, living: LivingRef, key: &str, meta: i32, max: i32) -> i32 {
    let Some((duration, amplifier)) = current(game, living, key) else {
        give(game, living, key, 300, 0);
        return 1;
    };
    let amplifier = if amplifier < max {
        amplifier + 1
    } else {
        amplifier
    };
    let extra = if meta == 0 { 600 } else { 1200 };
    give(game, living, key, duration + extra, amplifier);
    amplifier
}

/// The ticks left and the amplifier of effect `key` on `living`; None when it has none.
pub fn current(game: &Game, living: LivingRef, key: &str) -> Option<(i32, i32)> {
    let key = game.host.effect_key(key)?;
    living
        .effects(&*game.host)?
        .iter()
        .find(|effect| effect.id == key)
        .map(|effect| (effect.duration, effect.amplifier))
}

/// Gives `living` effect `key` for `duration` ticks at `amplifier`, replacing any it has.
pub fn give(game: &mut Game, living: LivingRef, key: &str, duration: i32, amplifier: i32) {
    if let Some(key) = game.host.effect_key(key) {
        let effect = ActiveEffect::new(key, duration, amplifier, false, true, true);
        living.add_effect(game.host, &effect);
    }
}

struct EmptyCell;

#[mod_api::horizon_part]
impl ItemPart for EmptyCell {
    /// `ItemCell#func_77659_a`: the water or lava source the player looks at becomes a cell of it.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let sight = game.sight()?;
        let (at, cell) = aimed(&game, sight)?;
        if !game.give_whole(&kit::made(cell, 1)) {
            return None;
        }
        game.set_block(at, "minecraft:air");
        game.consume_held();
        Some(InteractionResult::Success)
    }
}

/// The first water or lava source the view runs into within `REACH`, with the cell it fills. The
/// ray is walked in twentieths of a block; any other solid block in the way stops it.
fn aimed(game: &Game, [eye, view]: [[f64; 3]; 2]) -> Option<([i32; 3], &'static str)> {
    let mut last = None;
    for step in 0..=(REACH * 20.0) as i32 {
        let t = f64::from(step) / 20.0;
        let at = [0, 1, 2].map(|axis| (eye[axis] + view[axis] * t).floor() as i32);
        if last == Some(at) {
            continue;
        }
        last = Some(at);
        let id = game.native_block(at);
        let cell = match id.as_str() {
            "minecraft:water" => WATER_CELL,
            "minecraft:lava" => LAVA_CELL,
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => continue,
            _ => return None,
        };
        if game.native_block_property(at, "level").as_deref() == Some("0") {
            return Some((at, cell));
        }
    }
    None
}
