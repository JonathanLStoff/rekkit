use mod_api::*;

const BLOCK: &str = "tconstruct:speed_block";
const SLAB: &str = "tconstruct:speed_slab";
const SLOW: f64 = 0.5;

pub fn client(host: &mut dyn ClientHost, player: PlayerRef) {
    if host.local_player() != Some(player) || !host.local_is_on_ground() {
        return;
    }
    let entity = player.entity();
    let (Some(at), Some(motion)) = (entity.position(&*host), entity.velocity(&*host)) else {
        return;
    };
    let under = [
        at[0].floor() as i32,
        (at[1] - 0.1).floor() as i32,
        at[2].floor() as i32,
    ];
    let Some(key) = host.lit_block_name(under) else {
        return;
    };
    let factor = match key.id(&*host).as_str() {
        BLOCK | SLAB => boost(host, under),
        _ => return,
    };
    let mut next = motion;
    for axis in [0, 2] {
        if next[axis].abs() < SLOW {
            next[axis] *= factor;
        }
    }
    if next != motion {
        host.set_local_player_velocity(next);
    }
}

fn boost(host: &mut dyn ClientHost, pos: [i32; 3]) -> f64 {
    let level = host.client_session().client_level();
    let variant = level.and_then(|level| level.block_property(&*host, pos, "variant"));
    match variant.as_deref() {
        Some("1" | "4") => 2.7,
        _ => 2.2,
    }
}
