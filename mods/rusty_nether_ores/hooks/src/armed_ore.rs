//! The armed ore: an ore about to explode. An unseen entity at the ore's centre that waits
//! out its fuse, then explodes if the ore is still there.

use crate::settings::EXPLOSION_POWER;
use mod_api::*;
use std::sync::{Arc, OnceLock};

const PATH: &str = "armed_ore";
const KIND: &str = "rusty_nether_ores:armed_ore";

/// Ticks the ore waits before the one it explodes on.
const FUSE: i8 = 80;
/// The original's tracking range of 80 blocks.
const TRACKING_CHUNKS: i32 = 5;
const UPDATE_INTERVAL: i32 = 5;

/// What an armed ore saves.
#[derive(Clone, Debug, PartialEq, Eq, Wire)]
struct Armed {
    fuse: i8,
    /// The id of the block it was made for; without one it never explodes.
    target: Option<String>,
}

impl Armed {
    fn new(target: Option<String>) -> Self {
        Self { fuse: FUSE, target }
    }

    /// Whether `block`, the one at its position now, is the block it was made for.
    fn holds(&self, block: Option<&str>) -> bool {
        self.target.is_some() && self.target.as_deref() == block
    }

    /// One tick, with `block` the one at its position now.
    fn tick(&mut self, block: Option<&str>) -> Step {
        let there = self.holds(block);
        if self.fuse <= 0 {
            return Step::End { explode: there };
        }
        self.fuse -= 1;
        Step::Wait { smoke: there }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Wait { smoke: bool },
    End { explode: bool },
}

static ARMED: AttachmentType<Armed> = AttachmentType {
    namespace: "rusty_nether_ores",
    name: "armed_ore",
    default: || Armed::new(None),
    codec: Some(AttachmentCodec {
        encode: |armed| {
            let mut saved = Compound::new();
            saved.insert("Fuse".into(), Tag::Byte(armed.fuse));
            if let Some(target) = &armed.target {
                saved.insert("STarget".into(), Tag::String(target.as_str().into()));
            }
            Ok(saved)
        },
        decode: |saved| {
            let Some(Tag::Byte(fuse)) = saved.get(&"Fuse".into()) else {
                return Err(AttachmentError::Decode);
            };
            let target = match saved.get(&"STarget".into()) {
                Some(Tag::String(target)) => {
                    Some(target.to_string().map_err(|_| AttachmentError::Decode)?)
                }
                None => None,
                _ => return Err(AttachmentError::Decode),
            };
            Ok(Armed {
                fuse: *fuse,
                target,
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

static SMOKE: OnceLock<ParticleKey> = OnceLock::new();

struct ArmedOre;

impl EntityPartState for ArmedOre {
    type Data = Armed;
    const DATA: &'static AttachmentType<Armed> = &ARMED;
}

#[mod_api::horizon_part]
impl EntityPart for ArmedOre {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        let entity = event.entity;
        let Some(level) = entity.level(&*host) else {
            return;
        };
        let Some(at) = entity.position(&*host) else {
            return;
        };
        let block = block_id(&*host, level, at.map(|c| c.floor() as i32));
        let step = Self::edit_state(host, entity, |_, armed| armed.tick(block.as_deref()));
        match step {
            Ok(Step::Wait { smoke: false }) => {}
            Ok(Step::Wait { smoke: true }) => {
                if let Some(smoke) = SMOKE.get() {
                    let top = [at[0], at[1] + 0.5, at[2]];
                    let smoke = ParticleOptions::simple(*smoke);
                    level.send_particles(host, &smoke, None, top, [0.0; 3], 0.0, 1);
                }
            }
            Ok(Step::End { explode }) => {
                entity.discard(host);
                if explode {
                    // `Block` breaks blocks whatever the mob griefing rule says.
                    let blast = level.explode(
                        host,
                        None,
                        at,
                        EXPLOSION_POWER,
                        true,
                        ExplosionInteraction::Block,
                        ExplosionSettings::default(),
                    );
                    if let Err(error) = blast {
                        log::warn!("{KIND} at {at:?} did not explode: {error:?}");
                    }
                }
            }
            Err(error) => {
                log::error!("{KIND} at {at:?} removed, its state is lost: {error}");
                entity.discard(host);
            }
        }
    }
}

/// The original draws nothing for it.
struct Unseen;

impl EntityRenderer for Unseen {
    fn submit(
        &self,
        _entity: &EntityRenderState,
        _draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        Ok(())
    }
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let _ = SMOKE.set(r.particle_key("minecraft:smoke"));
    if let Err(error) = r.declare_general_entity(
        PATH,
        GeneralEntityCategory::Misc,
        0.0,
        0.0,
        GeneralSavePolicy::Save,
        true,
        TRACKING_CHUNKS,
        UPDATE_INTERVAL,
        1,
        &[],
    ) {
        log::error!("{KIND} not declared: {error:?}");
        return;
    }
    if let Err(error) = r.entity_part_with_state(KIND, ArmedOre) {
        log::error!("{error}");
    }
}

pub fn register_entity_renderers(
    _ctx: &RegistrationContext,
    event: &mut RegisterEntityRenderersEvent<'_>,
) {
    event.renderers.register(KIND.into(), Arc::new(Unseen));
}

/// Arms the block at `pos`: it explodes on its 81st tick from now if it is still the same
/// block. The sound, the chance and which blocks may be armed are the caller's. False, with
/// nothing armed, where there is no block or the entity could not be made.
pub fn arm(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(target) = block_id(&*host, level, pos) else {
        return false;
    };
    let centre = pos.map(|c| f64::from(c) + 0.5);
    let spawn = EntitySpawn::new(SpawnBody::General);
    let Some(entity) = level.spawn_entity(host, KIND, centre, &spawn) else {
        return false;
    };
    let armed = Armed::new(Some(target));
    if let Err(error) = ARMED.set(host, Holder::Entity(entity.id()), armed) {
        log::error!("{KIND} at {pos:?} not armed: {error:?}");
        entity.discard(host);
        return false;
    }
    true
}

/// The id of the block at `pos`; none for air or a place that isn't loaded.
fn block_id(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let id = level.block(host, pos)?.id(host);
    (!matches!(
        id.as_str(),
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    ))
    .then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORE: &str = "rusty_nether_ores:nether_coal_ore";

    fn armed() -> Armed {
        Armed::new(Some(ORE.into()))
    }

    /// The tick it ends on, counted from 1, and whether it exploded.
    fn end(mut armed: Armed, block: impl Fn(u32) -> Option<&'static str>) -> (u32, bool) {
        for tick in 1..=200 {
            if let Step::End { explode } = armed.tick(block(tick)) {
                return (tick, explode);
            }
        }
        panic!("the fuse never ended");
    }

    #[test]
    fn explodes_on_its_81st_tick() {
        assert_eq!(end(armed(), |_| Some(ORE)), (81, true));
    }

    #[test]
    fn a_changed_or_removed_block_does_not_explode() {
        let stone = |tick| Some(if tick < 40 { ORE } else { "minecraft:stone" });
        assert_eq!(end(armed(), stone), (81, false));
        assert_eq!(end(armed(), |tick| (tick < 81).then_some(ORE)), (81, false));
    }

    #[test]
    fn a_block_put_back_explodes() {
        assert_eq!(end(armed(), |tick| (tick > 80).then_some(ORE)), (81, true));
    }

    #[test]
    fn without_a_target_it_ends_quietly() {
        assert_eq!(end(Armed::new(None), |_| Some(ORE)), (81, false));
        assert_eq!(end(Armed::new(None), |_| None), (81, false));
    }

    #[test]
    fn smokes_only_while_its_block_is_there() {
        let mut armed = armed();
        assert_eq!(armed.tick(Some(ORE)), Step::Wait { smoke: true });
        assert_eq!(
            armed.tick(Some("minecraft:stone")),
            Step::Wait { smoke: false }
        );
        assert_eq!(armed.tick(None), Step::Wait { smoke: false });
    }

    #[test]
    fn fuse_and_target_survive_saving() {
        let codec = ARMED.codec.as_ref().unwrap();
        let mut half_burnt = armed();
        for _ in 0..30 {
            half_burnt.tick(Some(ORE));
        }
        for state in [half_burnt, Armed::new(None)] {
            let saved = (codec.encode)(&state).unwrap();
            assert_eq!((codec.decode)(&saved).unwrap(), state);
        }
        assert!((codec.decode)(&Compound::new()).is_err());
    }
}
