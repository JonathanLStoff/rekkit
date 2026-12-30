//! The brain in a jar (`TileJarBrain`, `BlockJar` meta 1): eats orbs, gives them back, and moves on the clients.
//!
//! A click is queued for the jar's own tick, since a write from outside would empty its `data` (the delay). The
//! xp of a broken jar is queued for the end of the level's tick: the hook that hears of it cannot make orbs.

use super::held::{self, Queue};
use crate::glue::client::particles::{below, draws};
use mod_api::*;
use rekkit_hooks::Game;
use std::sync::Mutex;
use tc::brain_jar::{
    BLOCK, Brain, CLICK_VOLUME, EAT_SOUND, EAT_VOLUME, JAR_SOUND, Look, Looks, ORB, REACH, Sees,
    cell, click_at, closest, eat_pitch, pull, reach,
};

/// Saved as the original names it; the clients get it too.
const XP: &str = "XP";

/// The jars this client sees, by position. For the renderer: `LOOKS.get(&pos)`, then `turn(partial)` (the
/// brain, in radians) and `wobble()` (the jar, in degrees).
pub static LOOKS: Looks<[i32; 3], BlockEntityRef> = Looks::new();

/// Once for each click.
static CLICKED: Mutex<Queue<()>> = Mutex::new(Queue::new());

/// The jars that went, with their xp.
static GONE: Mutex<Queue<u32>> = Mutex::new(Queue::new());

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, Jar);
    r.block_part(block, super::step_sound::JAR);
    let entity = r.block_entity_type("brain_in_a_jar");
    let entity = entity.blocks(&["brain_in_a_jar"]).build();
    if let Err(error) = r.block_entity_part(&entity, JarEntity) {
        log::error!("{BLOCK}: {error:?}");
    }
}

/// `block_changed_by`: however the jar went, by a command too. The jar itself is in the loot table.
pub fn changed(level: &dyn LevelHost, event: &BlockChangedByEvent<'_>) {
    if event.old.block() == event.new.block() || level.state_block(event.old) != Some(BLOCK) {
        return;
    }
    let data = event.old_block_entity.as_ref();
    let xp = data.and_then(|data| number(data, XP)).unwrap_or(0);
    if let Ok(xp @ 1..) = u32::try_from(xp) {
        let BlockPos { x, y, z } = event.pos;
        held::lock(&GONE).push(event.dimension.key().id(), [x, y, z], xp);
    }
}

/// `level_tick_post` on a server: the xp of the jars that went.
pub fn tick(host: &mut dyn ServerHost) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    for (pos, xp) in held::take(host, level, &GONE) {
        award(host, level, pos.map(f64::from), xp);
    }
    // Clicks on jars that were gone before their tick.
    held::forget_without(host, level, &CLICKED, BLOCK);
}

pub fn stopped() {
    held::lock(&CLICKED).clear();
    held::lock(&GONE).clear();
}

/// `right_click_block`: on the client that clicks, the jar wobbles and rings. The client must know that the jar
/// takes the click, or it would show the block in hand as placed.
pub fn clicked(host: &mut HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> bool {
    let HostSide::Client(host) = host else {
        return false;
    };
    let click = event.click;
    let pos = click.pos;
    {
        let host: &dyn Host = &**host;
        let Some(level) = host.level(click.dimension.key().id()) else {
            return false;
        };
        let block = level.block(host, pos);
        if !block.is_some_and(|block| block.id(host) == BLOCK) || passes(host, click.player) {
            return false;
        }
        if let Some(jar) = host.block_entity(level, pos) {
            let alive = |of: &BlockEntityRef| of.position(host).is_some();
            LOOKS.edit(pos, jar, alive, |look| look.clicked(click.hit.face, below));
        }
    }
    let at = pos.map(|at| f64::from(at) + 0.5);
    let mut sound = SoundPlay::at(JAR_SOUND, SoundSource::Blocks, at);
    sound.volume = CLICK_VOLUME;
    host.play_local_sound(&sound, 0);
    *event.cancellation_result = InteractionResult::Success;
    true
}

/// A sneaking player with something in a hand uses that, not the block.
fn passes(host: &dyn Host, player: u128) -> bool {
    let Some(player) = host.player(player) else {
        return false;
    };
    if player.is_secondary_use_active(host) != Some(true) {
        return false;
    }
    let Some(living) = host.living(player.entity()) else {
        return false;
    };
    [EquipmentSlot::MainHand, EquipmentSlot::OffHand]
        .into_iter()
        .any(|slot| living.equipment(host, slot).is_some())
}

fn award(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], xp: u32) {
    let [x, y, z] = at;
    if xp > 0 && !level.award_experience(host, x, y, z, xp) {
        log::error!("a brain in a jar lost {xp} xp at {at:?}");
    }
}

