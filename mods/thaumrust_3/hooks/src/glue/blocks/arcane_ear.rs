//! The arcane ear (`TileSensor`): the click, the note blocks it hears, its redstone.
//!
//! The hooks that tell of a note block and of a changed neighbour may not change the world: they queue, and the
//! ear's own tick acts. So does a click: writing the saved data from outside would empty the redstone count.
//! Block events, which play the notes, run before it in the same tick of the level.

use super::held::{self, Queue};
use mod_api::*;
use rekkit_hooks::Game;
use std::sync::{Mutex, OnceLock};
use tc::arcane_ear::{
    BLOCK, Ear, NOTES, POWER, Played, VOLUME, count, pitch, sound, tone_below, tone_of,
};

const POWERED: &str = "powered";
// Saved as the original names them.
const NOTE: &str = "note";
const TONE: &str = "tone";

static NOTE_PARTICLE: OnceLock<ParticleKey> = OnceLock::new();

/// The note blocks that played in this tick.
static PLAYED: Mutex<Queue<Played>> = Mutex::new(Queue::new());

/// The ears whose neighbour changed.
static CHANGED: Mutex<Queue<()>> = Mutex::new(Queue::new());

/// The ears that were clicked, once for each click.
static CLICKED: Mutex<Queue<()>> = Mutex::new(Queue::new());

pub fn register(r: &mut dyn Registrar) {
    NOTE_PARTICLE.get_or_init(|| r.particle_key("minecraft:note"));
    let block = r.block_key(BLOCK);
    r.block_part(block, EarBlock);
    let entity = r.block_entity_type("arcane_ear");
    let entity = entity.blocks(&["arcane_ear"]).build();
    if let Err(error) = r.block_entity_part(&entity, EarEntity) {
        log::error!("{BLOCK}: {error:?}");
    }
}

/// A note block plays. Only the game's own note block calls this, so ears do not hear each other.
pub fn note_block_play(event: &NoteBlockPlayEvent<'_>) {
    let Some(tone) = tone_of(event.instrument.name()) else {
        return;
    };
    let Ok(note) = u8::try_from(event.note) else {
        return;
    };
    let BlockPos { x, y, z } = event.pos;
    let pos = [x, y, z];
    let played = Played { pos, tone, note };
    held::lock(&PLAYED).push(event.dimension.key().id(), pos, played);
}

/// The end of a level's tick: the notes of this part of it have been heard, and ears that are gone need no new
/// instrument.
pub fn tick(host: &mut dyn ServerHost) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    held::take(host, level, &PLAYED);
    held::forget_without(host, level, &CHANGED, BLOCK);
    held::forget_without(host, level, &CLICKED, BLOCK);
}

pub fn stopped() {
    held::lock(&PLAYED).clear();
    held::lock(&CHANGED).clear();
    held::lock(&CLICKED).clear();
}

fn load(nbt: &Compound) -> Ear {
    let byte = |name: &str| match nbt.get(&name.into()) {
        Some(Tag::Byte(value)) => u8::try_from(*value).unwrap_or(0),
        _ => 0,
    };
    Ear {
        note: byte(NOTE).min(NOTES - 1),
        tone: byte(TONE),
    }
}

fn save(nbt: &mut Compound, ear: Ear) {
    nbt.insert(NOTE.into(), Tag::Byte(ear.note.cast_signed()));
    nbt.insert(TONE.into(), Tag::Byte(ear.tone.cast_signed()));
}

/// The instrument of the block below `pos`.
fn tone_at(game: &Game, [x, y, z]: [i32; 3]) -> u8 {
    let Some(below) = game.level.block(&*game.host, [x, y - 1, z]) else {
        return 0;
    };
    let id = below.id(&*game.host);
    tone_below(&id, |tag| game.host.block_in_tag(below, tag) == Some(true))
}

/// Plays `note`, if there is air above.
fn play(game: &mut Game, pos: [i32; 3], tone: u8, note: u8) {
    let [x, y, z] = pos;
    let above = game.native_block([x, y + 1, z]);
    if !matches!(
        above.as_str(),
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    ) {
        return;
    }
    let level = game.level;
    let [x, y, z] = pos.map(f64::from);
    let middle = [x + 0.5, y + 0.5, z + 0.5];
    let sound = sound(tone);
    let source = SoundSource::Records;
    level.play_sound(game.host, &sound, middle, source, VOLUME, pitch(note));
    if let Some(particle) = NOTE_PARTICLE.get() {
        let particle = ParticleOptions::simple(*particle);
        // A count of 0 is one particle; its motion is the colour.
        let colour = [f64::from(note) / 24.0, 0.0, 0.0];
        let at = [x + 0.5, y + 1.2, z + 0.5];
        level.send_particles(game.host, &particle, None, at, colour, 1.0, 0);
    }
}

