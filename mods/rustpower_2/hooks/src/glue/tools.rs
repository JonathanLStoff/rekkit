// Right-clicking a block with a tool.

use mod_api::{Compound, Tag};
use rp2;
use rp2::items::paint;
use rp2::items::seed_bag::{self, SeedBagInventory};
use rp2::logic::Gate;

use crate::Game;
use crate::Stack;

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
        game.native_update_signal_neighbors(pos);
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

/// A click before the block's own: a screwdriver turns it, whatever screen it has, and
/// otherwise a toggle latch flips and a repeater takes its next delay.
pub fn click(game: &mut Game, pos: [i32; 3]) -> bool {
    match held_item(game).as_deref() {
        Some("rustpower_2:screwdriver") => screwdriver(game, pos, false),
        Some("rustpower_2:sonic_screwdriver") => screwdriver(game, pos, true),
        _ => super::gates::alter(game, pos, Gate::click),
    }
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
        "voltmeter" => {
            if let Some(line) = reading(game, pos) {
                game.native_chat(&line);
                *claimed = true;
            }
        }
        _ => {}
    }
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
                let drops = game.block_drops_with(at, &tool);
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

fn creative(game: &Game) -> bool {
    game.is_creative()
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
    game.set_held(&super::bridge::engine_stack(stack));
}

/// Slot `slot` of the player's inventory, the hotbar first.
fn slot(game: &mut Game, slot: usize) -> Option<Stack> {
    game.slot(slot)
}

fn set_slot(game: &mut Game, slot: usize, stack: Option<&rp2::ItemStack>) {
    game.set_slot(slot, stack.map(super::bridge::engine_stack).as_ref());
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

/// Before its menu opens, seeds a bag still keeps the old way (as custom data) go into its slots.
pub fn settle(game: &mut Game, stack: &Stack) {
    let extra = stack.extra.as_deref();
    let old = SeedBagInventory::from_nbt(&super::bridge::custom_data_text(extra));
    if is_seed_bag(stack) && old.total_seeds() > 0 {
        keep_bag(game, stack, &bag_on(stack));
    }
}

/// The wear bars of the player's seed bags, after a menu may have changed what they hold.
pub fn weigh(game: &mut Game) {
    for at in 0..36 {
        let Some(mut bag) = slot(game, at).filter(is_seed_bag) else {
            continue;
        };
        let wear = u32::from(bag_on(&bag).wear());
        if bag.damage != wear {
            bag.damage = wear;
            game.set_slot(at, Some(&bag));
        }
    }
}

/// The item component that holds a bag's slots.
const CONTAINER: &str = "minecraft:container";

fn is_seed_bag(stack: &Stack) -> bool {
    *stack.item == *seed_bag::SEED_BAG_ID
}

fn held_item(game: &Game) -> Option<String> {
    game.held().map(|s| s.item.to_string())
}

fn sneaking(game: &Game) -> bool {
    game.is_sneaking()
}

fn bag_on(stack: &Stack) -> SeedBagInventory {
    let extra = stack.extra.as_deref();
    let patch = extra.and_then(rekkit_hooks::component_text::read);
    let Some(Tag::List(slots)) = patch.as_ref().and_then(|p| p.get(&CONTAINER.into())) else {
        return SeedBagInventory::from_nbt(&super::bridge::custom_data_text(extra));
    };
    let mut bag = SeedBagInventory::new();
    for entry in slots {
        let Tag::Compound(entry) = entry else {
            continue;
        };
        let at = entry.get(&"slot".into()).and_then(whole);
        let Some(Tag::Compound(item)) = entry.get(&"item".into()) else {
            continue;
        };
        if let Some(at) = at
            && let Some(slot) = bag.slots.get_mut(at as usize)
            && let Some(Tag::String(id)) = item.get(&"id".into())
        {
            let count = item.get(&"count".into()).and_then(whole).unwrap_or(1);
            *slot = Some(rp2::ItemStack::new(id.to_string_lossy(), count));
        }
    }
    bag
}

fn whole(tag: &Tag) -> Option<u32> {
    match tag {
        Tag::Byte(n) => u32::try_from(*n).ok(),
        Tag::Int(n) => u32::try_from(*n).ok(),
        _ => None,
    }
}

fn with_bag(game: &Game, stack: &Stack, bag: &SeedBagInventory) -> Option<Stack> {
    let mut new = game.engine(stack)?;
    if !super::bridge::custom_data(&new).is_empty() {
        super::bridge::set_custom_data(&mut new, &bag.entries(), None);
    }
    let full = bag.slots.iter().enumerate();
    let slots = full.filter_map(|(at, seeds)| {
        let seeds = seeds.as_ref()?;
        let mut item = Compound::default();
        item.insert("id".into(), Tag::String(seeds.item_id.as_str().into()));
        item.insert("count".into(), Tag::Int(seeds.count as i32));
        let mut entry = Compound::default();
        entry.insert("slot".into(), Tag::Int(at as i32));
        entry.insert("item".into(), Tag::Compound(item));
        Some(Tag::Compound(entry))
    });
    let mut patch = Compound::default();
    patch.insert(CONTAINER.into(), Tag::List(slots.collect()));
    if let Err(error) = new.apply_components(&patch) {
        log::error!("rustpower_2: a seed bag's contents could not be written: {error:?}");
        return None;
    }
    let mut new = game.stack(&new);
    new.damage = u32::from(bag.wear());
    Some(new)
}

fn keep_bag(game: &mut Game, stack: &Stack, bag: &SeedBagInventory) {
    if let Some(new) = with_bag(game, stack, bag) {
        game.set_held(&new);
    }
}

/// Seeds the player is about to pick up go into a bag of theirs in the hotbar: true if they did.
pub fn picked_up(game: &mut Game, lying: &Stack) -> bool {
    const HOTBAR: usize = 9;
    if seed_bag::crop(&lying.item).is_none() {
        return false;
    }
    let seeds = super::bridge::stack(lying);
    for at in 0..HOTBAR {
        let Some(stack) = slot(game, at).filter(is_seed_bag) else {
            continue;
        };
        let mut bag = bag_on(&stack);
        if bag.picks_up(&seeds)
            && let Some(new) = with_bag(game, &stack, &bag)
        {
            game.set_slot(at, Some(&new));
            return true;
        }
    }
    false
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
    let Some([yaw, _]) = game.look() else {
        return;
    };
    let Some(feet) = game.feet() else {
        return;
    };
    let ways = rp2::machine::placing::facing(&block, pos, feet, yaw);
    // A block without the first (up, down) refuses it and takes the second.
    if game.native_block_property(pos, "facing").as_deref() != Some(ways[0])
        && !game.native_set_block_property(pos, "facing", ways[0])
    {
        game.native_set_block_property(pos, "facing", ways[1]);
    }
}