fn number(nbt: &Compound, name: &str) -> Option<i32> {
    match nbt.get(&name.into())? {
        Tag::Byte(value) => Some(i32::from(*value)),
        Tag::Short(value) => Some(i32::from(*value)),
        Tag::Int(value) => Some(*value),
        _ => None,
    }
}

fn xp_tag(xp: i32) -> Compound {
    [(XP.into(), Tag::Int(xp))].into()
}

/// The orbs in a space, with their places.
fn orbs(
    host: &dyn Host,
    level: LevelRef,
    [low, high]: [[f64; 3]; 2],
) -> Vec<(EntityRef, [f64; 3])> {
    let found = level.entities_in(host, low, high).unwrap_or_default();
    found
        .into_iter()
        .filter(|entity| entity.kind(host).is_some_and(|kind| kind.id(host) == ORB))
        .filter_map(|orb| Some((orb, orb.position(host)?)))
        .collect()
}

/// Eats what touches the jar.
fn eat(game: &mut Game, pos: [i32; 3], brain: &mut Brain) {
    let level = game.level;
    for (orb, at) in orbs(&*game.host, level, cell(pos)) {
        let Some(nbt) = orb.nbt(game.host) else {
            continue;
        };
        // Another jar may have had it in this tick.
        if !orb.discard(game.host) {
            continue;
        }
        let value = number(&nbt, "Value").unwrap_or(0);
        brain.eat(value, number(&nbt, "Count").unwrap_or(1));
        let pitch = level.with_random(game.host, |random| {
            eat_pitch(random.next_float(), random.next_float())
        });
        game.play_sound(EAT_SOUND, at, EAT_VOLUME, pitch.unwrap_or(1.0));
    }
}

/// What the brain on this client looks at: the nearest orb unless it is full, or else the nearest player.
fn sees(client: &dyn ClientHost, pos: [i32; 3], full: bool) -> Sees {
    let Some(level) = client.client_session().client_level() else {
        return Sees::Nothing;
    };
    let host: &dyn Host = client;
    if !full && let Some((_, at)) = closest(pos, orbs(host, level, reach(pos))) {
        return Sees::Orb(at);
    }
    let middle = pos.map(|at| f64::from(at) + 0.5);
    let [low, high] = [middle.map(|at| at - REACH), middle.map(|at| at + REACH)];
    let near = level.entities_in(host, low, high).unwrap_or_default();
    // The original's client keeps a player's place at the eyes.
    let eyes = near.into_iter().filter_map(|entity| {
        let player = host.living(entity)?.player(host)?;
        if player.is_spectator(host) == Some(true) {
            return None;
        }
        entity.eye_position(host)
    });
    nearest(middle, eyes).map_or(Sees::Nothing, Sees::Player)
}

/// The nearest of the players' `eyes` within reach of the `middle` of a jar.
fn nearest(middle: [f64; 3], eyes: impl Iterator<Item = [f64; 3]>) -> Option<[f64; 3]> {
    let far = |at: &[f64; 3]| -> f64 { (0..3).map(|i| (at[i] - middle[i]).powi(2)).sum() };
    eyes.filter(|at| far(at) < REACH * REACH)
        .min_by(|a, b| far(a).total_cmp(&far(b)))
}

struct Jar;

#[mod_api::horizon_part]
impl BlockPart for Jar {
    /// `BlockJar#addBlockHitEffects`: a hit makes a jar that stands still wobble, and no crumbs fly.
    fn add_hit_effects(&self, host: &mut dyn ClientHost, event: &mut AddHitEffectsEvent<'_>) {
        *event.material = None;
        let BlockPos { x, y, z } = event.pos;
        let pos = [x, y, z];
        let level = host.client_session().client_level();
        let host: &dyn Host = &*host;
        if let Some(jar) = level.and_then(|level| host.block_entity(level, pos)) {
            let alive = |of: &BlockEntityRef| of.position(host).is_some();
            LOOKS.edit(pos, jar, alive, |look| {
                if look.wobble() == [0.0; 2] {
                    look.clicked(event.face.normal(), below);
                }
            });
        }
    }

