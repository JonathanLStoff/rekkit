//! What the devices share: the stacks as the domain sees them, block entity slots, the lit state,
//! sounds, the containers and their screens.

use ee2::item::Item;
use mod_api::*;
use rekkit_hooks::{Entity, Game, Stack, bridge};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

/// The custom data key a Klein star keeps its points under.
pub const POINTS: &str = "points";

/// The stack as the devices see it: its count and damage, stack size, bar and Klein points.
pub fn seen(game: &Game, item: &ItemStack) -> Item {
    let mut out = Item::new(&game.item_id(item.item()), item.count());
    out.stack = bridge::stack(&game.stack(item));
    out.stack.max_stack_size = game.host.max_stack_size(item.item()).unwrap_or(64);
    out.max_damage = game.host.max_damage(item.item()).unwrap_or(0);
    out.points = bridge::custom_data(item)
        .get(POINTS)
        .and_then(|text| text.parse().ok())
        .unwrap_or(0);
    out
}

/// The engine stack of a device's item; a Klein star's bar follows its points.
pub fn made(game: &Game, item: &Item) -> Option<ItemStack> {
    let damage = match item.star() {
        Some(star) => star.damage(item.points),
        None => u32::from(item.stack.damage),
    };
    let stack = Stack {
        item: item.id().to_string(),
        count: item.stack.count,
        damage,
        extra: item.stack.extra.clone(),
    };
    let mut out = game.engine(&stack)?;
    if item.star().is_some() {
        let points = HashMap::from([(POINTS.to_string(), item.points.to_string())]);
        bridge::set_custom_data(&mut out, &points, None);
    }
    Some(out)
}

/// Every slot of the block entity at `pos`, as the devices see them.
pub fn slots(game: &Game, pos: [i32; 3]) -> Vec<Option<Item>> {
    game.item_slots(pos)
        .iter()
        .map(|slot| slot.as_ref().map(|stack| seen(game, stack)))
        .collect()
}

/// Writes back the slots of `now` that differ from `before`.
pub fn save_slots(game: &mut Game, pos: [i32; 3], before: &[Option<Item>], now: &[Option<Item>]) {
    for (slot, (old, new)) in before.iter().zip(now).enumerate() {
        if old == new {
            continue;
        }
        let Ok(index) = u32::try_from(slot) else {
            continue;
        };
        let stack = match new {
            Some(item) => match made(game, item) {
                Some(stack) => Some(stack),
                None => continue,
            },
            None => None,
        };
        game.set_item_slot(pos, index, stack);
    }
}

/// Runs `tick` on the device and saves what it changed.
pub fn ticked(
    host: &mut dyn ServerHost,
    event: &mut BlockEntityTickEvent<'_>,
    tick: impl FnOnce(&mut Game, [i32; 3], &mut Entity),
) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
    tick(&mut game, event.pos, &mut entity);
    if *entity != *event.entity {
        *event.entity = (*entity).clone();
    }
}

/// The `facing` property of the block at `pos`; north when it has none.
pub fn facing(game: &Game, pos: [i32; 3]) -> String {
    game.native_block_property(pos, "facing")
        .unwrap_or_else(|| "north".to_string())
}

/// Sets a boolean property of the block at `pos`, only when it changes.
pub fn set_flag(game: &mut Game, pos: [i32; 3], property: &str, on: bool) {
    let on = if on { "true" } else { "false" };
    if game.native_block_property(pos, property).as_deref() != Some(on) {
        game.native_set_block_property(pos, property, on);
    }
}

/// A sound of this mod at `at`.
pub fn sound(game: &mut Game, at: [f64; 3], name: &str, volume: f32, pitch: f32) {
    game.play_sound(&format!("equivalent_rust_2:{name}"), at, volume, pitch);
}

/// `getRealSunStatus`: the light value above the block, plus one. A dimension without sky gives 16.
pub fn light(game: &Game, pos: [i32; 3]) -> i32 {
    if game.level.dimension() == DimensionKey::NETHER {
        return 16;
    }
    let (block, sky) = game.native_light([pos[0], pos[1] + 1, pos[2]]);
    let (rain, thunder) = game.native_weather();
    let darken = sky_darken(game.native_day_time(), rain, thunder);
    i32::from(block).max(i32::from(sky) - darken) + 1
}

/// `World.skyDarken`: how far the sky's light is cut at this time and weather, 0 to 11.
fn sky_darken(time: i64, rain: f32, thunder: f32) -> i32 {
    let f = celestial_angle(time);
    let sun = (1.0 - ((f * TAU).cos() * 2.0 + 0.5)).clamp(0.0, 1.0);
    let d = 1.0 - (1.0 - sun) * (1.0 - rain * 5.0 / 16.0) * (1.0 - thunder * 5.0 / 16.0);
    (d * 11.0) as i32
}

/// `World.getCelestialAngle`: the fraction of the day, eased towards the noon and midnight.
fn celestial_angle(time: i64) -> f32 {
    let day = u16::try_from(time.rem_euclid(24000)).unwrap_or(0);
    let mut f = f32::from(day) / 24000.0 - 0.25;
    if f < 0.0 {
        f += 1.0;
    }
    if f > 1.0 {
        f -= 1.0;
    }
    let eased = 1.0 - ((f * PI).cos() + 1.0) / 2.0;
    f + (eased - f) / 3.0
}

/// A random number under `n`, from the level.
pub fn roll(game: &mut Game, n: u32) -> u32 {
    let bound = i32::try_from(n).unwrap_or(i32::MAX);
    let level = game.level;
    let roll = level.with_random(game.host, |random| random.next_int_bound(bound));
    let roll = roll.and_then(Result::ok);
    roll.map_or(0, i32::unsigned_abs)
}

/// The block's container: its slots, which hoppers reach from each face, and the menu
/// `equivalent_rust_2:<name>` that shows them, declared in the mod's content.
pub fn container(r: &mut dyn Registrar, name: &str, slots: usize, sides: [&[usize]; 3]) {
    let block = r.block_key(&format!("equivalent_rust_2:{name}"));
    let [below, above, around] = sides.map(<[usize]>::to_vec);
    let faces = [
        below,
        above,
        around.clone(),
        around.clone(),
        around.clone(),
        around,
    ];
    r.block_container(
        &block,
        ModContainer {
            slots,
            menu: Some(format!("equivalent_rust_2:{name}")),
            inputs: (0..slots).collect(),
            outputs: (0..slots).collect(),
            faces,
        },
    );
}

/// A screen `size` big: a slot at each of `places`, the player's inventory at `inventory`. The
/// mod draws the background and the labels.
pub fn screen(size: [f32; 2], places: &[[f32; 2]], inventory: [f32; 2]) -> Screen {
    Screen {
        width: size[0],
        height: size[1],
        slots: places.iter().copied().map(Some).collect(),
        inventory_x: inventory[0],
        inventory_y: inventory[1],
        own_labels: true,
        own_background: true,
        ..Screen::default()
    }
}
