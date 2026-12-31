use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};

<<<<<<< HEAD
=======
use rustbm::camouflage::{Faces, toggle_face};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::Game;
use rustbm::camouflage::{Faces, toggle_face};

use super::machine;

const BLOCK: &str = "rustbm:camouflage";

const COPIED: &str = "copied_block";

const FACES: [&str; 6] = [
    "glass_down",
    "glass_up",
    "glass_north",
    "glass_south",
    "glass_west",
    "glass_east",
];

const SOLID: &str = "solid";
const OWN_SPRITE: &str = "rustbm:block/camouflage_all";

const GLASS_SPRITE: &str = "block/glass";
const GRASS: &str = "minecraft:grass_block";
const WHITE: u32 = 0xFF_FFFF;

const GRASS_TINT: u32 = 0x91_BD59;
const UP: usize = 1;

static SPRITES: LazyLock<Mutex<HashMap<String, [String; 6]>>> = LazyLock::new(Mutex::default);

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("camouflage")
        .blocks(&["camouflage"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Camouflage) {
        log::error!("{BLOCK}: {error:?}");
    }
}

pub fn models_baked(context: &RegistrationContext, models: &BakedModels<'_>) {
    let Ok(blocks) = context.registry("minecraft:block") else {
        return;
    };

    let states: [&[(&str, &str)]; 5] = [
        &[],
        &[("axis", "y")],
        &[("snowy", "false")],
        &[("lit", "false")],
        &[("facing", "north")],
    ];
    let mut all = HashMap::new();
    for block in blocks.iter() {
        let mut sides: [Option<String>; 6] = Default::default();
        for state in states {
            let found = models.visit_block_state(block, state, |_, model| {
                for quad in model.quads() {
                    let side = Direction::ALL
                        .into_iter()
                        .position(|side| Some(side) == quad.cull_face);
                    if let Some(side) = side {
                        let sprite = quad.sprite.to_string();
                        let sprite = sprite.strip_prefix("minecraft:").unwrap_or(&sprite);
                        sides[side].get_or_insert_with(|| sprite.to_string());
                    }
                }
            });
            if found {
                break;
            }
        }
        if let [Some(a), Some(b), Some(c), Some(d), Some(e), Some(f)] = sides {
            all.insert(block.to_string(), [a, b, c, d, e, f]);
        }
    }
    *SPRITES.lock().unwrap_or_else(PoisonError::into_inner) = all;
}

pub fn emp(game: &mut Game, pos: [i32; 3]) -> bool {
    if game.native_block(pos) != BLOCK {
        return false;
    }
    game.native_with_mod_block_entity(pos, |entity| {
        entity.nbt.insert(COPIED.into(), Tag::String("".into()));
        set_faces(&mut entity.nbt, [false; 6]);
    });
    game.sync(pos);
    true
}

fn copied(nbt: &Compound) -> Option<String> {
    let Some(Tag::String(id)) = nbt.get(&COPIED.into()) else {
        return None;
    };
    id.to_string().ok().filter(|id| !id.is_empty())
}

fn faces(nbt: &Compound) -> Faces {
    FACES.map(|key| machine::flag(nbt, key))
}

fn set_faces(nbt: &mut Compound, faces: Faces) {
    for (key, on) in FACES.into_iter().zip(faces) {
        machine::set_flag(nbt, key, on);
    }
}

fn copyable(game: &Game, id: &str) -> bool {
    let Some(state) = game
        .host
        .block_key(id)
        .and_then(|key| game.host.block_state_default(key))
    else {
        return false;
    };
    game.host.block_states().is_solid_render(state) == Some(true)
}

pub fn sneak_wrench(host: &mut dyn ServerHost, event: &mut RightClickBlockEvent) {
    let pos = event.click.pos;
    let Some(game) = Game::new(host) else {
        return;
    };
    if game.native_block(pos) != BLOCK {
        return;
    }
    let game = game.with_player(event.click.player, event.click.stack);
    if game
        .held()
        .is_some_and(|held| rekkit_core::materials::is_wrench(&held.item))
    {
        *event.use_block = TriState::True;
    }
}

struct Camouflage;

#[mod_api::horizon_part]
impl BlockPart for Camouflage {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, event.click.stack);
        let id = game.held()?.item.clone();
        if rekkit_core::materials::is_wrench(&id) {
            if game.is_sneaking() {
                let solid = game.native_block_property(pos, SOLID).as_deref() != Some("false");
                let flipped = if solid { "false" } else { "true" };
                game.native_set_block_property(pos, SOLID, flipped);
            } else {
                let face = event.click.hit.face;
                let side = Direction::ALL
                    .into_iter()
                    .position(|side| side.normal() == face)?;
                game.native_with_mod_block_entity(pos, |entity| {
                    let mut flags = faces(&entity.nbt);
                    toggle_face(&mut flags, side);
                    set_faces(&mut entity.nbt, flags);
                })?;
            }
        } else if copyable(&game, &id) {
            game.native_with_mod_block_entity(pos, |entity| {
                entity
                    .nbt
                    .insert(COPIED.into(), Tag::String(id.as_str().into()));
            })?;
        } else {
            return None;
        }
        game.sync(pos);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Camouflage {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let nbt = &event.entity.nbt;
        let (block, glass) = (copied(nbt), faces(nbt));
        let grass = block.as_deref() == Some(GRASS);
        let hidden = hidden_faces(host, event.pos);

        if glass == [false; 6]
            && (grass || hidden == [false; 6])
            && let Some(key) = block.as_deref().and_then(|id| host.block_key(id))
            && event.draw.block(key, &[])
        {
            return;
        }
        let sprites = SPRITES.lock().unwrap_or_else(PoisonError::into_inner);
        let known = block.as_ref().and_then(|id| sprites.get(id));
        for (side, glass) in glass.into_iter().enumerate() {
            if hidden[side] {
                continue;
            }
            let sprite = match known {
                _ if glass => GLASS_SPRITE,
                Some(sprites) => &sprites[side],
                None => OWN_SPRITE,
            };
            let tint = if grass && !glass && side == UP {
                GRASS_TINT
            } else {
                WHITE
            };
            let mut only = [None; 6];
            only[side] = Some(CubeFace::new(sprite));
            event.draw.cube([0.0; 3], [16.0; 3], only, tint);
        }
    }
}

fn hidden_faces(host: &dyn ClientHost, [x, y, z]: [i32; 3]) -> Faces {
    let Some(level) = host.client_session().client_level() else {
        return [false; 6];
    };
    [
        [x, y - 1, z],
        [x, y + 1, z],
        [x, y, z - 1],
        [x, y, z + 1],
        [x - 1, y, z],
        [x + 1, y, z],
    ]
    .map(|pos| {
        level
            .block(host, pos)
            .is_some_and(|block| &*block.id(host) == BLOCK)
    })
}
