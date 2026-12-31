//! What Forestry's own items do when used: the wrench, the pipette, the kits and the full crates; and
//! the wood that burns.

use fo::machines::crates::CRATES;
use fo::machines::recipes::{EMPTY, FLUIDS, contents, filled};
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};
use std::sync::atomic::{AtomicU64, Ordering};

const PIPETTE: &str = "forestry:pipette";
const PIPETTE_MB: u32 = 1000;
const FLUID: &str = "fluid";
const AMOUNT: &str = "amount";
/// The kits, with the tool in each.
const KITS: [(&str, &str); 2] = [
    ("forestry:kit_pickaxe", "forestry:bronze_pickaxe"),
    ("forestry:kit_shovel", "forestry:bronze_shovel"),
];
/// What a broken tool leaves.
const REMNANTS: [(&str, &str); 2] = [
    ("forestry:bronze_pickaxe", "forestry:broken_bronze_pickaxe"),
    ("forestry:bronze_shovel", "forestry:broken_bronze_shovel"),
];
/// Ticks before what a crate held can be picked up.
const CRATE_DELAY: u32 = 40;
const REACH: f64 = 5.0;
const BUCKET: &str = "minecraft:bucket";

pub fn register(r: &mut dyn Registrar) {
    let wrench = r.item_key("forestry:wrench");
    r.item_part(wrench, Wrench);
    let pipette = r.item_key(PIPETTE);
    r.item_part(pipette, Pipette);
    for empty in EMPTY {
        let key = r.item_key(empty);
        r.item_part(key, EmptyContainer);
    }
    for (kit, tool) in KITS {
        let key = r.item_key(kit);
        r.item_part(
            key,
            Opened {
                of: tool,
                count: 1,
                delay: 0,
            },
        );
    }
    for (full, of) in CRATES {
        let key = r.item_key(full);
        r.item_part(
            key,
            Opened {
                of,
                count: 9,
                delay: CRATE_DELAY,
            },
        );
    }
    r.block_part_tag("forestry:flammable", Wooden((5, 20)));
    r.block_part_tag("forestry:fireproof", Wooden((0, 0)));
    let apatite = r.block_key("forestry:ore_apatite");
    r.block_part(apatite, Gem);
    let fertilizer = r.item_key("forestry:fertilizer_compound");
    r.item_part(fertilizer, Fertilizer);
    for (id, flammability) in [
        ("forestry:fluid_ethanol", 300.0),
        ("forestry:fluid_biomass", 100.0),
    ] {
        let block = r.block_key(id);
        let size = 4.0 * flammability / 300.0;
        r.block_part(block, Fuel { block, size });
    }
    for (fluid, bucket) in FLUIDS.map(|(_, name)| (name, format!("forestry:bucket_{name}"))) {
        // Water, lava and milk are other mods' buckets.
        if ["water", "lava", "milk"].contains(&fluid) {
            continue;
        }
        let flammability = match fluid {
            "ethanol" => 300.0,
            "biomass" => 100.0,
            "seed_oil" => 2.0,
            _ => 0.0,
        };
        let key = r.item_key(&bucket);
        r.item_part(
            key,
            Bucket {
                size: 4.0 * flammability / 300.0,
            },
        );
    }
    let glass = r.block_key("forestry:fluid_glass");
    r.block_part(glass, Molten);
}

fn stack_of(item: &str, count: u32) -> Stack {
    Stack {
        item: item.to_string(),
        count,
        damage: 0,
        extra: None,
    }
}

/// At the player's feet, free to pick up after `delay` ticks.
fn drop_at(game: &mut Game, [x, y, z]: [f64; 3], stack: &Stack, delay: u32) {
    let Some(made) = game.engine(stack) else {
        log::error!("there is no item {}", stack.item);
        return;
    };
    let level = game.level;
    if let Err(error) = level.spawn_item(game.host, x, y, z, made, delay) {
        log::error!("{} was not dropped: {error:?}", stack.item);
    }
}

/// The product of a crate's content: a tag's ingot is Forestry's own.
fn content(of: &str) -> String {
    match of.strip_prefix("#c:ingots/") {
        Some(metal) => format!("forestry:ingot_{metal}"),
        None => of.to_string(),
    }
}

/// A kit or a full crate: a right click takes one and drops what is in it.
struct Opened {
    of: &'static str,
    count: u32,
    delay: u32,
}

