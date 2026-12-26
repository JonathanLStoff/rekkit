// Right-clicking a block with a tool.

use super::rp2;
use super::world::offset;
use rp2::Direction;
use rp2::items::paint;
use rp2::items::seed_bag::{self, SeedBagInventory};
use rp2::logic::Gate;

type Game<'a> = super::super::Game<'a>;
type Stack = super::super::ItemStack;

/// The order a screwdriver turns a block's front; a value the block cannot face is skipped.
const TURNS: [&str; 6] = ["north", "east", "south", "west", "up", "down"];

fn rotate(game: &mut Game, pos: [i32; 3]) -> bool {
    if !game.native_block(pos).starts_with("rustpower_2:") {
        return false;
    }
    if sneaking(game) && super::gates::alter(game, pos, Gate::next_variant) {
        return true;
    }
    let Some(now) = game.native_block_property(pos, "facing") else {
        return false;
    };
    let at = TURNS.iter().position(|&f| f == now).unwrap_or(0);
    let turned = (1..TURNS.len())
        .any(|n| game.native_set_block_property(pos, "facing", TURNS[(at + n) % TURNS.len()]));
    if turned {
        let dim = game.dim.id();
        game.native_update_signal_neighbors(dim, pos);
    }
    turned
}

/// Uses a sonic screwdriver takes before it is flat.
const SONIC_CHARGE: u16 = 400;

/// Turns the block at `pos` with the screwdriver in hand, wearing it. A flat sonic one does
/// nothing, and is kept rather than broken.
fn screwdriver(game: &mut Game, pos: [i32; 3], sonic: bool) -> bool {
    if !sonic {
        let turned = rotate(game, pos);
        if turned {
            game.damage_held(1);
        }
        return turned;
    }
    let Some(mut held) = game.held().map(super::bridge::stack) else {
        return false;
    };
    if held.damage >= SONIC_CHARGE || !rotate(game, pos) {
        return false;
    }
    if !creative(game) {
        held.damage += 1;
        set_held(game, &held);
    }
    true
}

thread_local! {
    /// The block whose click the main hand took last, and when.
    static TAKEN: std::cell::Cell<Option<([i32; 3], i64)>> = const { std::cell::Cell::new(None) };
}

/// Runs `click` for the main hand only. The client also clicks with the off hand on a block it
/// expects nothing of: that is part of the same click, and would undo what the first one did.
pub fn one_hand(game: &mut Game, pos: [i32; 3], click: impl FnOnce(&mut Game) -> bool) -> bool {
    let now = game.world.game_time;
    if game.held_slot() != game.selected {
        return TAKEN
            .take()
            .is_some_and(|(at, when)| at == pos && (0..=2).contains(&(now - when)));
    }
    let taken = click(game);
    TAKEN.set(taken.then_some((pos, now)));
    taken
}

/// A click before the block's own: a screwdriver turns it, whatever screen it has, and
/// otherwise a toggle latch flips and a repeater takes its next delay.
pub fn click(game: &mut Game, pos: [i32; 3]) -> bool {
    match held_item(game).as_deref() {
        Some("rustpower_2:screwdriver") => screwdriver(game, pos, false),
        Some("rustpower_2:sonic_screwdriver") => screwdriver(game, pos, true),
        // A block with a screen opens it, unless the player sneaks.
        Some("rustpower_2:voltmeter") => {
            let shows = game.mod_menu_at((pos[0], pos[1], pos[2])).is_some();
            (sneaking(game) || !shows) && measure(game, pos)
        }
        _ => super::gates::alter(game, pos, Gate::click),
    }
}

/// Tells the player what a voltmeter reads at `pos`; false where there is nothing to read.
fn measure(game: &mut Game, pos: [i32; 3]) -> bool {
    let line = reading(game, pos);
    if let Some(line) = &line {
        tell(game, line);
    }
    line.is_some()
}

/// What a voltmeter says of the block at `pos`: its voltage, or its pipe's pressure.
fn reading(game: &mut Game, pos: [i32; 3]) -> Option<String> {
    let Some(high) = super::power::metered(game, pos) else {
        let psi = super::liquids::pressure(game, pos)?;
        return Some(format!("Reading {psi} psi"));
    };
    let entity = super::bridge::copy(game, pos)?;
    let number = |key: &str| entity.nbt.get(key).and_then(|v| v.parse::<f64>().ok());
    // The 10 kV line is kept in 100 V terms.
    let scale = if high { 100.0 } else { 1.0 };
    let volts = number("voltage").unwrap_or(0.0) * scale;
    let amps = number("current").unwrap_or(0.0) / scale;
    let watts = volts * amps;
    Some(format!("Reading {volts:.2}V {amps:.2}A ({watts:.2}W)"))
}

