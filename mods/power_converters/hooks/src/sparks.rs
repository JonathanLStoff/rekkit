use mod_api::*;
use std::sync::OnceLock;

const MK2: &str = "power_converters:geothermal_mk2";
const STRAINER: &str = "power_converters:water_strainer";
const LOW: f64 = 0.1875;
const SPAN: f64 = 0.625;

struct Keys {
    smoke: ParticleKey,
    flame: ParticleKey,
    splash: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    KEYS.get_or_init(|| Keys {
        smoke: r.particle_key("minecraft:smoke"),
        flame: r.particle_key("minecraft:flame"),
        splash: r.particle_key("minecraft:splash"),
    });
}

pub fn animate_tick(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let Some(keys) = KEYS.get() else {
        return;
    };
    let states = host.block_states();
    if event.state.property(&states, "active").ok().flatten() != Some("true") {
        return;
    }
    let block = Some(event.state.block());
    let [x, y, z] = event.pos.map(f64::from);
    let mut spot = |dy: f64| {
        [
            x + LOW + event.random.next_double() * SPAN,
            y + dy,
            z + LOW + event.random.next_double() * SPAN,
        ]
    };
    if block == host.block_key(MK2) {
        let smoke = spot(1.1);
        host.add_particle(&ParticleOptions::simple(keys.smoke), smoke, [0.0; 3]);
        let flame = spot(1.0);
        host.add_particle(&ParticleOptions::simple(keys.flame), flame, [0.0; 3]);
    } else if block == host.block_key(STRAINER) {
        let splash = spot(1.1);
        host.add_particle(&ParticleOptions::simple(keys.splash), splash, [0.0; 3]);
    }
}