#[mod_api::horizon_part]
impl ItemPart for Opened {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let at = game.feet()?;
        if !game.consume_held() {
            return None;
        }
        drop_at(
            &mut game,
            at,
            &stack_of(&content(self.of), self.count),
            self.delay,
        );
        Some(InteractionResult::Success)
    }
}

/// The remnant of a bronze tool, when it breaks in a player's hand.
pub fn tool_broke(host: &mut dyn ServerHost, event: &PlayerDestroyItemEvent<'_>) {
    let id = event.item.to_string();
    let Some((_, left)) = REMNANTS.iter().find(|(tool, _)| *tool == id) else {
        return;
    };
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(event.player, None);
    if let Some(at) = game.feet() {
        drop_at(&mut game, at, &stack_of(left, 1), 0);
    }
}

struct Wrench;

#[mod_api::horizon_part]
impl ItemPart for Wrench {
    /// Turns the block to the side clicked, or from it if it faces there already (`rotateBlock`).
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let facing = game.native_block_property(event.pos, "facing")?;
        let names = |face: [i32; 3]| match face {
            [0, -1, 0] => "down",
            [0, 1, 0] => "up",
            [0, 0, -1] => "north",
            [0, 0, 1] => "south",
            [-1, 0, 0] => "west",
            _ => "east",
        };
        let mut to = names(event.face);
        if to == facing {
            to = names(event.face.map(|c| -c));
        }
        let around = match facing.as_str() {
            "north" => "east",
            "east" => "south",
            "south" => "west",
            _ => "north",
        };
        // A block that never faces up or down turns about its axis instead.
        let turned = game.native_set_block_property(event.pos, "facing", to)
            || game.native_set_block_property(event.pos, "facing", around);
        turned.then_some(InteractionResult::Success)
    }
}

/// Puts `made` in the place of one of the held item.
fn swap_one(game: &mut Game, count: u32, made: &str) {
    let made = stack_of(made, 1);
    if count == 1 {
        game.set_held(&made);
    } else {
        game.consume_held();
        game.give(&made);
    }
}

/// A click with a container on a block with tanks: a full one is emptied into them, an empty can,
/// capsule or refractory filled from them (`FluidHelper.handleRightClick`). An empty bucket opens
/// the screen (`BlockBase.onBlockActivated`).
pub fn click_tank(game: &mut Game, pos: [i32; 3], face: [i32; 3]) -> bool {
    let mut sides = Direction::ALL.into_iter();
    let Some(face) = sides.find(|side| side.normal() == face) else {
        return false;
    };
    let Some((id, count)) = game.held().map(|held| (held.item.clone(), held.count)) else {
        return false;
    };
    if let Some((fluid, bucket)) = contents(&id) {
        let mb = fluid.amount_mb;
        if game.fill_fluid(pos, face, &fluid.fluid_id, mb, false) != mb {
            return false;
        }
        game.fill_fluid(pos, face, &fluid.fluid_id, mb, true);
        if !game.is_creative()
            && let Some(empty) = bucket.or_else(|| emptied(&id))
        {
            swap_one(game, count, &empty);
        }
        return true;
    }
    if id == BUCKET || !EMPTY.contains(&id.as_str()) {
        return false;
    }
    let Some((fluid, PIPETTE_MB)) = game.drain_fluid(pos, face, PIPETTE_MB, false) else {
        return false;
    };
    let Some(full) = filled(&id, &fluid).filter(|full| game.key(full).is_some()) else {
        return false;
    };
    game.drain_fluid(pos, face, PIPETTE_MB, true);
    swap_one(game, count, &full);
    true
}

/// The empty container a full can, capsule or refractory was.
fn emptied(full: &str) -> Option<String> {
    let kinds = EMPTY.iter().filter_map(|id| id.strip_suffix("_empty"));
    let mut kinds = kinds.filter(|kind| full.starts_with(kind));
    kinds.next().map(|kind| format!("{kind}_empty"))
}

/// The still fluid block a player looks at (running fluid is looked through), taken out of the world if `wanted` says yes to it.
fn scoop(game: &mut Game, player: u128, wanted: impl Fn(&Game, &str) -> bool) -> Option<String> {
    let [eye, look] = game.sight()?;
    let (pos, fluid) = (0..=(REACH * 10.0) as i32).find_map(|step| {
        let along = f64::from(step) / 10.0;
        let pos: [i32; 3] = std::array::from_fn(|i| (eye[i] + look[i] * along).floor() as i32);
        let block = game.native_block(pos);
        let runs = game.host.fluid_key(&block).is_some()
            && game.native_block_property(pos, "level").as_deref() != Some("0");
        (!block.ends_with("air") && !runs).then_some((pos, block))
    })?;
    let player = game.host.player(player)?;
    let taken = game.host.fluid_key(&fluid).is_some()
        && wanted(game, &fluid)
        && player.may_interact(&*game.host, pos) == Some(true)
        && game.set_block(pos, "minecraft:air");
    taken.then_some(fluid)
}

