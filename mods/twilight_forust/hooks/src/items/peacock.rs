use mod_api::*;
use rekkit_hooks::Game;

const FAN: &str = "twilight_forust:peacock_feather_fan";
const JUMP_BOOST: &str = "minecraft:jump_boost";
const JUMP_TICKS: i32 = 45;
const LAUNCH_HORIZONTAL: f64 = 3.0;
const LAUNCH_UP: f64 = 1.5;
const BREATH: &str = "minecraft:entity.phantom.flap";
const BLOW_DISTANCE: f64 = 3.0;
const BLOW_RADIUS: i32 = 2;
const FLOWERS: [&str; 17] = [
    "minecraft:dandelion",
    "minecraft:poppy",
    "minecraft:blue_orchid",
    "minecraft:allium",
    "minecraft:azure_bluet",
    "minecraft:red_tulip",
    "minecraft:orange_tulip",
    "minecraft:white_tulip",
    "minecraft:pink_tulip",
    "minecraft:oxeye_daisy",
    "minecraft:cornflower",
    "minecraft:lily_of_the_valley",
    "minecraft:wither_rose",
    "minecraft:sunflower",
    "minecraft:lilac",
    "minecraft:rose_bush",
    "minecraft:peony",
];

fn blow_flowers(game: &mut Game<'_>, feet: [f64; 3]) {
    let Some([yaw, _]) = game.look() else {
        return;
    };
    let yaw = f64::from(yaw).to_radians();
    let centre = [
        feet[0] - yaw.sin() * BLOW_DISTANCE,
        feet[1] + 1.0,
        feet[2] + yaw.cos() * BLOW_DISTANCE,
    ];
    let base = centre.map(|c| c.floor() as i32);
    for dx in -BLOW_RADIUS..=BLOW_RADIUS {
        for dy in -BLOW_RADIUS..=BLOW_RADIUS {
            for dz in -BLOW_RADIUS..=BLOW_RADIUS {
                let pos = [base[0] + dx, base[1] + dy, base[2] + dz];
                if !FLOWERS.contains(&game.native_block(pos).as_str()) {
                    continue;
                }
                if !matches!(
                    game.level.with_random(game.host, |r| r.next_int_bound(3)),
                    Some(Ok(0))
                ) {
                    continue;
                }
                for drop in game.block_drops(pos) {
                    game.pop_resource(pos, drop);
                }
                game.set_block(pos, "minecraft:air");
            }
        }
    }
}

pub struct Fan;

#[mod_api::horizon_part]
impl ItemPart for Fan {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        use_fan(host, event)
    }
}

fn use_fan(host: &mut dyn ServerHost, event: &UseItemEvent<'_>) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    if game.stack(event.stack).item != FAN {
        return None;
    }
    let feet = game.feet()?;
    if game.is_sneaking() {
        game.damage_held(1);
        game.play_sound(BREATH, feet, 1.0, 1.0);
        blow_flowers(&mut game, feet);
        return Some(InteractionResult::Success);
    }
    let effect = game.host.effect_key(JUMP_BOOST)?;
    let entity = game
        .level
        .entity_by_uuid(&*game.host, EntityUuid(event.player))?;
    let living = game.host.living(entity)?;
    let boosted = living
        .effects(&*game.host)?
        .iter()
        .any(|active| active.id == effect);
    if !boosted {
        let [vx, _, vz] = entity.velocity(&*game.host)?;
        let motion = [vx * LAUNCH_HORIZONTAL, LAUNCH_UP, vz * LAUNCH_HORIZONTAL];
        game.host
            .player(event.player)?
            .set_velocity(&mut *game.host, motion);
        entity.set_fall_distance(&mut *game.host, 0.0);
    }
    living.add_effect(
        &mut *game.host,
        &ActiveEffect::new(effect, JUMP_TICKS, 0, false, true, true),
    );
    Some(InteractionResult::Success)
}
