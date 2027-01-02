use std::sync::atomic::AtomicU64;

use ex::fluids::{self, FLUIDS, GLUE};
use mod_api::*;
use rekkit_hooks::{Game, game};

const SOURCE_ODDS: u64 = 100;
const KING_ODDS: u64 = 300;
const SAMPLES_PER_PLAYER: u32 = 2;
const SCAN_CAP: usize = 12;
const AIR: &str = "minecraft:air";
const SOURCE: &str = "tconstruct:liquid_slime";
const BLUE: &str = "tconstruct:blue_slime";
const KING: &str = "tconstruct:king_blue_slime";

static SEED: AtomicU64 = AtomicU64::new(0x2545_F491_4F6C_DD1D);

pub fn register(r: &mut dyn Registrar) {
    for fluid in FLUIDS {
        if !fluids::is_hot(fluid.id) {
            continue;
        }
        let key = r.block_key(fluid.id);
        r.block_part(key, HotFluid);
    }
}

struct HotFluid;

#[mod_api::horizon_part]
impl BlockPart for HotFluid {
    fn is_fire_source(&self, _: &dyn LevelHost, _: &mut IsFireSourceEvent) -> Option<bool> {
        Some(true)
    }
}

fn roll(bound: u64) -> u64 {
    game::sample(&SEED, bound)
}

pub fn sample_sources(host: &mut dyn ServerHost) {
    let players = host.players().server_players();
    for player in players {
        let entity = player.entity();
        let (Some(level), Some(feet)) = (entity.level(&*host), entity.position(&*host)) else {
            continue;
        };
        if level.difficulty(&*host) == Some("peaceful") {
            continue;
        }
        let center = feet.map(|at| at.floor() as i32);
        let scan_low = center.map(|at| f64::from(at - 8));
        let scan_high = [center[0] + 9, center[1] + 5, center[2] + 9].map(f64::from);
        let crowd = level
            .entities_in(&*host, scan_low, scan_high)
            .map_or(0, |found| found.len());
        if crowd >= SCAN_CAP {
            continue;
        }
        let game = Game::at(host, level);
        for _ in 0..SAMPLES_PER_PLAYER {
            let pos = [
                center[0] + roll(17) as i32 - 8,
                center[1] + roll(9) as i32 - 4,
                center[2] + roll(17) as i32 - 8,
            ];
            if game.native_block(pos) != SOURCE
                || game
                    .native_block_property(pos, "level")
                    .is_some_and(|level| level != "0")
                || roll(SOURCE_ODDS) != 0
            {
                continue;
            }
            let kind = if roll(KING_ODDS) == 0 { KING } else { BLUE };
            let low = [pos[0] - 1, pos[1] + 1, pos[2] - 1].map(f64::from);
            let high = [pos[0] + 2, pos[1] + 4, pos[2] + 2].map(f64::from);
            if level
                .entities_in(&*game.host, low, high)
                .is_some_and(|found| !found.is_empty())
            {
                continue;
            }
            let blocked = (1..=3).any(|dy| {
                (-1..=1).any(|dx| {
                    (-1..=1)
                        .any(|dz| game.native_block([pos[0] + dx, pos[1] + dy, pos[2] + dz]) != AIR)
                })
            });
            if blocked {
                continue;
            }
            let at = [
                f64::from(pos[0]) + 0.5,
                f64::from(pos[1]) + 1.5,
                f64::from(pos[2]) + 0.5,
            ];
            let _ = level.spawn_mob(game.host, kind, at, SpawnReason::Event);
        }
    }
}

pub fn entity_tick(host: &mut dyn ServerHost, entity: u32) {
    let Some(handle) = host.entity(entity) else {
        return;
    };
    let Some([x, y, z]) = handle.position(&*host) else {
        return;
    };
    let feet = [x.floor() as i32, y.floor() as i32, z.floor() as i32];
    let Some(game) = Game::new(host) else {
        return;
    };
    let block = game.native_block(feet);
    let Some(fluid) = fluids::find(&block) else {
        return;
    };
    if game.host.living(handle).is_none() {
        return;
    }
    let is_item = handle
        .kind(&*game.host)
        .is_some_and(|kind| kind.id(&*game.host) == "minecraft:item");
    let burns = fluids::is_hot(fluid.id) || fluid.id == GLUE;
    let exempt = burns
        && game
            .level
            .online_players(game.host)
            .into_iter()
            .flatten()
            .any(|player| {
                player.entity() == handle
                    && (player.is_creative(&*game.host) == Some(true)
                        || player.is_spectator(&*game.host) == Some(true))
            });
    if burns && !is_item && !exempt && handle.fire_immune(&*game.host) != Some(true) {
        handle.hurt(game.host, "minecraft:lava", 4.0, None, None);
        let _ = handle.set_remaining_fire_ticks(game.host, 300);
    }
    let Some(motion) = handle.velocity(&*game.host) else {
        return;
    };
    let factor = if fluid.id == GLUE || fluids::is_hot(fluid.id) {
        0.4
    } else {
        return;
    };
    let _ = handle.set_velocity(
        game.host,
        [motion[0] * factor, motion[1], motion[2] * factor],
    );
}
