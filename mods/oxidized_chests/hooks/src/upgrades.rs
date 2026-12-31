use mod_api::*;
use oxidized_chests::{ID, Source, UPGRADES, Upgrade};
use rekkit_hooks::Game;

const CHEST: &str = "minecraft:chest";
const ITEMS: &str = "Items";
const LOOT: &str = "LootTable";

struct Part(Upgrade);

pub fn register(r: &mut dyn Registrar) {
    for up in UPGRADES {
        let key = r.item_key(&format!("{ID}:{}", up.name));
        r.item_part(key, Part(up));
    }
}

#[mod_api::horizon_part]
impl ItemPart for Part {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?.with_player(event.click.player, Some(event.stack));
        swap(&mut game, event.click.pos, self.0)?;
        Some(InteractionResult::Success)
    }
}

fn source_id(from: Source) -> String {
    match from {
        Source::Wood => CHEST.into(),
        Source::Chest(kind) => format!("{ID}:{}", kind.name()),
    }
}

fn busy(game: &Game<'_>, pos: [i32; 3]) -> bool {
    match game.host.block_entity(game.level, pos) {
        Some(entity) => entity
            .viewers(&*game.host)
            .is_none_or(|viewers| !viewers.is_empty()),
        None => true,
    }
}

fn other_half(game: &Game<'_>, pos: [i32; 3], facing: &str) -> Option<[i32; 3]> {
    let clockwise = match facing {
        "north" => [1, 0, 0],
        "east" => [0, 0, 1],
        "south" => [-1, 0, 0],
        _ => [0, 0, -1],
    };
    let (side, opposite) = match game.native_block_property(pos, "type").as_deref() {
        Some("left") => (clockwise, "right"),
        Some("right") => (clockwise.map(|v: i32| -v), "left"),
        _ => return None,
    };
    let other = std::array::from_fn(|i| pos[i] + side[i]);
    (game.native_block(other) == CHEST
        && game.native_block_property(other, "facing").as_deref() == Some(facing)
        && game.native_block_property(other, "type").as_deref() == Some(opposite))
    .then_some(other)
}

fn rollback(game: &mut Game<'_>, pos: [i32; 3], block: &str, facing: &str, before: Compound) {
    game.set_block_with(pos, block, &[("facing", facing)]);
    if let Some(entity) = game.host.block_entity(game.level, pos) {
        let _ = entity.replace_data(game.host, before);
    }
}

fn swap(game: &mut Game<'_>, pos: [i32; 3], up: Upgrade) -> Option<()> {
    let block = game.native_block(pos);
    if block != source_id(up.from) {
        return None;
    }
    let facing = game.native_block_property(pos, "facing")?;
    let other = if block == CHEST {
        other_half(game, pos, &facing)
    } else {
        None
    };
    if busy(game, pos) || other.is_some_and(|o| busy(game, o)) {
        return None;
    }
    let entity = game.host.block_entity(game.level, pos)?;
    let before = entity.data(&*game.host)?;
    if before.contains_key(&LOOT.into()) {
        return None;
    }
    let items = before.get(&ITEMS.into()).cloned();
    let mut emptied = before.clone();
    emptied.remove(&ITEMS.into());
    entity.replace_data(game.host, emptied).ok()?;

    let to = format!("{ID}:{}", up.to.name());
    if !game.set_block_with(pos, &to, &[("facing", facing.as_str())]) {
        let _ = entity.replace_data(game.host, before);
        return None;
    }
    let placed = game
        .host
        .block_entity(game.level, pos)
        .filter(|new| new.replace_data(game.host, before.clone()).is_ok());
    let kept = placed
        .and_then(|new| new.data(&*game.host))
        .is_some_and(|data| data.get(&ITEMS.into()).cloned() == items);
    if !kept {
        rollback(game, pos, &block, &facing, before);
        return None;
    }
    if let Some(o) = other {
        game.native_set_block_property(o, "type", "single");
    }
    game.consume_held();
    Some(())
}
