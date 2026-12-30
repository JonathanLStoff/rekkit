use mod_api::*;
use std::sync::OnceLock;

const BLOCK: &str = "blood_magic:blood_light";
static DUST: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    DUST.get_or_init(|| r.particle_key("minecraft:dust"));
}

pub fn animate_tick(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let own = host
        .block_key(BLOCK)
        .and_then(|key| host.block_state_default(key));
    if own != Some(event.state) || matches!(event.random.next_int_bound(3), Ok(0)) {
        return;
    }
    let Some(&dust) = DUST.get() else {
        return;
    };
    let [x, y, z] = event.pos.map(f64::from);
    let at = [
        x + 0.5 + event.random.next_gaussian() / 8.0,
        y + 0.5,
        z + 0.5 + event.random.next_gaussian() / 8.0,
    ];
    host.add_particle(
        &ParticleOptions::dust(dust, [1.0, 0.2, 0.0], 1.0),
        at,
        [0.0; 3],
    );
}
