use mod_api::*;
use std::sync::OnceLock;

const LEAVES: &str = "twilight_forust:transwood_leaves";
const FACES: [[i32; 3]; 5] = [[0, -1, 0], [0, 0, -1], [0, 0, 1], [1, 0, 0], [-1, 0, 0]];

struct Keys {
    leaves: BlockKey,
    glint: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(Keys {
        leaves: r.block_key(LEAVES),
        glint: r.particle_key("minecraft:enchant"),
    });
}

pub fn animate_tick(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let Some(keys) = KEYS.get() else {
        return;
    };
    if !matches!(
        host.block_states().matches(event.state, keys.leaves, &[]),
        Some(Ok(true))
    ) {
        return;
    }
    let Some(level) = host.client_session().client_level() else {
        return;
    };
    let [x, y, z] = event.pos;
    let mut open = [[0i32; 3]; 5];
    let mut count = 0;
    for [dx, dy, dz] in FACES {
        let Some(state) = level.block_state(&*host, [x + dx, y + dy, z + dz]) else {
            continue;
        };
        if host.block_states().is_solid_render(state) != Some(true) {
            open[count] = [dx, dy, dz];
            count += 1;
        }
    }
    if count == 0 {
        return;
    }
    let [dx, dy, dz] = open[event.random.next_int_bound(count as i32).unwrap_or(0) as usize];
    let at = [
        f64::from(x) + 0.5 + f64::from(dx) * 0.8,
        f64::from(y) + 0.5 + f64::from(dy) * 0.8,
        f64::from(z) + 0.5 + f64::from(dz) * 0.8,
    ];
    host.add_particle(&ParticleOptions::simple(keys.glint), at, [0.0; 3]);
}