struct EmptyContainer;

#[mod_api::horizon_part]
impl ItemPart for EmptyContainer {
    /// Takes a whole block of fluid, if there is such a full container (`onItemRightClick`).
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let empty = game.item_id(event.stack.item());
        // The game fills its bucket itself, but from milk with water.
        let ours = |fluid: &str| empty != BUCKET || fluid == "forestry:fluid_milk";
        let full = |game: &Game, fluid: &str| {
            let full = filled(&empty, fluid).filter(|_| ours(fluid));
            full.filter(|id| game.key(id).is_some())
        };
        let fluid = scoop(&mut game, event.player, |game, fluid| {
            full(game, fluid).is_some()
        })?;
        let full = full(&game, &fluid)?;
        swap_one(&mut game, event.stack.count(), &full);
        Some(InteractionResult::Success)
    }
}

struct Pipette;

/// The fluid in a pipette.
fn drawn(stack: &ItemStack) -> Option<(String, u32)> {
    let data = bridge::custom_data(stack);
    let mb = data.get(AMOUNT)?.parse().ok()?;
    Some((data.get(FLUID)?.clone(), mb))
}

fn hold(game: &mut Game, holds: Option<(&str, u32)>) {
    let mut stack = stack_of(PIPETTE, 1);
    if let Some((fluid, mb)) = holds {
        let Some(mut made) = game.engine(&stack) else {
            return;
        };
        let entries = [
            (FLUID.to_string(), fluid.to_string()),
            (AMOUNT.to_string(), mb.to_string()),
        ];
        bridge::set_custom_data(&mut made, &entries.into(), None);
        stack = game.stack(&made);
    }
    game.set_held(&stack);
}

#[mod_api::horizon_part]
impl ItemPart for Pipette {
    /// Fills from a tank while there is room, else gives back.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let holds = drawn(event.stack);
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let side = Direction::ALL
            .into_iter()
            .find(|side| side.normal() == event.face)?;
        let (fluid, mb) = holds.clone().unwrap_or_default();
        let room = PIPETTE_MB - mb.min(PIPETTE_MB);
        if room > 0
            && let Some((other, came)) = game.drain_fluid(event.pos, side, room, false)
            && (mb == 0 || other == fluid)
        {
            game.drain_fluid(event.pos, side, came, true)?;
            hold(&mut game, Some((&other, mb + came)));
            return Some(InteractionResult::Success);
        }
        let given = game.fill_fluid(event.pos, side, &fluid, mb, true);
        if given == 0 {
            return None;
        }
        let left = mb - given;
        hold(&mut game, (left > 0).then_some((fluid.as_str(), left)));
        Some(InteractionResult::Success)
    }

    /// An empty pipette takes a whole block of fluid.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if drawn(event.stack).is_some() {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let fluid = scoop(&mut game, event.player, |_, _| true)?;
        hold(&mut game, Some((&fluid, PIPETTE_MB)));
        Some(InteractionResult::Success)
    }
}

/// What a pipette holds, in its tooltip.
pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    const GREY: u32 = 0xFFAA_AAAA;
    if event.stack.item().id(host) != PIPETTE {
        return;
    }
    let Some((fluid, mb)) = drawn(event.stack) else {
        return;
    };
    let name = Text::translate(format!("block.{}", fluid.replace(':', ".")), Vec::new());
    event.lines.push((name, GREY));
    event.lines.push((Text::literal(format!("{mb} mb")), GREY));
}

/// Apatite ore gives 1 to 4 experience (`BlockResourceOre.dropBlockAsItemWithChance`).
struct Gem;

#[mod_api::horizon_part]
impl BlockPart for Gem {
    fn exp_drop(&self, _: &dyn LevelHost, event: &mut ExpDropEvent<'_>) -> Option<i32> {
        static BROKEN: AtomicU64 = AtomicU64::new(1);
        let nth = BROKEN.fetch_add(1, Ordering::Relaxed);
        let place = [event.pos.x, event.pos.y, event.pos.z];
        let seed = place.iter().fold(nth, |seed, &v| {
            seed.wrapping_mul(0x9E37_79B9).wrapping_add(v as u64)
        });
        let roll = super::rolls(seed).next_u64() >> 32;
        Some(1 + (roll % 4) as i32)
    }
}

