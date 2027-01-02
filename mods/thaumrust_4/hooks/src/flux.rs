use crate::essentia::seed;
use mod_api::*;
use rekkit_hooks::game::Game;
use tc::trees::Dice;

pub const GOO: &str = "thaumrust_4:flux_goo";
pub const GAS: &str = "thaumrust_4:flux_gas";
pub const TOP: i32 = 7;

fn is_air_id(id: &str) -> bool {
    matches!(
        id,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}

pub fn is_air(level: &mut dyn LevelWriteHost, pos: [i32; 3]) -> bool {
    level
        .block_state(pos)
        .and_then(|state| level.state_block(state))
        .is_some_and(is_air_id)
}

pub fn roll(level: &mut dyn LevelWriteHost, bound: i32) -> i32 {
    let Some(mut random) = level.random() else {
        return 0;
    };
    let value = random.next_int_bound(bound).unwrap_or(0);
    level.set_random(random);
    value
}

pub fn place(level: &mut dyn LevelWriteHost, pos: [i32; 3], block: &str, lv: i32) {
    let Some(mut state) = level.block_state_id(block) else {
        return;
    };
    state = level
        .state_with_property(state, "level", &lv.to_string())
        .unwrap_or(state);
    level.set_block(
        pos,
        state,
        BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
    );
}

fn kind(dice: &mut dyn Dice) -> &'static str {
    if dice.below(2) == 0 { GOO } else { GAS }
}

fn offset(dice: &mut dyn Dice) -> i32 {
    dice.below(3) as i32 - 1
}

fn level_of(game: &Game<'_>, pos: [i32; 3]) -> Option<i32> {
    let id = game.native_block(pos);
    if id != GOO && id != GAS {
        return None;
    }
    game.native_block_property(pos, "level")?.parse().ok()
}

fn put(game: &mut Game<'_>, pos: [i32; 3], block: &str, lv: i32) {
    let lv = lv.to_string();
    game.set_block_with(pos, block, &[("level", lv.as_str())]);
}

pub fn spill(game: &mut Game<'_>, pos: [i32; 3], amount: i32) {
    let mut dice = seed(pos, game.game_time());
    for _ in 0..amount.max(0) {
        let above = [pos[0], pos[1] + 1, pos[2]];
        if is_air_id(&game.native_block(above)) {
            let block = kind(&mut dice);
            put(game, above, block, TOP);
        } else if let Some(lv) = level_of(game, above).filter(|&lv| lv < TOP) {
            let block = game.native_block(above);
            put(game, above, &block, lv + 1);
        } else {
            let at = [
                pos[0] + offset(&mut dice),
                pos[1] + offset(&mut dice),
                pos[2] + offset(&mut dice),
            ];
            if is_air_id(&game.native_block(at)) {
                let block = kind(&mut dice);
                put(game, at, block, TOP);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Touch {
    effect: EffectKey,
    duration: i32,
    amplifier: u8,
}

struct Fluid {
    id: &'static str,
    touch: Vec<Touch>,
}

#[mod_api::horizon_part]
impl BlockPart for Fluid {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let at = [event.pos.x, event.pos.y, event.pos.z];
        let [x, y, z] = at;
        let lv = level
            .state_property(event.state, "level")
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);
        if roll(level, 30) == 0 {
            if lv == 0 {
                level.remove_block(at, false);
            } else {
                level.set_block_property(at, "level", &(lv - 1).to_string(), 3);
            }
            return Flow::Cancel;
        }
        if self.id == GAS {
            let up = [x, y + 1, z];
            if is_air(level, up) {
                place(level, up, self.id, lv);
                level.remove_block(at, false);
            }
        } else if is_air(level, [x, y - 1, z]) {
            place(level, [x, y - 1, z], self.id, lv);
            level.remove_block(at, false);
        } else if lv > 0 && roll(level, 2) == 0 {
            let side = [[1, 0], [-1, 0], [0, 1], [0, -1]][roll(level, 4) as usize];
            let to = [x + side[0], y, z + side[1]];
            if is_air(level, to) {
                place(level, to, self.id, lv - 1);
            }
        }
        Flow::Cancel
    }

    fn entity_inside(&self, _: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        event.apply(InsideEffect::Extinguish);
        for touch in &self.touch {
            event.run_after(
                InsideEffect::Extinguish,
                EntityWrite::AddEffect {
                    effect: touch.effect,
                    duration: touch.duration,
                    amplifier: touch.amplifier,
                },
            );
        }
    }
}

pub fn thaumarhia(host: &mut dyn ServerHost, player: PlayerRef) {
    let me = player.entity();
    let (Some(at), Some(level)) = (me.position(&*host), me.level(&*host)) else {
        return;
    };
    let pos = at.map(|v| v.floor() as i32);
    let mut game = Game::at(host, level);
    if is_air_id(&game.native_block(pos)) {
        put(&mut game, pos, GOO, TOP);
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let slowness = registrar.effect_key("minecraft:slowness");
    let poison = registrar.effect_key("minecraft:poison");
    let nausea = registrar.effect_key("minecraft:nausea");
    let goo = registrar.block_key(GOO);
    registrar.block_part(
        goo,
        Fluid {
            id: GOO,
            touch: vec![
                Touch {
                    effect: slowness,
                    duration: 60,
                    amplifier: 1,
                },
                Touch {
                    effect: poison,
                    duration: 40,
                    amplifier: 0,
                },
            ],
        },
    );
    let gas = registrar.block_key(GAS);
    registrar.block_part(
        gas,
        Fluid {
            id: GAS,
            touch: vec![Touch {
                effect: nausea,
                duration: 120,
                amplifier: 0,
            }],
        },
    );
}
