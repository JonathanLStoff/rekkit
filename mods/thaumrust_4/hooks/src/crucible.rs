use crate::{flux, knowledge, tags};
use mod_api::*;
use rekkit_hooks::game::{Game, Stack};
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use tc::aspect::{ASPECTS, AspectList};
use tc::crucible::{Above, BOIL_HEAT, Crucible, Dissolve, Effect, Recipe, WATER_CAP};
use tc::trees::Dice;

const BLOCK: &str = "thaumrust_4:crucible";
const KEY: &str = "Crucible";
const WAND: &str = "thaumrust_4:wand";
const BUCKET: &str = "minecraft:water_bucket";
const BOTTLE: &str = "minecraft:glass_bottle";
const HEATERS: [&str; 5] = [
    "minecraft:fire",
    "minecraft:soul_fire",
    "minecraft:lava",
    "minecraft:magma_block",
    "thaumrust_4:nitor",
];
const MADE: &str = "thaumrust_4.crucible";
const REACH: f64 = 16.0;
const WATER_BUCKET: i32 = 1000;
const WATER_BOTTLE: i32 = 333;
const WATER_DEFAULT: u32 = 0x3F76E4;
const UV: [f32; 4] = [0.0, 0.0, 32.0, 32.0];
const SURFACE: &str = "minecraft:block/water_still";
const SURFACE_QUAD: [[f32; 3]; 4] = [
    [0.0625, 0.8125, 0.0625],
    [0.9375, 0.8125, 0.0625],
    [0.9375, 0.8125, 0.9375],
    [0.0625, 0.8125, 0.9375],
];

static RECIPES: OnceLock<Vec<Recipe>> = OnceLock::new();

fn recipes() -> &'static [Recipe] {
    RECIPES.get_or_init(|| {
        crate::index::CRUCIBLE
            .iter()
            .map(|(_, text)| Recipe::parse(text).expect("thaumrust_4 crucible recipe"))
            .collect()
    })
}

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    water: i32,
    heat: i32,
    counter: i64,
    aspects: Vec<(String, i32)>,
}

fn load(nbt: &Compound) -> (Crucible, i64) {
    let saved: Saved = machine::get(nbt, KEY).unwrap_or_default();
    let mut aspects = AspectList::new();
    for (tag, amount) in &saved.aspects {
        aspects.add(tag, *amount);
    }
    (
        Crucible {
            water: saved.water,
            heat: saved.heat,
            aspects,
        },
        saved.counter,
    )
}

fn save(nbt: &mut Compound, crucible: &Crucible, counter: i64) {
    let saved = Saved {
        water: crucible.water,
        heat: crucible.heat,
        counter,
        aspects: crucible
            .aspects
            .iter()
            .map(|(tag, amount)| (tag.to_owned(), amount))
            .collect(),
    };
    machine::put(nbt, KEY, &saved);
}

struct Mix(u64);

impl Dice for Mix {
    fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from((self.0 >> 33) % u64::from(bound)).unwrap_or(0)
    }
}

