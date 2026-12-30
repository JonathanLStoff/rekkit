//! The machines' sounds, their smoke, and the config that names the sounds. The sounds are
//! InRustrialCraft 2's, so without that mod the machines are silent.

use advanced_machines::Machine;
use mod_api::*;
use rekkit_hooks::Game;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError};

const MOD_ID: &str = "advanced_machines";
const FILE: &str = "advanced_machines.toml";

const INTERRUPT: &str = "interuptSound";
/// The original's keys, its spelling included, and the sound events its files are now.
const DEFAULTS: [(&str, &str); 4] = [
    (
        "advMaceratorSound",
        "inrustrialcraft_2:machines.macerator_op",
    ),
    (
        "advCompressorSound",
        "inrustrialcraft_2:machines.compressor_op",
    ),
    (
        "advExtractorSound",
        "inrustrialcraft_2:machines.extractor_op",
    ),
    (INTERRUPT, "inrustrialcraft_2:machines.interrupt_one"),
];

const fn loop_key(machine: Machine) -> &'static str {
    match machine {
        Machine::RotaryMacerator => "advMaceratorSound",
        Machine::SingularityCompressor => "advCompressorSound",
        Machine::CentrifugeExtractor => "advExtractorSound",
    }
}

/// The sound of each key; none where the config says `null`.
type Sounds = HashMap<&'static str, Option<String>>;

/// The loops this client plays, by the place of their machine.
type Loops = HashMap<[i32; 3], (Machine, SoundRef)>;

static SOUNDS: LazyLock<Mutex<Sounds>> = LazyLock::new(|| Mutex::new(parse("")));
static LOOPS: LazyLock<Mutex<Loops>> = LazyLock::new(Mutex::default);
static KEYS: OnceLock<Keys> = OnceLock::new();

struct Keys {
    smoke: ParticleKey,
    smoking: [BlockKey; 2],
    /// Kept, as the smoke is asked for over a thousand blocks a tick.
    active: [StateConstraint; 1],
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar) {
    KEYS.get_or_init(|| Keys {
        smoke: r.particle_key("minecraft:smoke"),
        smoking: ["rotary_macerator", "singularity_compressor"]
            .map(|name| r.block_key(&format!("{MOD_ID}:{name}"))),
        active: [StateConstraint::new("active", "true")],
    });
}

/// `config/advanced_machines.toml`. Common: the client plays the loops, the server the interrupt.
pub fn config() -> Config {
    let mut text = String::from(
        "# The sound events of the machines; \"null\" is no sound.\n\
         # The first three loop while a machine works. The last plays once when a machine that\n\
         # was interrupted has spun down, unless its loop is \"null\".\n",
    );
    for (key, sound) in DEFAULTS {
        text += &format!("{key} = \"{sound}\"\n");
    }
    let mut config = Config::new(MOD_ID, ConfigKind::Common, &text);
    FILE.clone_into(&mut config.file);
    config
}

/// Takes the sounds from a config that was read; another mod's is passed over.
pub fn configure(config: &ConfigFile) {
    if config.mod_id == MOD_ID {
        *locked(&SOUNDS) = parse(&config.text);
    }
}

/// The sounds a config's text names; a key it lacks or gets wrong keeps its default.
fn parse(text: &str) -> Sounds {
    let mut sounds: Sounds = DEFAULTS
        .map(|(key, sound)| (key, Some(sound.to_owned())))
        .into();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or_default();
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let Some(sound) = sounds.get_mut(key.trim()) else {
            continue;
        };
        let value = value.trim().trim_matches('"');
        if value == "null" {
            *sound = None;
        } else if value.contains(':') && Identifier::parse(value).is_ok() {
            *sound = Some(value.to_owned());
        } else {
            log::warn!("{FILE}: {line}: not a sound event such as \"mod:name\"; using the default");
        }
    }
    sounds
}

/// The sound `key` names, if the mod it comes from is installed.
fn sound(host: &dyn Host, key: &str) -> Option<String> {
    let sound = locked(&SOUNDS).get(key).cloned().flatten()?;
    let (owner, _) = sound.split_once(':')?;
    (owner == "minecraft" || host.is_loaded(owner)).then_some(sound)
}

fn center(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|c| f64::from(c) + 0.5)
}

/// Event 1 of `TileEntityAdvancedMachine#onNetworkEvent`: a machine without a loop has none either.
pub fn interrupted(game: &mut Game, pos: [i32; 3], machine: Machine) {
    if sound(&*game.host, loop_key(machine)).is_some()
        && let Some(sound) = sound(&*game.host, INTERRUPT)
    {
        game.play_sound(&sound, center(pos), 1.0, 1.0);
    }
}

/// A client tick of the machine at `pos`: starts its loop if it works and has none.
pub fn hum(host: &mut dyn ClientHost, pos: [i32; 3], state: BlockState, machine: Machine) {
    if locked(&LOOPS).contains_key(&pos) {
        return;
    }
    let text = host.block_state_string(state);
    if !text.is_some_and(|text| text.contains("active=true")) {
        return;
    }
    let Some(sound) = sound(&*host, loop_key(machine)) else {
        return;
    };
    let play = SoundPlay::at(&sound, SoundSource::Blocks, center(pos)).looping(0);
    if let Some(playing) = host.play_local_sound(&play, 0) {
        locked(&LOOPS).insert(pos, (machine, playing));
    }
}

/// Once a client tick: stops the loop of every machine that is idle, gone or unloaded. It looks at
/// the world, as a paused game ticks no machine and its loops are only paused.
pub fn hush(host: &dyn ClientHost) {
    let mut loops = locked(&LOOPS);
    if loops.is_empty() {
        return;
    }
    let level = host.client_session().client_level();
    loops.retain(|&pos, (machine, playing)| {
        let works = level.is_some_and(|level| {
            let block = level.block(host, pos).map(|block| block.id(host));
            block.and_then(|id| Machine::from_id(&id.to_string())) == Some(*machine)
                && level.block_property(host, pos, "active").as_deref() == Some("true")
        });
        if !works {
            playing.stop(host);
        }
        works
    });
}

/// `BlockAdvancedMachines#b(xd,int,int,int,Random)`: the smoke of a working Rotary Macerator or
/// Singularity Compressor.
pub fn smoke(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let Some(keys) = KEYS.get() else {
        return;
    };
    let works = |&block: &BlockKey| {
        let states = host.block_states();
        let found = states.matches(event.state, block, &keys.active);
        matches!(found, Some(Ok(true)))
    };
    if !keys.smoking.iter().any(works) {
        return;
    }
    let [x, y, z] = event.pos.map(f64::from);
    let options = ParticleOptions::simple(keys.smoke);
    for _ in 0..4 {
        let mut roll = || f64::from(event.random.next_float());
        let at = [
            x + 0.8 - roll() * 0.6,
            y + 0.9 + roll() * 0.2,
            z + 0.8 - roll() * 0.6,
        ];
        host.add_particle(&options, at, [0.0; 3]);
    }
}