    /// `BlockJar#addBlockDestroyEffects`: no crumbs fly when it breaks either.
    fn add_destroy_effects(&self, _: &mut dyn ClientHost, event: &mut AddDestroyEffectsEvent<'_>) {
        *event.material = None;
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        held::lock(&CLICKED).push(host.dimension(), event.click.pos, ());
        Some(InteractionResult::Success)
    }
}

struct JarEntity;

#[mod_api::horizon_part]
impl BlockPart for JarEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for JarEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(xp_tag(0))
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let pos = event.pos;
        let dimension = host.dimension();
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let level = game.level;
        // `data` is not saved, as the delay was not.
        let before = Brain {
            xp: number(&event.entity.nbt, XP).unwrap_or(0),
            delay: event.entity.data.first().copied().unwrap_or(0),
        };
        let mut brain = before;

        let clicks = held::lock(&CLICKED).take(dimension, |at| at == pos);
        for _ in clicks {
            let given = brain.click(|bound| {
                let drawn = level.with_random(game.host, |random| random.next_int_bound(bound));
                drawn.and_then(Result::ok).unwrap_or(0)
            });
            let given = u32::try_from(given).unwrap_or(0);
            award(game.host, level, click_at(pos), given);
        }

        brain.cap();
        if brain.draws()
            && let Some((orb, at)) = closest(pos, orbs(&*game.host, level, reach(pos)))
            && let Some(add) = pull(pos, at)
        {
            let speed = orb.velocity(&*game.host).unwrap_or_default();
            orb.set_velocity(game.host, std::array::from_fn(|i| speed[i] + add[i]));
        }
        if brain.eats() {
            eat(&mut game, pos, &mut brain);
        }

        if brain == before {
            return;
        }
        event.entity.data = vec![brain.delay];
        event.entity.nbt.insert(XP.into(), Tag::Int(brain.xp));
        *event.reply = BlockEntityTickReply::Changed;
        if brain.xp != before.xp {
            game.sync(pos);
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(xp_tag(number(&event.entity.nbt, XP).unwrap_or(0)))
    }

    fn block_entity_data_received(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockEntityDataReceivedEvent<'_>,
    ) {
        let (Some(pos), Some(xp)) = (event.entity.position(host), number(event.tag, XP)) else {
            return;
        };
        let alive = |of: &BlockEntityRef| of.position(host).is_some();
        LOOKS.edit(pos, event.entity, alive, |look| look.xp = xp);
    }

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
        let pos = event.pos;
        let noises = {
            let host = &*host;
            let alive = |of: &BlockEntityRef| of.position(host).is_some();
            LOOKS.edit(pos, event.block_entity, alive, |look: &mut Look| {
                let brain = Brain {
                    xp: look.xp,
                    delay: 0,
                };
                look.tick(pos, sees(host, pos, brain.is_full()), below)
            })
        };
        for noise in noises.into_iter().flatten() {
            let at = pos.map(|at| f64::from(at) + 0.5);
            let mut sound = SoundPlay::at(noise.name, SoundSource::Blocks, at);
            sound.volume = noise.volume;
            let [low, more] = noise.pitch;
            let [draw] = draws();
            sound.pitch = low + draw * more;
            host.play_local_sound(&sound, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jar_waits_for_the_part_that_holds_it() {
        held::tests::each_part_works_its_own(&GONE, || 5);
        held::tests::each_part_works_its_own(&CLICKED, || ());
    }

    #[test]
    fn it_measures_to_the_eyes_of_players() {
        let middle = [0.5, 64.5, 0.5];
        let eyes = |feet: f64| [0.5, feet + 1.62, 0.5];
        // Feet within six blocks and eyes beyond them, then the other way round below the jar.
        assert_eq!(nearest(middle, [eyes(69.0)].into_iter()), None);
        assert_eq!(nearest(middle, [eyes(57.0)].into_iter()), Some(eyes(57.0)));
        let both = [eyes(60.0), eyes(64.0)];
        assert_eq!(nearest(middle, both.into_iter()), Some(eyes(64.0)));
    }

    #[test]
    fn xp_is_saved_as_the_original_names_it() {
        let nbt = xp_tag(321);
        assert_eq!(nbt.get(&"XP".into()), Some(&Tag::Int(321)));
        assert_eq!(number(&nbt, XP), Some(321));
        assert_eq!(number(&Compound::default(), XP), None);
    }
}
