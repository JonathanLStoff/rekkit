use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use blood_magic::meteor::{self, Flight, Impact, Reagents, Step};
use blood_magic::world::{Owner, World};
use mod_api::*;
use rekkit_hooks::{Game, machine};
use serde::{Deserialize, Serialize};

use super::{acts, config};

const ORES: &[(&str, &str)] = &[
    ("oreDiamond", "minecraft:diamond_ore"),
    ("oreEmerald", "minecraft:emerald_ore"),
    ("oreCoal", "minecraft:coal_ore"),
    ("oreIron", "minecraft:iron_ore"),
    ("oreGold", "minecraft:gold_ore"),
    ("oreCopper", "minecraft:copper_ore"),
    ("oreLapis", "minecraft:lapis_ore"),
    ("oreRedstone", "minecraft:redstone_ore"),
    ("oreQuartz", "minecraft:nether_quartz_ore"),
    ("oreTin", "thermal_expansion:tin_ore"),
    ("oreTin", "inrustrialcraft_2:tin_ore"),
    ("oreTin", "rustpower_2:ore_tin"),
    ("oreSilver", "thermal_expansion:silver_ore"),
    ("oreSilver", "rustpower_2:ore_silver"),
    ("oreLead", "thermal_expansion:lead_ore"),
    ("oreCertusQuartz", "applied_energistics:quartz_ore"),

    ("oreUranium", "inrustrialcraft_2:uranium_ore"),
    ("oreTungsten", "rustpower_2:ore_tungsten"),
    ("oreNikolite", "rustpower_2:ore_nikolite"),
];

const DISPLAY: &str = "minecraft:item_display";
const MODEL: &str = "blood_magic:meteor";
const OVERWORLD: &str = "minecraft:overworld";

