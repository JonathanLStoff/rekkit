//! How a filled soul cage looks: its mob spinning inside at a third of its size, with smoke and
//! flame (`TESoulCage#g` on the client, and the vanilla spawner's renderer).
//!
//! A model can be kept only where the client may be changed, so the client tick keeps it and the
//! draw uses it.

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use mod_api::*;
use rekkit_core::hooks::ModBlockEntity;
use rekkit_core::util::XorShift64;
use rekkit_hooks::bridge;
use souls::cage::Cage;

use crate::cage::ID;

/// Degrees the mob turns in a tick: the original's angle grows by 4.5454545 and is drawn times 10.
const TURN: f64 = 45.454_545;
const TILT: f32 = -30.0;
/// The height the mob is tilted about.
const PIVOT: f32 = 0.4;
const SCALE: f32 = 0.4375;
const WHITE: u32 = 0xFF_FFFF;

/// One model of a mob: vanilla's layer, and its texture under the names it has had.
struct Coat {
    layer: &'static str,
    textures: &'static [&'static str],
}

const fn coat(layer: &'static str, textures: &'static [&'static str]) -> Coat {
    Coat { layer, textures }
}

/// The models a mob is drawn from; none for a kind that vanilla does not have.
fn coats(kind: &str) -> &'static [Coat] {
    match kind {
        "minecraft:blaze" => {
            const {
                &[coat(
                    "minecraft:blaze#main",
                    &["entity/blaze/blaze", "entity/blaze"],
                )]
            }
        }
        "minecraft:ghast" => const { &[coat("minecraft:ghast#main", &["entity/ghast/ghast"])] },
        "minecraft:zombified_piglin" => {
            const {
                &[coat(
                    "minecraft:zombified_piglin#main",
                    &["entity/piglin/zombified_piglin"],
                )]
            }
        }
        "minecraft:magma_cube" => {
            const {
                &[coat(
                    "minecraft:magma_cube#main",
                    &["entity/slime/magmacube", "entity/slime/magma_cube"],
                )]
            }
        }
        "minecraft:skeleton" => {
            const {
                &[coat(
                    "minecraft:skeleton#main",
                    &["entity/skeleton/skeleton"],
                )]
            }
        }
        "minecraft:wither_skeleton" => {
            const {
                &[coat(
                    "minecraft:wither_skeleton#main",
                    &["entity/skeleton/wither_skeleton"],
                )]
            }
        }
        "minecraft:enderman" => {
            const {
                &[coat(
                    "minecraft:enderman#main",
                    &["entity/enderman/enderman"],
                )]
            }
        }
        "minecraft:cave_spider" => {
            const {
                &[coat(
                    "minecraft:cave_spider#main",
                    &["entity/spider/cave_spider"],
                )]
            }
        }
        "minecraft:spider" => const { &[coat("minecraft:spider#main", &["entity/spider/spider"])] },
        "minecraft:silverfish" => {
            const {
                &[coat(
                    "minecraft:silverfish#main",
                    &["entity/silverfish/silverfish", "entity/silverfish"],
                )]
            }
        }
        // Without its clear outer cube: a model part is not drawn see-through.
        "minecraft:slime" => const { &[coat("minecraft:slime#main", &["entity/slime/slime"])] },
        "minecraft:zombie" => const { &[coat("minecraft:zombie#main", &["entity/zombie/zombie"])] },
        "minecraft:zombie_villager" => {
            const {
                &[coat(
                    "minecraft:zombie_villager#main",
                    &["entity/zombie_villager/zombie_villager"],
                )]
            }
        }
        "minecraft:creeper" => {
            const { &[coat("minecraft:creeper#main", &["entity/creeper/creeper"])] }
        }
        "minecraft:witch" => {
            const {
                &[coat(
                    "minecraft:witch#main",
                    &["entity/witch/witch", "entity/witch"],
                )]
            }
        }
        "minecraft:sheep" => {
            const {
                &[
                    coat("minecraft:sheep#main", &["entity/sheep/sheep"]),
                    coat(
                        "minecraft:sheep#wool",
                        &["entity/sheep/sheep_wool", "entity/sheep/sheep_fur"],
                    ),
                ]
            }
        }
        "minecraft:cow" => {
            const {
                &[coat(
                    "minecraft:cow#main",
                    &["entity/cow/cow_temperate", "entity/cow/temperate_cow"],
                )]
            }
        }
        "minecraft:mooshroom" => {
            const {
                &[coat(
                    "minecraft:mooshroom#main",
                    &["entity/cow/mooshroom_red", "entity/cow/red_mooshroom"],
                )]
            }
        }
        "minecraft:chicken" => {
            const {
                &[coat(
                    "minecraft:chicken#main",
                    &[
                        "entity/chicken/chicken_temperate",
                        "entity/chicken/temperate_chicken",
                    ],
                )]
            }
        }
        "minecraft:bat" => {
            const {
                &[coat(
                    "minecraft:bat#main",
                    &["entity/bat/bat", "entity/bat"],
                )]
            }
        }
        "minecraft:ocelot" => const { &[coat("minecraft:ocelot#main", &["entity/cat/ocelot"])] },
        "minecraft:wolf" => const { &[coat("minecraft:wolf#main", &["entity/wolf/wolf"])] },
        "minecraft:pig" => {
            const {
                &[coat(
                    "minecraft:pig#main",
                    &["entity/pig/pig_temperate", "entity/pig/temperate_pig"],
                )]
            }
        }
        _ => &[],
    }
}