/// Shows the redstone, and tells the blocks around and those behind them, which it powers through a block.
fn power(game: &mut Game, pos: [i32; 3], on: bool) {
    let text = if on { "true" } else { "false" };
    if !game.native_set_block_property(pos, POWERED, text) {
        return;
    }
    let level = game.level;
    let Some(state) = level.block_state(&*game.host, pos) else {
        return;
    };
    let [x, y, z] = pos;
    let places = [
        pos,
        [x, y - 1, z],
        [x, y + 1, z],
        [x, y, z - 1],
        [x, y, z + 1],
        [x - 1, y, z],
        [x + 1, y, z],
    ];
    for at in places {
        // An error is a place that is not loaded.
        let _ = level.update_neighbors(game.host, at, state, NeighbourUpdate::Neighbours);
    }
}

struct EarBlock;

#[mod_api::horizon_part]
impl BlockPart for EarBlock {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        held::lock(&CLICKED).push(host.dimension(), event.click.pos, ());
        Some(InteractionResult::Success)
    }

    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        held::lock(&CHANGED).push_new(event.dimension.key().id(), [x, y, z], ());
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    /// Weak and strong, on every side.
    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        if level.state_property(event.state, POWERED) == Some("true") {
            event.signal = POWER;
        }
    }
}

struct EarEntity;

#[mod_api::horizon_part]
impl BlockPart for EarEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for EarEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        save(&mut nbt, Ear::default());
        Some(nbt)
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let pos = event.pos;
        let dimension = host.dimension();
        let mut ear = load(&event.entity.nbt);
        let Some(mut game) = Game::new(host) else {
            return;
        };
        // The locks end here: what follows changes blocks, which queues again.
        let [clicks, changes] =
            [&CLICKED, &CHANGED].map(|of| held::lock(of).take(dimension, |at| at == pos).len());
        let before = ear;
        if clicks > 0 || changes > 0 {
            let below = tone_at(&game, pos);
            for _ in 0..clicks {
                ear.raise();
                play(&mut game, pos, below, ear.note);
            }
            // As in the original, a click alone does not set what it listens for.
            if changes > 0 {
                ear.tone = below;
            }
        }
        if ear != before {
            save(&mut event.entity.nbt, ear);
            *event.reply = BlockEntityTickReply::Changed;
        }
        let heard = held::lock(&PLAYED)
            .of(dimension)
            .any(|(_, played)| ear.hears(pos, played));
        // `data` is not saved, as the count was not. It is empty in the first tick, when the block may still
        // show the signal it was unloaded with.
        let before = event.entity.data.first().copied();
        let left = count(before.unwrap_or(0), heard);
        if before == Some(left) && !heard {
            return;
        }
        event.entity.data = vec![left];
        *event.reply = BlockEntityTickReply::Changed;
        if heard {
            // The original names no instrument here, which its block plays as the harp.
            play(&mut game, pos, 0, ear.note);
        }
        power(&mut game, pos, left > 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_part_of_a_level_forgets_only_its_own_notes_and_ears() {
        let played = Played {
            pos: [0; 3],
            tone: 1,
            note: 2,
        };
        held::tests::each_part_works_its_own(&PLAYED, || played);
        held::tests::each_part_works_its_own(&CHANGED, || ());
        held::tests::each_part_works_its_own(&CLICKED, || ());
    }

    #[test]
    fn a_save_keeps_note_and_tone_under_the_names_of_the_original() {
        let ear = Ear { note: 24, tone: 4 };
        let mut nbt = Compound::default();
        save(&mut nbt, ear);
        assert_eq!(nbt.get(&"note".into()), Some(&Tag::Byte(24)));
        assert_eq!(nbt.get(&"tone".into()), Some(&Tag::Byte(4)));
        assert_eq!(load(&nbt), ear);
        assert_eq!(load(&Compound::default()), Ear::default());
    }
}