const DISPLAY_WAIT: u32 = 20;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Flying {
    dimension: String,
    flight: Flight,
    display: u128,

    #[serde(skip)]
    missing: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Laying {
    dimension: String,
    impact: Impact,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Meteors {
    flying: Vec<Flying>,
    laying: Vec<Laying>,
}

static SAVED: AttachmentType<Meteors> = AttachmentType {
    namespace: "blood_magic",
    name: "meteors",
    default: Meteors::default,
    codec: Some(AttachmentCodec {
        encode: |meteors| {
            let mut nbt = Compound::default();
            machine::store(&mut nbt, meteors);
            Ok(nbt)
        },
        decode: |nbt| machine::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

static LIVE: Mutex<Option<Meteors>> = Mutex::new(None);

static DIRTY: AtomicBool = AtomicBool::new(false);

pub fn register(_r: &mut dyn Registrar) {}

pub(super) fn launch(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    focus: &str,
    reagents: Reagents,
    owner: Owner,
) -> bool {
    if LIVE.lock().map_or(true, |live| live.is_none()) {
        return false;
    }
    let config = config::get();
    let paradigms = meteor::paradigms(&config);
    let Some(paradigm) = meteor::paradigm_for(&paradigms, focus) else {
        return false;
    };
    let flight = Flight::new(at, paradigm, reagents, owner);
    let Some(display) = summon(host, level, &flight) else {
        return false;
    };
    let flying = vec![Flying {
        dimension: level.dimension_id().to_string(),
        flight,
        display,
        missing: 0,
    }];
    put_back(flying, Vec::new());
    DIRTY.store(true, Ordering::Relaxed);
    true
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let dimension = level.dimension_id().to_string();
    if dimension == OVERWORLD {
        load(host);
        save(host);
    }
    let (mut flying, laying) = take(&dimension);
    if flying.is_empty() && laying.is_empty() {
        return;
    }
    let displays: Vec<Option<EntityRef>> = flying
        .iter_mut()
        .map(|f| display_of(host, level, f))
        .collect();
    let known = known_ores(host, level);
    let config = config::get();
    let now = Game::at(host, level).game_time();
    let mut keep = Vec::new();
    let mut next = Vec::new();
    let mut moved = Vec::new();
    let mut gone = Vec::new();
    let acts = acts::with_budget(now, |budget| {
        let mut view = acts::view(host, level);
        let mut world = World::new(&mut view, budget, now as u64);
        for (mut f, display) in flying.into_iter().zip(displays) {
            let Some(display) = display else {
                keep.push(f);
                continue;
            };
            match f.flight.step(&*world.view) {
                Step::Struck(centre) => {
                    let resolve = |name: &str| lookup(&known, name);
                    next.push(Laying {
                        dimension: dimension.clone(),
                        impact: meteor::impact(centre, &f.flight, &config, &resolve),
                    });
                    gone.push(display);
                }
                Step::Lost => gone.push(display),
                Step::Flying => {
                    moved.push((display, f.flight.pos));
                    keep.push(f);
                }
            }
        }
        for mut l in laying.into_iter().chain(std::mem::take(&mut next)) {
            if l.impact.step(&mut world) {
                DIRTY.store(true, Ordering::Relaxed);
            } else {
                next.push(l);
            }
        }
        world.finish()
    });
    let left = acts::carry_out(host, level, acts);
    if !left.is_empty() {
        log::error!(
            "blood_magic:meteor: {} meteor acts were not carried out",
            left.len()
        );
    }
    for (display, to) in moved {
        display.teleport_to_level(host, level.dimension_id(), to, None);
    }
    for display in gone {
        display.discard(host);
        DIRTY.store(true, Ordering::Relaxed);
    }
    put_back(keep, next);
}

pub fn stopping(host: &mut dyn ServerHost) {
    DIRTY.store(true, Ordering::Relaxed);
    save(host);
    if let Ok(mut live) = LIVE.lock() {
        *live = None;
    }
    DIRTY.store(false, Ordering::Relaxed);
}

fn load(host: &mut dyn ServerHost) {
    if LIVE.lock().map_or(true, |live| live.is_some()) {
        return;
    }
    let saved = SAVED
        .get_existing(host, Holder::Level)
        .unwrap_or_else(|error| {
            log::error!("blood_magic: the meteors in flight were not read: {error:?}");
            None
        });
    if let Ok(mut live) = LIVE.lock() {
        *live = Some(saved.unwrap_or_default());
    }
}

fn save(host: &mut dyn ServerHost) {
    if !DIRTY.swap(false, Ordering::Relaxed) {
        return;
    }
    let Some(meteors) = LIVE.lock().ok().and_then(|live| live.clone()) else {
        return;
    };
    if let Err(error) = SAVED.set(host, Holder::Level, meteors) {
        DIRTY.store(true, Ordering::Relaxed);
        log::error!("blood_magic: the meteors in flight were not saved: {error:?}");
    }
}

fn take(dimension: &str) -> (Vec<Flying>, Vec<Laying>) {
    let Ok(mut live) = LIVE.lock() else {
        return Default::default();
    };
    let Some(all) = live.as_mut() else {
        return Default::default();
    };
    (
        all.flying
            .extract_if(.., |f| f.dimension == dimension)
            .collect(),
        all.laying
            .extract_if(.., |l| l.dimension == dimension)
            .collect(),
    )
}

fn put_back(flying: Vec<Flying>, laying: Vec<Laying>) {
    if let Ok(mut live) = LIVE.lock()
        && let Some(all) = live.as_mut()
    {
        all.flying.extend(flying);
        all.laying.extend(laying);
    }
}

fn known_ores(host: &mut dyn ServerHost, level: LevelRef) -> Vec<(&'static str, &'static str)> {
    let game = Game::at(host, level);
    ORES.iter()
        .copied()
        .filter(|(_, id)| game.is_block(id))
        .collect()
}

fn lookup(known: &[(&str, &str)], name: &str) -> Option<String> {
    known
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, id)| id.to_string())
}

fn display_of(host: &mut dyn ServerHost, level: LevelRef, f: &mut Flying) -> Option<EntityRef> {
    if let Some(entity) = level.entity_by_uuid(&*host, EntityUuid(f.display)) {
        f.missing = 0;
        return Some(entity);
    }
    let at = f.flight.pos.map(|v| v.floor() as i32);
    if !Game::at(host, level).is_loaded(at) {
        return None;
    }
    f.missing += 1;
    if f.missing > DISPLAY_WAIT
        && let Some(display) = summon(host, level, &f.flight)
    {
        f.display = display;
        f.missing = 0;
        DIRTY.store(true, Ordering::Relaxed);
    }
    None
}

fn summon(host: &mut dyn ServerHost, level: LevelRef, flight: &Flight) -> Option<u128> {
    let id = host.summon(
        level.dimension_id(),
        DISPLAY,
        flight.pos,
        Compound::default(),
    )?;
    let entity = host.entity(id)?;
    let game = Game::at(host, level);
    let (Some(display), Some(uuid)) = (game.host.display(entity), entity.uuid(game.host)) else {
        entity.discard(game.host);
        return None;
    };
    if let Some(mut stack) = game.key(&flight.paradigm.focus).map(ItemStack::of) {
        let mut patch = Compound::default();
        patch.insert("minecraft:item_model".into(), Tag::String(MODEL.into()));
        if let Err(error) = stack.apply_components(&patch) {
            log::error!("blood_magic: a meteor's model could not be set: {error:?}");
        }
        let _ = display.set_item(game.host, Some(stack));
    }
    Some(uuid)
}