/// A move in blocks, then a turn about the y axis in degrees.
type Step = ([f32; 3], f32);

/// Where a mooshroom's mushrooms stand, in its model's frame: two on the back, and one on the head,
/// whose first step goes to the head's pivot (`MushroomCowMushroomLayer`).
const MUSHROOMS: [&[Step]; 3] = [
    &[([0.2, -0.35, 0.5], -48.0)],
    &[([0.2, -0.35, 0.5], 42.0), ([0.1, 0.0, -0.6], -48.0)],
    &[([0.0, 0.25, -0.5], 0.0), ([0.0, -0.7, -0.2], -78.0)],
];

/// Draws `mushroom` in each of its places on a mooshroom, under the pose of the mob's model.
fn draw_mushrooms(draw: &mut dyn BlockEntityDrawContext, mushroom: BlockKey) {
    for steps in MUSHROOMS {
        draw.push();
        for &(by, degrees) in steps {
            draw.translate(by);
            draw.rotate_about([0.0, 1.0, 0.0], degrees, [0.0; 3]);
        }
        // The model's frame is upside down, a block's is not.
        draw.scale([-1.0, -1.0, 1.0]);
        draw.translate([-0.5; 3]);
        draw.block(mushroom, &[]);
        draw.pop();
    }
}

/// Whether the mob holds its arms out in front of it.
fn reaches(layer: &str) -> bool {
    matches!(
        layer,
        "minecraft:zombie#main"
            | "minecraft:zombie_villager#main"
            | "minecraft:zombified_piglin#main"
    )
}

/// The kept models by their layer; None for a layer that could not be kept.
static KEPT: OnceLock<Mutex<HashMap<&'static str, Option<KeptModel>>>> = OnceLock::new();

