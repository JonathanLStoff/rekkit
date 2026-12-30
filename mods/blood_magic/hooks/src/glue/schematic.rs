use mod_api::*;
use rekkit_hooks::Game;

const BLOCK: &str = "blood_magic:schematic_saver";

pub(super) const FOLDER: &str = "schematics";

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("schematic_saver")
        .blocks(&["schematic_saver"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Saver) {
        log::error!("{BLOCK}: {error:?}");
    }
}

struct Saver;

#[mod_api::horizon_part]
impl BlockPart for Saver {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if game.native_block(pos) != BLOCK {
            return None;
        }
        let saved = blood_magic::schematic::save(pos, &mut |at| {
            let state = game.level.block_state(&*game.host, at)?;
            game.host.block_state_string(state)
        });
        let (schematic, count) = match saved {
            Ok(saved) => saved,
            Err(error) => {
                log::warn!("{BLOCK} at {pos:?}: {error}");
                return None;
            }
        };
        let file = format!("{FOLDER}/{}_{}_{}.json", pos[0], pos[1], pos[2]);
        let written = ConfigPath::new(&file)
            .map_err(|e| format!("{e:?}"))
            .and_then(|path| {
                game.host
                    .data_files()
                    .write(&path, schematic.to_string().as_bytes())
                    .map_err(|e| format!("{e:?}"))
            });
        match written {
            Ok(()) => {
                log::info!("{BLOCK}: wrote {count} blocks to {file}");
                game.native_with_mod_block_entity(pos, |entity| {
                    entity
                        .nbt
                        .insert("LastBlocks".into(), Tag::Int(count as i32));
                });
            }
            Err(error) => log::warn!("{BLOCK}: {file}: {error}"),
        }

        None
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Saver {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }
}