pub fn use_on(game: &mut Game, stack: &Stack, pos: [i32; 3], claimed: &mut bool) {
    match stack.item.strip_prefix("rustpower_2:").unwrap_or_default() {
        "screwdriver" => *claimed = screwdriver(game, pos, false),
        _ if paint::brush_paint(&stack.item).is_some() => {
            let color = paint::brush_paint(&stack.item).unwrap_or_default();
            *claimed = super::tubes::paint(game, pos, color);
            if *claimed && !creative(game) {
                let mut brush = super::bridge::stack(stack);
                paint::use_paint_brush(&mut brush);
                set_held(game, &brush);
            }
        }
        "sonic_screwdriver" => *claimed = screwdriver(game, pos, true),
        "voltmeter" => *claimed = measure(game, pos),
        _ => {}
    }
}

thread_local! {
    /// The entity the blow being dealt was struck at with an athame.
    static STRUCK: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
}

/// A player's blow starts: `entity` when it is an athame's.
pub fn strike(entity: Option<i32>) {
    STRUCK.set(entity);
}

/// Whether the hit on `entity` is that blow; a blow hits once.
pub fn struck(entity: i32) -> bool {
    STRUCK.get() == Some(entity) && STRUCK.take().is_some()
}

/// What a sickle cuts as a crop: plants a harvest sweeps up.
fn is_crop(block: &str) -> bool {
    matches!(
        block,
        "minecraft:wheat"
            | "minecraft:carrots"
            | "minecraft:potatoes"
            | "minecraft:beetroots"
            | "minecraft:short_grass"
            | "minecraft:tall_grass"
            | "minecraft:fern"
            | "minecraft:large_fern"
            | "minecraft:dead_bush"
            | "rustpower_2:flax_crop"
            | "rustpower_2:indigo_flower"
    )
}

/// A sickle breaking a crop cuts the 5x5 around it, and breaking leaves the 3x3x3, losing one
/// durability for each extra block.
pub fn harvest(game: &mut Game, pos: [i32; 3]) {
    let Some(held) = game.held().map(|s| s.item.clone()) else {
        return;
    };
    if !held.starts_with("rustpower_2:") || !held.ends_with("sickle") {
        return;
    }
    let broken = game.native_block(pos);
    let leaves = broken.ends_with("_leaves");
    if !leaves && !is_crop(&broken) {
        return;
    }
    let (wide, tall) = if leaves { (1, 1) } else { (2, 0) };
    for dx in -wide..=wide {
        for dy in -tall..=tall {
            for dz in -wide..=wide {
                let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
                let block = game.native_block(at);
                let cuts = if leaves {
                    block.ends_with("_leaves")
                } else {
                    is_crop(&block)
                };
                if at == pos || !cuts {
                    continue;
                }
                let Some(tool) = game.held().cloned() else {
                    // The sickle broke.
                    return;
                };
                let drops = super::world::drops(game, at, Some(&tool));
                super::world::set(game, at, "minecraft:air");
                for stack in drops {
                    game.pop_resource(at, stack);
                }
                game.damage_held(1);
            }
        }
    }
}

/// Using a paint can fills the first dry brush in the hotbar (`ItemPaintCan`).
pub fn dip(game: &mut Game, stack: &Stack) -> bool {
    if paint::can_paint(&stack.item).is_none() {
        return false;
    }
    for at in 0..9 {
        let Some(dry) = slot(game, at).filter(|s| s.count == 1) else {
            continue;
        };
        let mut can = super::bridge::stack(stack);
        let Some(brush) = paint::dip_paint_brush(&mut can, &super::bridge::stack(&dry)) else {
            continue;
        };
        set_slot(game, at, Some(&brush));
        if !creative(game) {
            set_held(game, &can);
        }
        return true;
    }
    false
}

/// A line in the acting player's chat (`native_chat` writes to the server's own, unseen).
fn tell(game: &mut Game, line: &str) {
    let uuid = game.acting_player_uuid();
    let uuid = uuid
        .iter()
        .fold(0u128, |id, &part| id << 32 | u128::from(part as u32));
    game.native_tell(uuid, super::super::Text::literal(line));
}