fn kept() -> MutexGuard<'static, HashMap<&'static str, Option<KeptModel>>> {
    KEPT.get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Bakes `layer` and has the game keep it.
fn keep(host: &mut dyn ClientHost, layer: &str) -> Option<KeptModel> {
    let Some(mut model) = host.bake_layer(layer) else {
        log::warn!("{ID}: there is no model {layer}");
        return None;
    };
    if reaches(layer) {
        for arm in ["right_arm", "left_arm"] {
            if let Some(arm) = model.get_child_mut(arm) {
                arm.x_rot = -FRAC_PI_2;
            }
        }
    }
    let name = layer.trim_start_matches("minecraft:").replace('#', "/");
    let id = Identifier::parse(&format!("oxidized_shards:cage/{name}")).ok()?;
    host.keep_model(&id, &model)
        .inspect_err(|error| log::warn!("{ID}: {layer}: {error:?}"))
        .ok()
}

/// The mob drawn in the cage with this data; None for an empty one. It is the one the cage spawns:
/// the original drew a skeleton for a wither skeleton and a zombie for a zombie villager.
fn shown(nbt: &Compound) -> Option<String> {
    let cage = Cage::load(&ModBlockEntity {
        nbt: bridge::nbt(nbt),
        ..Default::default()
    });
    let soul = cage.filling?.soul;
    let kind = match (soul.mob.as_str(), soul.special) {
        ("minecraft:skeleton", true) => "minecraft:wither_skeleton",
        ("minecraft:zombie", true) => "minecraft:zombie_villager",
        (mob, _) => mob,
    };
    Some(kind.to_owned())
}

/// Degrees the mob has turned at `time` ticks.
fn turn(time: f64) -> f32 {
    (time * TURN).rem_euclid(360.0) as f32
}

/// A random point in the block at `pos`.
fn point(random: &mut XorShift64, pos: [i32; 3]) -> [f64; 3] {
    pos.map(|c| f64::from(c) + (random.next_u64() >> 40) as f64 / f64::from(1 << 24))
}

static RANDOM: Mutex<XorShift64> = Mutex::new(XorShift64::new(0));

/// The soul cage on the client.
struct CageLook {
    smoke: ParticleKey,
    flame: ParticleKey,
    mushroom: BlockKey,
}

#[mod_api::horizon_part]
impl BlockPart for CageLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for CageLook {
    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let Some(kind) = shown(&event.entity.nbt) else {
            return;
        };
        for coat in coats(&kind) {
            let known = kept().contains_key(coat.layer);
            if !known {
                let model = keep(host, coat.layer);
                kept().insert(coat.layer, model);
            }
        }
        let at = {
            let mut random = RANDOM.lock().unwrap_or_else(PoisonError::into_inner);
            point(&mut random, event.pos)
        };
        for particle in [self.smoke, self.flame] {
            host.add_particle(&ParticleOptions::simple(particle), at, [0.0; 3]);
        }
    }

    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let Some(kind) = shown(&event.entity.nbt) else {
            return;
        };
        let draw = &mut *event.draw;
        draw.push();
        draw.translate([0.5, PIVOT, 0.5]);
        draw.rotate_about([0.0, 1.0, 0.0], turn(draw.animation_time()), [0.0; 3]);
        draw.rotate_about([1.0, 0.0, 0.0], TILT, [0.0; 3]);
        draw.translate([0.0, -PIVOT, 0.0]);
        draw.scale([SCALE; 3]);
        // A mob's model is upside down, with the ground 24 texels below.
        draw.scale([1.0, -1.0, -1.0]);
        draw.translate([0.0, -1.501, 0.0]);
        for coat in coats(&kind) {
            let model = kept().get(coat.layer).copied().flatten();
            let Some(model) = model else {
                continue;
            };
            let drawn = coat
                .textures
                .iter()
                .any(|texture| draw.kept_model(model, &[], texture, WHITE));
            if !drawn {
                log::warn!("{ID}: no texture for {}", coat.layer);
                kept().insert(coat.layer, None);
            } else if coat.layer == "minecraft:mooshroom#main" {
                draw_mushrooms(draw, self.mushroom);
            }
        }
        draw.pop();
    }
}

