use mod_api::*;
use rekkit_hooks::Game;

const BLOCK: &str = "force_field_camouflage";
const CAMO: &str = "Camo";

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(BLOCK).blocks(&[BLOCK]).build();
    let _ = r.block_entity_part(&entity, Part);
}

pub fn look_of(game: &Game, item: &str) -> Option<String> {
    let host: &dyn ServerHost = &*game.host;
    let key = game.key(item)?;
    let block = host.item_block(key)?.id(host).to_string();
    let state = game
        .host
        .block_key(&block)
        .and_then(|key| game.host.block_state_default(key))?;
    (game.host.block_states().is_solid_render(state) == Some(true)).then_some(block)
}

pub fn look(game: &Game, pos: [i32; 3]) -> Option<String> {
    let entity = game.host.block_entity(game.level, pos)?;
    read(&entity.data(&*game.host)?)
}

pub fn set(game: &mut Game, pos: [i32; 3], id: &str) {
    game.native_with_mod_block_entity(pos, |entity| {
        entity.nbt.insert(CAMO.into(), Tag::String(id.into()));
    });
    game.sync(pos);
}

fn read(nbt: &Compound) -> Option<String> {
    let Some(Tag::String(id)) = nbt.get(&CAMO.into()) else {
        return None;
    };
    id.to_string().ok().filter(|id| !id.is_empty())
}

struct Part;

#[mod_api::horizon_part]
impl BlockPart for Part {}

#[mod_api::horizon_part]
impl BlockEntityPart for Part {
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
        let Some(id) = read(&event.entity.nbt) else {
            return;
        };
        if let Some(key) = host.block_key(&id) {
            event.draw.block(key, &[]);
        }
    }
}