fn creative(game: &Game) -> bool {
    game.creative
}

/// Vanilla's number for blue wool.
const BLUE: u8 = 11;

/// Indigo dye used on the sheep `entity` turns its wool blue (`ItemDyeIndigo`).
pub fn dye_sheep(game: &mut Game, entity: i32) -> bool {
    let sheep = game
        .mobs
        .iter_mut()
        .find(|m| i64::from(m.id) == i64::from(entity) && !m.removed && m.alive());
    let Some(sheep) = sheep.filter(|m| !m.extra.sheared && m.extra.color != BLUE) else {
        return false;
    };
    sheep.extra.color = BLUE;
    sheep.needs_sync = true;
    if !creative(game)
        && let Some(mut held) = game.held().cloned()
    {
        held.count -= 1;
        *game.held_mut() = (held.count > 0).then_some(held);
    }
    true
}

/// A charged battery used in the air tops up the first tool or battery of the hotbar that needs
/// it (`ItemBattery.onItemRightClick`).
pub fn recharge(game: &mut Game, stack: &Stack) -> bool {
    if !rp2::is_bt_battery(&stack.item) {
        return false;
    }
    let before = super::bridge::stack(stack);
    let mut hotbar: Vec<Option<rp2::ItemStack>> = (0..9)
        .map(|n| slot(game, n).map(|s| super::bridge::stack(&s)))
        .collect();
    let was = hotbar.clone();
    let after = rp2::use_bt_battery(before.clone(), &mut hotbar, rp2::is_chargeable);
    if after == before {
        return false;
    }
    for (n, s) in hotbar.iter().enumerate().filter(|&(n, s)| *s != was[n]) {
        set_slot(game, n, s.as_ref());
    }
    set_held(game, &after);
    true
}

fn set_held(game: &mut Game, stack: &rp2::ItemStack) {
    *game.held_mut() = (stack.count > 0).then(|| super::bridge::engine_stack(stack));
}

/// Slot `slot` of the player's inventory, the hotbar first.
fn slot(game: &Game, slot: usize) -> Option<Stack> {
    game.inventory.get(slot)?.clone()
}

fn set_slot(game: &mut Game, slot: usize, stack: Option<&rp2::ItemStack>) {
    game.inventory[slot] = stack.map(super::bridge::engine_stack);
}

/// Flax seeds on the top of farmland become a crop there (`ItemCustomSeeds`).
pub fn plant(game: &mut Game, stack: &Stack, pos: [i32; 3], face: [i32; 3]) -> bool {
    if &*stack.item != "rustpower_2:flax_seeds" || face != [0, 1, 0] {
        return false;
    }
    let Some((crop, soil)) = seed_bag::crop(&stack.item) else {
        return false;
    };
    let above = [pos[0], pos[1] + 1, pos[2]];
    if game.native_block(pos) != soil || !super::world::is_air(&game.native_block(above)) {
        return false;
    }
    let planted = super::world::set(game, above, crop);
    if planted && !creative(game) {
        let mut left = super::bridge::stack(stack);
        left.count -= 1;
        set_held(game, &left);
    }
    planted
}

/// A seed bag used on the ground plants outward from there (`ItemSeedBag`).
pub fn sow(game: &mut Game, stack: &Stack, pos: [i32; 3], face: [i32; 3]) -> bool {
    if !is_seed_bag(stack) || face != [0, 1, 0] || sneaking(game) {
        return false;
    }
    let mut bag = bag_on(stack);
    let Some((crop, soil)) = bag.primary_seed_type().and_then(seed_bag::crop) else {
        return true;
    };
    let takes = |x, y, z| {
        game.native_block([x, y, z]) == soil
            && super::world::is_air(&game.native_block([x, y + 1, z]))
    };
    let planted = bag.spiral_plant((pos[0], pos[1], pos[2]), takes);
    for &(x, y, z) in &planted {
        super::world::set(game, [x, y, z], crop);
    }
    if !planted.is_empty() && !creative(game) {
        keep_bag(game, stack, &bag);
    }
    true
}