/// Attaches this module's parts, to the block entity type `cage` declares.
pub fn register(r: &mut dyn Registrar) {
    let look = CageLook {
        smoke: r.particle_key("minecraft:smoke"),
        flame: r.particle_key("minecraft:flame"),
        mushroom: r.block_key("minecraft:red_mushroom"),
    };
    let entity = r.block_entity_type_key(ID);
    if let Err(error) = r.block_entity_part(&entity, look) {
        log::error!("{ID}: {error:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [&str; 23] = [
        "blaze",
        "ghast",
        "zombified_piglin",
        "magma_cube",
        "enderman",
        "cave_spider",
        "silverfish",
        "skeleton",
        "wither_skeleton",
        "spider",
        "slime",
        "zombie",
        "zombie_villager",
        "creeper",
        "witch",
        "sheep",
        "cow",
        "mooshroom",
        "chicken",
        "bat",
        "ocelot",
        "wolf",
        "pig",
    ];

    fn data(mob: &str, special: bool) -> Compound {
        let mut nbt = Compound::default();
        let special = special.to_string();
        for (name, value) in [("mobType", mob), ("special", &special), ("tier", "3")] {
            nbt.insert(name.into(), Tag::String(value.into()));
        }
        nbt
    }

    #[test]
    fn every_shard_mob_has_its_own_model_and_a_texture() {
        for kind in KINDS {
            let coats = coats(&format!("minecraft:{kind}"));
            assert_eq!(coats[0].layer, format!("minecraft:{kind}#main"));
            assert!(coats.iter().all(|coat| !coat.textures.is_empty()));
        }
        assert_eq!(coats("minecraft:sheep").len(), 2);
    }

    #[test]
    fn an_unknown_kind_has_no_model() {
        for kind in ["", "zombie", "thaumcraft:firebat", "minecraft:player"] {
            assert!(coats(kind).is_empty());
        }
    }

    #[test]
    fn only_a_filled_cage_shows_a_mob() {
        assert_eq!(shown(&Compound::default()), None);
        assert_eq!(shown(&data("", false)), None);
        let kind = |mob, special| shown(&data(mob, special)).unwrap();
        assert_eq!(kind("minecraft:cow", false), "minecraft:cow");
        assert_eq!(kind("minecraft:skeleton", false), "minecraft:skeleton");
        assert_eq!(
            kind("minecraft:skeleton", true),
            "minecraft:wither_skeleton"
        );
        assert_eq!(kind("minecraft:zombie", false), "minecraft:zombie");
        assert_eq!(kind("minecraft:zombie", true), "minecraft:zombie_villager");
    }

    #[test]
    fn the_mob_turns_about_once_in_eight_ticks() {
        assert_eq!(turn(0.0), 0.0);
        assert!((turn(1.0) - 45.4545).abs() < 1e-3);
        assert!((turn(0.5) - 22.7273).abs() < 1e-3);
        assert!((turn(8.0) - 3.6364).abs() < 1e-3);
        assert!((0.0..360.0).contains(&turn(1e9)));
    }

    #[test]
    fn the_mushrooms_stand_on_the_mooshroom() {
        // Down is +y in the model: the back is 2 to 3 texels down, the top of the head at 0 to 1.
        let foot = |steps: &[Step]| 16.0 * (steps.iter().map(|(by, _)| by[1]).sum::<f32>() + 0.5);
        let [back, rump, head] = MUSHROOMS.map(foot);
        assert!((2.0..3.0).contains(&back));
        assert!((2.0..3.0).contains(&rump));
        assert!((0.0..1.0).contains(&head));
    }

    #[test]
    fn particles_stay_in_the_block() {
        let mut random = XorShift64::new(5);
        let points: Vec<_> = (0..100).map(|_| point(&mut random, [-3, 64, 7])).collect();
        for [x, y, z] in &points {
            assert!((-3.0..-2.0).contains(x));
            assert!((64.0..65.0).contains(y));
            assert!((7.0..8.0).contains(z));
        }
        assert_ne!(points[0], points[1]);
    }
}
