use fo::machines::crates::CRATES;
use fo::machines::recipes::{EMPTY, FLUIDS, contents, filled};
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};
use std::sync::atomic::{AtomicU64, Ordering};

const PIPETTE: &str = "forustry:pipette";
const PIPETTE_MB: u32 = 1000;
const FLUID: &str = "fluid";
const AMOUNT: &str = "amount";

const KITS: [(&str, &str); 2] = [
    ("forustry:kit_pickaxe", "forustry:bronze_pickaxe"),
    ("forustry:kit_shovel", "forustry:bronze_shovel"),
];

const REMNANTS: [(&str, &str); 2] = [
    ("forustry:bronze_pickaxe", "forustry:broken_bronze_pickaxe"),
    ("forustry:bronze_shovel", "forustry:broken_bronze_shovel"),
];

const CRATE_DELAY: u32 = 40;
const REACH: f64 = 5.0;
const BUCKET: &str = "minecraft:bucket";

pub fn register(r: &mut dyn Registrar) {
    let wrench = r.item_key("forustry:wrench");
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
    r.block_part_tag("forustry:flammable", Wooden((5, 20)));
    r.block_part_tag("forustry:fireproof", Wooden((0, 0)));
    let apatite = r.block_key("forustry:ore_apatite");
    r.block_part(apatite, Gem);
    let fertilizer = r.item_key("forustry:fertilizer_compound");
    r.item_part(fertilizer, Fertilizer);
    for (id, flammability) in [
        ("forustry:fluid_ethanol", 300.0),
        ("forustry:fluid_biomass", 100.0),
    ] {
        let block = r.block_key(id);
        let size = 4.0 * flammability / 300.0;
        r.block_part(block, Fuel { block, size });
    }
    for (fluid, bucket) in FLUIDS.map(|(_, name)| (name, format!("forustry:bucket_{name}"))) {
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
    let glass = r.block_key("forustry:fluid_glass");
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

fn content(of: &str) -> String {
    match of.strip_prefix("#c:ingots/") {
        Some(metal) => format!("forustry:ingot_{metal}"),
        None => of.to_string(),
    }
}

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

fn turn(game: &mut Game, pos: [i32; 3], face: [i32; 3]) -> Option<InteractionResult> {
    let facing = game.native_block_property(pos, "facing")?;
    let names = |face: [i32; 3]| match face {
        [0, -1, 0] => "down",
        [0, 1, 0] => "up",
        [0, 0, -1] => "north",
        [0, 0, 1] => "south",
        [-1, 0, 0] => "west",
        _ => "east",
    };
    let mut to = names(face);
    if to == facing {
        to = names(face.map(|c| -c));
    }
    let around = match facing.as_str() {
        "north" => "east",
        "east" => "south",
        "south" => "west",
        _ => "north",
    };

    let turned = game.native_set_block_property(pos, "facing", to)
        || game.native_set_block_property(pos, "facing", around);
    turned.then_some(InteractionResult::Success)
}

fn stands_alone(game: &mut Game, pos: [i32; 3]) -> bool {
    let tied = ["hinge", "part", "short", "face"];
    if tied
        .iter()
        .any(|name| game.native_block_property(pos, name).is_some())
    {
        return false;
    }
    let extended = game.native_block_property(pos, "extended");
    let half = game.native_block_property(pos, "type");
    extended.as_deref() != Some("true") && !matches!(half.as_deref(), Some("left" | "right"))
}

#[mod_api::horizon_part]
impl ItemPart for Wrench {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if !game.native_block(pos).starts_with("minecraft:") || !stands_alone(&mut game, pos) {
            return None;
        }
        turn(&mut game, pos, event.click.hit.face)
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if !stands_alone(&mut game, event.pos) {
            return None;
        }
        turn(&mut game, event.pos, event.face)
    }
}

fn swap_one(game: &mut Game, count: u32, made: &str) {
    let made = stack_of(made, 1);
    if count == 1 {
        game.set_held(&made);
    } else {
        game.consume_held();
        game.give(&made);
    }
}

pub fn use_on_tank(
    game: &mut Game,
    id: &str,
    pos: [i32; 3],
    face: [i32; 3],
) -> Option<InteractionResult> {
    if id == PIPETTE {
        return Some(InteractionResult::Pass);
    }
    (!game.is_sneaking() && click_tank(game, pos, face)).then_some(InteractionResult::Success)
}

fn click_tank(game: &mut Game, pos: [i32; 3], face: [i32; 3]) -> bool {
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

fn emptied(full: &str) -> Option<String> {
    let kinds = EMPTY.iter().filter_map(|id| id.strip_suffix("_empty"));
    let mut kinds = kinds.filter(|kind| full.starts_with(kind));
    kinds.next().map(|kind| format!("{kind}_empty"))
}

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
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let empty = game.item_id(event.stack.item());

        let ours = |fluid: &str| empty != BUCKET || fluid == "forustry:fluid_milk";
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
}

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

struct Molten;

#[mod_api::horizon_part]
impl BlockPart for Molten {
    fn entity_inside(&self, _: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        event.apply(InsideEffect::LavaIgnite);
        let hurt = EntityWrite::Hurt {
            source: None,
            amount: 4.0,
        };

        event.run_after(InsideEffect::LavaIgnite, EntityWrite::SetFireTicks(300));
        event.run_after(InsideEffect::LavaIgnite, hurt);
    }

    fn is_fire_source(&self, _: &dyn LevelHost, _: &mut IsFireSourceEvent) -> Option<bool> {
        Some(true)
    }
}

struct Wooden((i32, i32));

#[mod_api::horizon_part]
impl BlockPart for Wooden {
    fn fire_odds(&self, _: &dyn LevelHost, _: &mut FireOddsEvent) -> Option<(i32, i32)> {
        Some(self.0)
    }
}
