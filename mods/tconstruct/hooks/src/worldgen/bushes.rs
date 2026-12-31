use ex::worldgen;
use mod_api::*;
use rekkit_core::util::XorShift64;
use rekkit_hooks::{Game, Stack};
use std::sync::atomic::{AtomicU64, Ordering};

const SEARCH: i32 = 32;
const RIPE: &str = "3";
const GROW_ODDS: i32 = 20;
const LIGHT_LIMIT: i32 = 10;

pub struct Oreberry {
    pub block: BlockKey,
    pub metal: &'static str,
    pub node_chance: u32,
}

impl FeatureType for Oreberry {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        [ox, oy, oz]: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let mut anchor = None;
        for y in oy..oy + SEARCH {
            let here = context.block([ox, y, oz]);
            let below = context.block([ox, y - 1, oz]);
            match (here, below) {
                (Some(h), Some(b)) => {
                    if context.is_air(h) && !context.is_air(b) {
                        anchor = Some(y);
                        break;
                    }
                }
                _ => break,
            }
        }
        let Some(y) = anchor else {
            return Ok(false);
        };
        let cells = {
            let random = context.random();
            let mut draw = |n: u32| random.next_int_bound(n as i32) as u32;
            let value = draw(self.node_chance);
            worldgen::node_offsets(worldgen::node_for(value), &mut draw)
        };
        let mut placed = false;
        for [dx, dy, dz] in cells {
            let pos = [ox + dx, y + dy, oz + dz];
            let free = match context.block(pos) {
                Some(s) => context.is_air(s),
                None => false,
            };
            if free && context.ensure_can_write(pos) {
                let state = context.state_with(self.block, &[("metal", self.metal)]);
                context.set_block(pos, state, BlockUpdateFlags::CLIENTS);
                placed = true;
            }
        }
        Ok(placed)
    }
}

pub struct Bush;

fn berry(metal: &str) -> &'static str {
    match metal {
        "iron" => "tconstruct:iron_berry",
        "gold" => "tconstruct:gold_berry",
        "copper" => "tconstruct:copper_berry",
        "tin" => "tconstruct:tin_berry",
        "aluminum" => "tconstruct:aluminum_berry",
        _ => "tconstruct:silver_berry",
    }
}

fn yield_count(tick: i64) -> u32 {
    tick.rem_euclid(3) as u32 + 1
}

fn one_in(level: &mut dyn LevelWriteHost, odds: i32) -> bool {
    let Some(mut random) = level.random() else {
        return false;
    };
    let roll = random.next_int_bound(odds).unwrap_or(1);
    level.set_random(random);
    roll == 0
}

#[mod_api::horizon_part]
impl BlockPart for Bush {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let stage = level
            .state_property(event.state, "stage")
            .and_then(|value| value.parse::<i32>().ok())
            .unwrap_or(0);
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if stage >= 3 || level.raw_brightness(pos, 0) >= LIGHT_LIMIT || !one_in(level, GROW_ODDS) {
            return Flow::Cancel;
        }
        let states = level.block_states();
        if let Ok(next) = event.state.with(&states, "stage", &(stage + 1).to_string()) {
            level.set_block(
                pos,
                next,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            );
        }
        Flow::Cancel
    }

    fn entity_inside(&self, _: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        event.run_before(
            InsideEffect::ClearFreeze,
            EntityWrite::Hurt {
                source: None,
                amount: 1.0,
            },
        );
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if game.native_block_property(pos, "stage").as_deref() != Some(RIPE) {
            return None;
        }
        let metal = game.native_block_property(pos, "metal").unwrap_or_default();
        game.native_set_block_property(pos, "stage", "2");
        let count = yield_count(game.game_time());
        game.pop_resource(
            pos,
            Stack {
                item: berry(&metal).to_string(),
                count,
                damage: 0,
                extra: None,
            },
        );
        Some(InteractionResult::Success)
    }
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let block = game.native_block(pos);
    if !matches!(
        block.as_str(),
        "tconstruct:ore_berries_one" | "tconstruct:ore_berries_two"
    ) {
        return;
    }
    if game.native_block_property(pos, "stage").as_deref() != Some(RIPE) {
        return;
    }
    let metal = game.native_block_property(pos, "metal").unwrap_or_default();
    let count = yield_count(game.game_time());
    game.pop_resource(
        pos,
        Stack {
            item: berry(&metal).to_string(),
            count,
            damage: 0,
            extra: None,
        },
    );
}

static ORB_SEED: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);

struct EssenceUse;

#[mod_api::horizon_part]
impl ItemPart for EssenceUse {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if !matches!(event.hand, Hand::Main) {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let [x, y, z] = game.feet()?;
        let seed = ORB_SEED.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
        let value = 6 + XorShift64::new(seed).next_u64() % 14;
        let spawn = EntitySpawn::new(SpawnBody::General);
        let orb = game.level.spawn_entity(
            game.host,
            "minecraft:experience_orb",
            [x, y + 1.0, z],
            &spawn,
        )?;
        let mut nbt = Compound::default();
        nbt.insert("Value".into(), Tag::Short(value as i16));
        let _ = orb.merge_nbt(game.host, nbt);
        game.consume_held();
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let essence = r.item_key("tconstruct:essence_berry");
    r.item_part(essence, EssenceUse);
    let one = r.block_key("tconstruct:ore_berries_one");
    let two = r.block_key("tconstruct:ore_berries_two");
    r.block_part(one, Bush);
    r.block_part(two, Bush);
    let families: [(&str, BlockKey, &'static str, u32); 6] = [
        ("iron", one, "iron", 12),
        ("gold", one, "gold", 6),
        ("copper", one, "copper", 12),
        ("tin", one, "tin", 12),
        ("aluminum", two, "aluminum", 14),
        ("silver", two, "silver", 8),
    ];
    for (name, block, metal, node_chance) in families {
        r.register_feature_type(
            &format!("tconstruct:oreberry_{name}"),
            Vec::new(),
            Oreberry {
                block,
                metal,
                node_chance,
            },
        );
    }
}