/// `ItemForestryBonemeal`: a click grows a plant as bone meal does and uses one up.
struct Fertilizer;

#[mod_api::horizon_part]
impl ItemPart for Fertilizer {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if !game.level.bone_meal(game.host, event.pos) {
            return None;
        }
        game.consume_held();
        Some(InteractionResult::Success)
    }
}

/// A liquid that blows up when fire or lava is beside it (`BlockForestryFluid.updateTick`).
// shortcut: it looks when it is placed or a block beside it changes; the original also looks at
// random, which finds a fire on a corner. A mod's fluid block gets no random ticks yet.
struct Fuel {
    block: BlockKey,
    size: f32,
}

#[mod_api::horizon_part]
impl BlockPart for Fuel {
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        level.schedule_block_tick([x, y, z], self.block, 1);
        Flow::Continue
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let BlockPos { x, y, z } = event.pos;
        level.schedule_block_tick([x, y, z], self.block, 1);
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        const BURNING: [&str; 3] = ["minecraft:fire", "minecraft:soul_fire", "minecraft:lava"];
        let BlockPos { x, y, z } = event.pos;
        let near = (0..27).map(|i| [x + i % 3 - 1, y + i / 3 % 3 - 1, z + i / 9 - 1]);
        let burns = near.into_iter().any(|at| {
            let state = level.block_state(at);
            state
                .and_then(|state| level.state_block(state))
                .is_some_and(|id| BURNING.contains(&id))
        });
        if !burns {
            return Flow::Continue;
        }
        // The original leaves a fire here first, which the blast then takes or not.
        if let Some(fire) = level.block_state_id("minecraft:fire") {
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            level.set_block([x, y, z], fire, flags);
        }
        level.explode(
            None,
            [f64::from(x), f64::from(y), f64::from(z)],
            self.size,
            true,
            ExplosionInteraction::Block,
            ExplosionSettings::default(),
        );
        Flow::Cancel
    }
}

/// In the Nether a poured liquid blows up if it is flammable, else it boils away
/// (`ItemLiquidContainer.tryPlaceLiquidAtPosition`).
struct Bucket {
    size: f32,
}

#[mod_api::horizon_part]
impl ItemPart for Bucket {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.level.dimension().id(&*game.host).as_deref() != Some("minecraft:the_nether") {
            return None;
        }
        let at: [i32; 3] = std::array::from_fn(|i| event.pos[i] + event.face[i]);
        let there = game.native_block(at);
        if !there.ends_with("air") && game.host.fluid_key(&there).is_none() {
            return None;
        }
        let level = game.level;
        if self.size > 0.0 {
            let _ = level.explode(
                game.host,
                None,
                at.map(f64::from),
                self.size,
                true,
                ExplosionInteraction::Block,
                ExplosionSettings::default(),
            );
        } else {
            let middle = at.map(|c| f64::from(c) + 0.5);
            game.play_sound("minecraft:block.fire.extinguish", middle, 0.5, 2.6);
        }
        if !game.is_creative() {
            swap_one(&mut game, 1, BUCKET);
        }
        Some(InteractionResult::Success)
    }
}

/// Molten glass is of lava's material: it burns who is in it and keeps a fire above it alive.
struct Molten;

#[mod_api::horizon_part]
impl BlockPart for Molten {
    fn entity_inside(&self, _: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        event.apply(InsideEffect::LavaIgnite);
        let hurt = EntityWrite::Hurt {
            source: None,
            amount: 4.0,
        };
        // The engine drops this effect of a mod's part: the 15 seconds are set by hand.
        event.run_after(InsideEffect::LavaIgnite, EntityWrite::SetFireTicks(300));
        event.run_after(InsideEffect::LavaIgnite, hurt);
    }

    fn is_fire_source(&self, _: &dyn LevelHost, _: &mut IsFireSourceEvent) -> Option<bool> {
        Some(true)
    }
}

/// The woods, fireproof or not: the engine asks for (ignite, burn), and else gives a block those of its
/// template.
struct Wooden((i32, i32));

#[mod_api::horizon_part]
impl BlockPart for Wooden {
    fn fire_odds(&self, _: &dyn LevelHost, _: &mut FireOddsEvent) -> Option<(i32, i32)> {
        Some(self.0)
    }
}
