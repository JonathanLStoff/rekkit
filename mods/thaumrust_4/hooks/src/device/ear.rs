use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

const EAR: &str = "thaumrust_4:arcane_ear";
const EAR_POWERED: &str = "thaumrust_4:arcane_ear_powered";
const TUNE_KEY: &str = "ear";
const RANGE: i32 = 8;
const HEIGHT: i32 = 4;
const PULSE: i32 = 4;
const NOTES: i32 = 25;

#[derive(Default, Serialize, Deserialize)]
struct Ear {
    note: i32,
    pulse: i32,
}

fn is_ear(id: &str) -> bool {
    id == EAR || id == EAR_POWERED
}

fn with<R>(game: &mut Game<'_>, pos: [i32; 3], f: impl FnOnce(&mut Ear) -> R) -> Option<R> {
    game.native_with_mod_block_entity(pos, |other| {
        let mut ear: Ear = machine::get(&other.nbt, TUNE_KEY).unwrap_or_default();
        let out = f(&mut ear);
        machine::put(&mut other.nbt, TUNE_KEY, &ear);
        Some(out)
    })
    .flatten()
}

fn set_powered(game: &mut Game<'_>, pos: [i32; 3], on: bool) {
    game.native_set_block_property(pos, "powered", if on { "true" } else { "false" });
    game.native_update_signal_neighbors(pos);
}

pub fn right_click(host: &mut dyn ServerHost, event: &mut RightClickBlockEvent<'_>) {
    let pos = event.click.pos;
    let Some((id, empty)) = Game::new(host)
        .map(|g| g.with_player(event.click.player, event.click.stack))
        .map(|game| {
            (
                game.native_block(pos),
                game.held().is_none_or(|s| s.item.is_empty()),
            )
        })
    else {
        return;
    };
    if !is_ear(&id) || !empty {
        return;
    }
    event.cancelled = true;
    *event.cancellation_result = InteractionResult::Success;
    let Some(note) = Game::new(host).and_then(|mut game| {
        with(&mut game, pos, |e| {
            e.note = (e.note + 1) % NOTES;
            e.note
        })
    }) else {
        return;
    };
    if let Some(mut game) = Game::new(host).map(|g| g.with_player(event.click.player, None)) {
        game.native_chat(&format!("Arcane ear tuned to note {note}"));
    }
}

static HEARD: Mutex<Vec<(String, BlockPos, i32)>> = Mutex::new(Vec::new());

fn dimension_id(dimension: &LevelDimension) -> String {
    match dimension {
        LevelDimension::Overworld => "minecraft:overworld".to_owned(),
        LevelDimension::Nether => "minecraft:the_nether".to_owned(),
        LevelDimension::End => "minecraft:the_end".to_owned(),
        LevelDimension::Custom(key) => key.id().to_owned(),
    }
}

pub fn note_block_play(event: &NoteBlockPlayEvent<'_>) {
    if let Ok(mut heard) = HEARD.lock() {
        heard.push((dimension_id(&event.dimension), event.pos, event.note));
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let heard = HEARD
        .lock()
        .map(|mut heard| std::mem::take(&mut *heard))
        .unwrap_or_default();
    for (dimension, pos, note) in heard {
        if let Some(level) = host.level(dimension.as_str()) {
            hear(host, level, pos, note);
        }
    }
}

pub fn forget() {
    if let Ok(mut heard) = HEARD.lock() {
        heard.clear();
    }
}

fn hear(host: &mut dyn ServerHost, level: LevelRef, BlockPos { x, y, z }: BlockPos, note: i32) {
    let mut game = Game::at(host, level);
    let mut found = Vec::new();
    for dx in -RANGE..=RANGE {
        for dy in -HEIGHT..=HEIGHT {
            for dz in -RANGE..=RANGE {
                let at = [x + dx, y + dy, z + dz];
                if is_ear(&game.native_block(at)) {
                    found.push(at);
                }
            }
        }
    }
    for at in found {
        let hit = with(&mut game, at, |e| {
            let same = e.note == note;
            if same {
                e.pulse = PULSE;
            }
            same
        });
        if hit == Some(true) {
            set_powered(&mut game, at, true);
        }
    }
}

pub struct EarPart;

#[mod_api::horizon_part]
impl BlockPart for EarPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for EarPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if is_ear(event.block) {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let lit = Game::new(host).is_some_and(|game| {
            game.native_block_property(pos, "powered").as_deref() == Some("true")
        });
        if !lit {
            return;
        }
        let mut ear: Ear = machine::get(&event.entity.nbt, TUNE_KEY).unwrap_or_default();
        ear.pulse = (ear.pulse - 1).max(0);
        machine::put(&mut event.entity.nbt, TUNE_KEY, &ear);
        if ear.pulse == 0
            && let Some(mut game) = Game::new(host)
        {
            set_powered(&mut game, pos, false);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("arcane_ear")
        .blocks(&["arcane_ear"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, EarPart) {
        log::error!("{EAR}: {error:?}");
    }
}
