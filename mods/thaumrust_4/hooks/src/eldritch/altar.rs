use crate::creature::{CULTIST_CLERIC, CULTIST_KNIGHT, GUARDIAN, PREFIX};
use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};

const ALTAR: &str = "thaumrust_4:eldritch_altar";
const BLOCK: &str = "eldritch_altar";
const KEY: &str = "eldritch_altar";
const FIRST_SPAWN: i64 = 80;
const SPAWN_EVERY: i64 = 40;
const NEAR_MIN: i32 = 4;
const NEAR_SPAN: u32 = 7;
const DEPTH_SPAN: u32 = 4;
const TRIES: usize = 16;
const SPAWN_TYPE_CULTISTS: u8 = 0;
const SPAWN_TYPE_GUARDIAN: u8 = 1;
const CLERIC_CORNERS: [[i32; 2]; 4] = [[2, 2], [2, -2], [-2, 2], [-2, -2]];
const CULTIST_BOX: [f64; 3] = [24.0, 16.0, 24.0];
const CULTIST_CAP: usize = 8;
const DARK_LIGHT: u8 = 8;
const AIR: &str = "minecraft:air";
const CAVE_AIR: &str = "minecraft:cave_air";
const VOID_AIR: &str = "minecraft:void_air";

#[derive(Default, Serialize, Deserialize)]
struct Altar {
    #[serde(default)]
    spawner: bool,
    #[serde(default)]
    spawntype: u8,
    #[serde(default, rename = "spawnedClerics")]
    spawned_clerics: bool,
    #[serde(default)]
    counter: i64,
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, bound: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from((self.0 >> 33) % u64::from(bound.max(1))).unwrap_or(0)
    }

    fn offset(&mut self, span: u32, min: i32) -> i32 {
        let sign = if self.below(2) == 0 { 1 } else { -1 };
        sign * (min + self.below(span) as i32)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("eldritch_altar")
        .blocks(&[BLOCK])
        .build();
    if let Err(error) = r.block_entity_part(&entity, AltarPart) {
        log::error!("{ALTAR}: {error:?}");
    }
}

pub fn arm(game: &mut Game<'_>, pos: [i32; 3]) {
    game.native_with_mod_block_entity(pos, |other| {
        let mut state: Altar = machine::get(&other.nbt, KEY).unwrap_or_default();
        state.spawner = true;
        state.spawntype = SPAWN_TYPE_GUARDIAN;
        machine::put(&mut other.nbt, KEY, &state);
    });
}

struct AltarPart;

#[mod_api::horizon_part]
impl BlockPart for AltarPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for AltarPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == ALTAR {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut state: Altar = machine::get(&event.entity.nbt, KEY).unwrap_or_default();
        if !state.spawner {
            return;
        }
        state.counter += 1;
        let due = state.counter >= FIRST_SPAWN && (state.counter - FIRST_SPAWN) % SPAWN_EVERY == 0;
        if due {
            let mut rng = Rng(
                (game.game_time() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    ^ (u64::from(pos[0] as u32) << 40)
                    ^ (u64::from(pos[1] as u32) << 20)
                    ^ u64::from(pos[2] as u32)
                    ^ (state.counter as u64)
                    | 1,
            );
            if state.spawntype == SPAWN_TYPE_CULTISTS {
                cultists(&mut game, pos, &mut state, &mut rng);
            } else {
                guardian(&mut game, pos, &mut rng);
            }
        }
        machine::put(&mut event.entity.nbt, KEY, &state);
    }
}

fn guardian(game: &mut Game<'_>, altar: [i32; 3], rng: &mut Rng) {
    if let Some(at) = spot(game, altar, rng) {
        let kind = format!("{PREFIX}{GUARDIAN}");
        game.level
            .spawn_mob(&mut *game.host, &kind, at, SpawnReason::Event);
    }
}

fn cultists(game: &mut Game<'_>, altar: [i32; 3], state: &mut Altar, rng: &mut Rng) {
    if !state.spawned_clerics {
        let cleric = format!("{PREFIX}{CULTIST_CLERIC}");
        let mut ok = 0;
        for [dx, dz] in CLERIC_CORNERS {
            let at = [
                f64::from(altar[0] + dx) + 0.5,
                f64::from(altar[1]) + 1.0,
                f64::from(altar[2] + dz) + 0.5,
            ];
            if game
                .level
                .spawn_mob(&mut *game.host, &cleric, at, SpawnReason::Event)
                .is_some()
            {
                ok += 1;
            }
        }
        state.spawned_clerics = ok > 2;
        return;
    }
    let min = altar.map(|v| f64::from(v) - CULTIST_BOX[0] / 2.0);
    let max = [
        f64::from(altar[0]) + CULTIST_BOX[0] / 2.0,
        f64::from(altar[1]) + CULTIST_BOX[1] / 2.0,
        f64::from(altar[2]) + CULTIST_BOX[2] / 2.0,
    ];
    let kinds: Vec<String> = game
        .level
        .entities_in(&*game.host, min, max)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|other| Some(other.kind(&*game.host)?.id(&*game.host)))
        .filter(|kind| kind.starts_with(PREFIX))
        .collect();
    let cleric = format!("{PREFIX}{CULTIST_CLERIC}");
    if !kinds.iter().any(|kind| *kind == cleric) {
        state.spawner = false;
        return;
    }
    if kinds.len() >= CULTIST_CAP {
        return;
    }
    if let Some(at) = spot(game, altar, rng) {
        let knight = format!("{PREFIX}{CULTIST_KNIGHT}");
        game.level
            .spawn_mob(&mut *game.host, &knight, at, SpawnReason::Event);
    }
}

fn spot(game: &mut Game<'_>, altar: [i32; 3], rng: &mut Rng) -> Option<[f64; 3]> {
    (0..TRIES).find_map(|_| {
        let x = altar[0] + rng.offset(NEAR_SPAN, NEAR_MIN);
        let z = altar[2] + rng.offset(NEAR_SPAN, NEAR_MIN);
        let y = altar[1] + rng.below(DEPTH_SPAN) as i32;
        let solid = !matches!(
            game.native_block([x, y - 1, z]).as_str(),
            AIR | CAVE_AIR | VOID_AIR
        );
        let open = [y, y + 1].iter().all(|&h| {
            matches!(
                game.native_block([x, h, z]).as_str(),
                AIR | CAVE_AIR | VOID_AIR
            )
        });
        let (block_light, _) = game.native_light([x, y, z]);
        (solid && open && block_light < DARK_LIGHT)
            .then(|| [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5])
    })
}