/// Sneaking with a seed bag takes in the player's seeds, or gives them back when there are none
/// to take. The original opens the bag's nine slots here; this engine has no menu for an item.
pub fn fill(game: &mut Game, stack: &Stack) -> bool {
    if !is_seed_bag(stack) || !sneaking(game) {
        return false;
    }
    let mut bag = bag_on(stack);
    let had = bag.total_seeds();
    for at in 0..36 {
        let Some(seeds) = slot(game, at).map(|s| super::bridge::stack(&s)) else {
            continue;
        };
        if seed_bag::crop(&seeds.item_id).is_some() && bag.can_add(&seeds) {
            let left = bag.add_seeds(seeds);
            set_slot(game, at, left.as_ref());
        }
    }
    if bag.total_seeds() == had {
        for seeds in std::mem::take(&mut bag.slots).into_iter().flatten() {
            give(game, &seeds);
        }
    }
    keep_bag(game, stack, &bag);
    true
}

fn is_seed_bag(stack: &Stack) -> bool {
    *stack.item == *seed_bag::SEED_BAG_ID
}

fn held_item(game: &Game) -> Option<String> {
    game.held().map(|s| s.item.to_string())
}

fn sneaking(game: &Game) -> bool {
    game.keys.contains(&super::super::KeyCode::ShiftLeft)
}

fn give(game: &mut Game, stack: &rp2::ItemStack) {
    if let Some(left) = game.give(super::bridge::engine_stack(stack)) {
        let at = game.native_player().map(|p| [p.x, p.y, p.z]);
        if let Some(at) = at {
            game.pop_resource(at.map(|v| v.floor() as i32), left);
        }
    }
}

fn bag_on(stack: &Stack) -> SeedBagInventory {
    SeedBagInventory::from_nbt(&super::bridge::custom_data(stack).into_iter().collect())
}

fn with_bag(stack: &Stack, bag: &SeedBagInventory) -> Stack {
    let mut new = stack.clone();
    super::bridge::set_custom_data(&mut new, bag.entries().iter());
    new.damage = u32::from(bag.wear());
    new
}

fn keep_bag(game: &mut Game, stack: &Stack, bag: &SeedBagInventory) {
    *game.held_mut() = Some(with_bag(stack, bag));
}

/// Seeds the acting player is about to pick up go into a bag of theirs in the hotbar.
pub fn picked_up(game: &mut Game, item: &str, count: u32, canceled: &mut bool) {
    const HOTBAR: usize = 9;
    /// How far from the player's feet an item they touch can be.
    const REACH: f64 = 3.0;
    if *canceled || seed_bag::crop(item).is_none() {
        return;
    }
    let Some(player) = game.native_player() else {
        return;
    };
    let near = |at: horizon_core::geometry::Vec3| {
        let off = [at.x - player.x, at.y - player.y, at.z - player.z];
        off.iter().all(|d| d.abs() < REACH)
    };
    let lying = game.dropped.iter().position(|d| {
        d.pickup_delay == 0 && *d.stack.item == *item && d.stack.count == count && near(d.position)
    });
    let Some(lying) = lying else {
        return;
    };
    let seeds = rp2::ItemStack::new(item, count);
    for at in 0..HOTBAR {
        let Some(stack) = slot(game, at).filter(is_seed_bag) else {
            continue;
        };
        let mut bag = bag_on(&stack);
        if bag.picks_up(&seeds) {
            game.inventory[at] = Some(with_bag(&stack, &bag));
            game.dropped.remove(lying);
            *canceled = true;
            return;
        }
    }
}

/// A placed machine turns its front to the player: for the blocks whose `facing` the content
/// declares, which vanilla's templates leave at the default.
pub fn orient(game: &mut Game, pos: [i32; 3]) {
    let block = game.native_block(pos);
    // A wire's or lamp's `facing` is where it is mounted, not its front.
    if !block.starts_with("rustpower_2:")
        || ["wire", "cable", "tube", "lamp", "fixture"]
            .iter()
            .any(|k| block.contains(k))
        || game.native_block_property(pos, "facing").is_none()
    {
        return;
    }
    let Some(player) = game.native_player() else {
        return;
    };
    let feet = [player.x, player.y, player.z];
    let ways = rp2::machine::placing::facing(&block, pos, feet, player.yaw);
    // A block without the first (up, down) refuses it and takes the second.
    if game.native_block_property(pos, "facing").as_deref() != Some(ways[0])
        && !game.native_set_block_property(pos, "facing", ways[0])
    {
        game.native_set_block_property(pos, "facing", ways[1]);
    }
}