fn seed(pos: [i32; 3], time: i64) -> Mix {
    let [x, y, z] = pos.map(|v| v as u64);
    Mix(((time as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (x << 40) ^ (y << 20) ^ z) | 1)
}

fn fill(game: &mut Game<'_>, pos: [i32; 3], amount: i32) -> bool {
    game.native_with_mod_block_entity(pos, |other| {
        let (mut crucible, counter) = load(&other.nbt);
        if crucible.water + amount > WATER_CAP {
            return false;
        }
        crucible.water += amount;
        save(&mut other.nbt, &crucible, counter);
        true
    })
    .unwrap_or(false)
}

fn cancel(event: &mut RightClickBlockEvent<'_>) {
    event.cancelled = true;
    *event.cancellation_result = InteractionResult::Success;
}

pub struct CruciblePart;

#[mod_api::horizon_part]
impl BlockPart for CruciblePart {
    fn has_analog_output(&self, _: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let BlockPos { x, y, z } = event.pos;
        let Some(nbt) = level.block_entity_data_at([x, y, z]) else {
            return;
        };
        let (crucible, _) = load(&nbt);
        event.output = crucible.water.clamp(0, WATER_CAP) * 15 / WATER_CAP;
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CruciblePart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == BLOCK {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let fire = HEATERS.contains(&game.native_block([pos[0], pos[1] - 1, pos[2]]).as_str());
        let above = match game.native_block([pos[0], pos[1] + 1, pos[2]]).as_str() {
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => Above::Air,
            _ => Above::Solid,
        };
        let (mut crucible, mut counter) = load(&event.entity.nbt);
        crucible.heat_step(fire, 0);
        let mut dice = seed(pos, game.game_time());
        for effect in crucible.tick(&mut counter, above, &mut dice) {
            match effect {
                Effect::Flux(_) => flux::spill(&mut game, pos, 1),
                Effect::Sync => game.sync(pos),
            }
        }
        save(&mut event.entity.nbt, &crucible, counter);
    }

    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        if event.block != BLOCK {
            return;
        }
        let (crucible, _) = load(&event.entity.nbt);
        if crucible.water <= 0 {
            return;
        }
        let mut sum = [0i64; 3];
        let mut weight = 0i64;
        for (tag, amount) in crucible.aspects.iter() {
            let colour = ASPECTS
                .iter()
                .find(|aspect| aspect.tag == tag)
                .map_or(WATER_DEFAULT, |aspect| aspect.colour);
            let w = i64::from(amount.max(1));
            sum[0] += w * i64::from((colour >> 16) & 0xFF);
            sum[1] += w * i64::from((colour >> 8) & 0xFF);
            sum[2] += w * i64::from(colour & 0xFF);
            weight += w;
        }
        let rgb = if weight == 0 {
            WATER_DEFAULT
        } else {
            (((sum[0] / weight) as u32) << 16)
                | (((sum[1] / weight) as u32) << 8)
                | ((sum[2] / weight) as u32)
        };
        event
            .draw
            .quad(SURFACE, SURFACE_QUAD, UV, 0xFF00_0000 | rgb);
    }
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_block(pos) != BLOCK {
        return;
    }
    let spills = game
        .native_with_mod_block_entity(pos, |other| load(&other.nbt).0.remnants())
        .unwrap_or(0);
    flux::spill(&mut game, pos, spills);
}

fn near(host: &dyn ServerHost, at: [f64; 3]) -> Option<u128> {
    host.players()
        .server_players()
        .into_iter()
        .filter_map(|player| {
            let spot = player.entity().position(host)?;
            let apart: f64 = (0..3).map(|k| (spot[k] - at[k]).powi(2)).sum();
            (apart <= REACH * REACH).then_some((apart, player.uuid()))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, player)| player)
}

pub fn dropped(host: &mut dyn ServerHost, event: &EntityTickPostEvent<'_>) {
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let (Some(level), Some(at)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    let pos = at.map(|v| v.floor() as i32);
    let mut game = Game::at(host, level);
    if game.native_block(pos) != BLOCK {
        return;
    }
    if entity
        .tags(&*game.host)
        .is_some_and(|tags| tags.iter().any(|tag| tag == MADE))
    {
        return;
    }
    let ready = game
        .native_with_mod_block_entity(pos, |other| {
            let (crucible, _) = load(&other.nbt);
            crucible.water > 0 && crucible.heat > BOIL_HEAT
        })
        .unwrap_or(false);
    if !ready {
        return;
    }
    let thinker = near(game.host, at);
    let Some(stack) = game.lying(entity) else {
        return;
    };
    let item = stack.item.clone();
    let item_tags = tags::of(&stack);
    let up = [pos[0], pos[1] + 1, pos[2]];
    let fits: Vec<Recipe> = recipes()
        .iter()
        .filter(|recipe| crate::worktable::is_match(&*game.host, &recipe.catalyst, &item))
        .cloned()
        .collect();
    let out = game.native_with_mod_block_entity(pos, |other| {
        let (mut crucible, mut counter) = load(&other.nbt);
        let recipe = crucible
            .pick(
                &fits,
                &item,
                |_, _| true,
                |key| thinker.is_some_and(|player| knowledge::knows(player, key)),
            )
            .cloned();
        let out = crucible.dissolve(recipe.as_ref(), &item_tags, &mut counter);
        save(&mut other.nbt, &crucible, counter);
        out
    });
    if !matches!(out, Some(Dissolve::Craft(_) | Dissolve::Tags)) {
        return;
    }
    game.take_from_entity(entity, || true);
    if let Some(Dissolve::Craft(result)) = out {
        let made = Stack {
            item: result.id,
            count: result.count,
            damage: 0,
            extra: None,
        };
        if let Some(made) = game.engine(&made)
            && let Ok(Some(thrown)) = game.level.pop_resource(game.host, up, made)
        {
            thrown.add_tag(game.host, MADE);
        }
    }
}

pub fn right_click_block(host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    let (pos, player, held, hand) = (
        event.click.pos,
        event.click.player,
        event.click.stack,
        event.click.hand,
    );
    if hand != Hand::Main {
        return;
    }
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(player, held);
    if game.native_block(pos) != BLOCK {
        return;
    }
    let item = game.held().map(|s| s.item.clone()).unwrap_or_default();
    let (amount, back) = match item.as_str() {
        BUCKET => (WATER_BUCKET, "minecraft:bucket"),
        BOTTLE => (WATER_BOTTLE, "minecraft:glass_bottle"),
        "" | WAND if game.is_sneaking() => {
            let spills = game
                .native_with_mod_block_entity(pos, |other| {
                    let (mut crucible, counter) = load(&other.nbt);
                    let spills = crucible.remnants();
                    save(&mut other.nbt, &crucible, counter);
                    spills
                })
                .unwrap_or(0);
            flux::spill(&mut game, pos, spills);
            game.sync(pos);
            cancel(event);
            return;
        }
        _ => return,
    };
    if !fill(&mut game, pos, amount) {
        return;
    }
    cancel(event);
    game.consume_held();
    game.give(&Stack {
        item: back.into(),
        count: 1,
        damage: 0,
        extra: None,
    });
    game.sync(pos);
    game.play_sound(
        "minecraft:item.bucket.empty",
        pos.map(|v| f64::from(v) + 0.5),
        1.0,
        1.0,
    );
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("crucible")
        .blocks(&["crucible"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, CruciblePart) {
        log::error!("{BLOCK}: {error:?}");
    }
}
