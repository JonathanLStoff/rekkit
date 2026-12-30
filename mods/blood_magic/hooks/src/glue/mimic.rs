use mod_api::*;
use rekkit_hooks::Game;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};

const BLOCK: &str = "blood_magic:mimic_block";
const AIR: &str = "minecraft:air";

const STORED: &str = "Block";

const TICKS: &str = "ticksRemaining";

const REAGENT: &str = "reagent";

const WATER: &str = "blood_magic:aquasalus";
const DROWNING: (&str, i32, i32) = ("blood_magic:drowning", 100, 1);

const SHAPED: &str = "Shaped";

static RESHAPE: Mutex<Vec<(LevelRef, [i32; 3], String)>> = Mutex::new(Vec::new());

static SEEN: LazyLock<Mutex<HashMap<[i32; 3], String>>> = LazyLock::new(Mutex::default);

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let queued: Vec<_> = {
        let mut queue = RESHAPE.lock().unwrap_or_else(PoisonError::into_inner);
        let (now, later) = queue.drain(..).partition(|(of, ..)| *of == level);
        *queue = later;
        now
    };
    for (level, pos, id) in queued {
        let shapes = host
            .block_key(&id)
            .and_then(|key| host.block_state_default(key))
            .and_then(|state| {
                let boxes = |kind| level.block_shape(&*host, state, pos, kind);
                Some(BlockEntityShapes::new(
                    boxes(BlockShapeKind::Outline)?,
                    boxes(BlockShapeKind::Collision)?,
                ))
            });
        let Some(entity) = host.block_entity(level, pos) else {
            continue;
        };
        if let Err(error) = entity.set_shapes(host, shapes) {
            log::error!("{BLOCK}: no shape at {pos:?}: {error:?}");
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("mimic_block")
        .blocks(&["mimic_block"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Mimic) {
        log::error!("{BLOCK}: {error:?}");
    }
}

fn int(nbt: &Compound, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(v)) => *v,
        _ => 0,
    }
}

fn put_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

fn text(nbt: &Compound, key: &str) -> Option<String> {
    let Some(Tag::String(id)) = nbt.get(&key.into()) else {
        return None;
    };
    id.to_string().ok().filter(|id| !id.is_empty())
}

fn stored(nbt: &Compound) -> Option<String> {
    text(nbt, STORED)
}

fn drown(game: &mut Game<'_>, pos: [i32; 3]) {
    let (id, ticks, amplifier) = DROWNING;
    let Some(key) = game.host.effect_key(id) else {
        return;
    };
    let min = pos.map(f64::from);
    let inside = game
        .level
        .entities_in(&*game.host, min, min.map(|v| v + 1.0));
    for entity in inside.unwrap_or_default() {
        if let Some(living) = game.host.living(entity) {
            let effect = ActiveEffect::new(key, ticks, amplifier, true, true, true);
            living.add_effect(&mut *game.host, &effect);
        }
    }
}

#[allow(dead_code)]
pub fn mimic(
    game: &mut Game<'_>,
    pos: [i32; 3],
    block: &str,
    duration: i32,
    reagent: &str,
) -> bool {
    if game.native_block(pos) == BLOCK {
        game.native_with_mod_block_entity(pos, |entity| {
            if stored(&entity.nbt).as_deref() == Some(block) {
                let kept = int(&entity.nbt, TICKS).max(duration);
                put_int(&mut entity.nbt, TICKS, kept);
            }
        });
        return false;
    }
    if game.native_block(pos) != AIR || !game.set_block(pos, BLOCK) {
        return false;
    }
    game.native_with_mod_block_entity(pos, |entity| {
        entity.nbt.insert(STORED.into(), Tag::String(block.into()));
        entity
            .nbt
            .insert(REAGENT.into(), Tag::String(reagent.into()));
        put_int(&mut entity.nbt, TICKS, duration);
    });
    game.sync(pos);
    true
}

struct Mimic;

#[mod_api::horizon_part]
impl BlockPart for Mimic {

    fn add_hit_effects(&self, host: &mut dyn ClientHost, event: &mut AddHitEffectsEvent<'_>) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let id = {
            let seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
            seen.get(&pos).cloned()
        };
        let Some(state) = id
            .and_then(|id| host.block_key(&id))
            .and_then(|key| host.block_state_default(key))
        else {
            return;
        };
        let Some(Some(sprites)) = host.block_sprites(&[state]).into_iter().next() else {
            return;
        };
        if let Some(face) = sprites.sides[event.face as usize].first() {
            *event.material = Some((face.texture.clone(), 0xFF_FFFF));
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Mimic {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.native_block(pos) != BLOCK {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let left = int(&event.entity.nbt, TICKS) - 1;
        if left > 0 {
            let id = stored(&event.entity.nbt).unwrap_or_default();
            let shaped = match event.entity.nbt.get(&SHAPED.into()) {
                Some(Tag::String(old)) => old.to_string().unwrap_or_default(),
                _ => String::new(),
            };
            if id != shaped {
                let made_from = Tag::String(id.as_str().into());
                event.entity.nbt.insert(SHAPED.into(), made_from);
                let mut queue = RESHAPE.lock().unwrap_or_else(PoisonError::into_inner);
                queue.push((game.level, pos, id));
            }
            put_int(&mut event.entity.nbt, TICKS, left);
            *event.reply = BlockEntityTickReply::Changed;
            if text(&event.entity.nbt, REAGENT).as_deref() == Some(WATER) {
                drown(&mut game, pos);
            }
            return;
        }
        game.set_block(pos, AIR);
        *event.reply = BlockEntityTickReply::Unchanged;
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let id = stored(&event.entity.nbt);
        if let Some(key) = id.as_deref().and_then(|id| host.block_key(id)) {
            event.draw.block(key, &[]);
        }
        let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
        match id {
            Some(id) => seen.insert(event.pos, id),
            None => seen.remove(&event.pos),
        };
    }
}
