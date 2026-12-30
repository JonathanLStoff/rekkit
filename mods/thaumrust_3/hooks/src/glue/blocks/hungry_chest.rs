//! The hungry chest: its slots and screen, the items it swallows, and its lid on both sides.
//!
//! The lid is not saved. The server keeps one for the sounds and tells the clients of viewers and swallows with
//! one-shot fields; each client moves its own (`LIDS`), which the renderer reads.

use crate::glue::entities::golems::lid;
use crate::glue::lying_item;
use mod_api::*;
use rekkit_hooks::Game;
use std::sync::Once;
use tc::hungry_chest::{
    BLOCK, Held, INVENTORY, Lid, Lids, SCREEN, SLOTS, STEEP_FRONT, Sound, TITLE, eating_sound,
    front, places, steep, swallow, touch_box,
};

/// The lids this client sees, by position: draw one `LIDS.openness(&pos, partial)` quarter turns open.
pub static LIDS: Lids<[i32; 3], BlockEntityRef> = Lids::new();

/// The server's lids, for their sounds.
static HEARD: Lids<(LevelRef, [i32; 3])> = Lids::new();

/// What the clients are told: the number of viewers after a change, and that it swallowed.
const VIEWERS: &str = "viewers";
const BITE: &str = "bite";

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, ChestBlock);
    let entity = r.block_entity_type("hungry_chest");
    let entity = entity.blocks(&["hungry_chest"]).build();
    if let Err(error) = r.block_entity_part(&entity, ChestEntity) {
        log::error!("{BLOCK}: {error:?}");
    }
    let all: Vec<usize> = (0..SLOTS).collect();
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            faces: std::array::from_fn(|_| all.clone()),
            inputs: all.clone(),
            outputs: all,
            menu: Some(BLOCK.into()),
        },
    );
}

/// How many hold a chest open: the original has one counter for golems and players.
fn everyone(golems: usize, players: u32) -> u32 {
    players.saturating_add(u32::try_from(golems).unwrap_or(u32::MAX))
}

/// The golems and the players who hold a chest open, after a change.
pub fn set_viewers(level: LevelRef, pos: [i32; 3], golems: usize, players: u32) {
    HEARD.edit((level, pos), (), |lid| {
        lid.set_viewers(everyone(golems, players));
    });
}

/// The players who look into a chest changed; other containers are not ours.
pub fn viewers(host: &mut dyn ServerHost, event: &ModContainerViewersEvent<'_>) {
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    if Game::at(host, level).native_block(event.pos) == BLOCK {
        let golems = lid::golems_at(level, event.pos);
        set_viewers(level, event.pos, golems, event.viewers);
    }
}

fn play(game: &mut Game, at: [f64; 3], sound: Sound) {
    game.play_sound(sound.name, at, sound.volume, sound.pitch);
}

/// A random number in 0..1 from the level.
fn roll(game: &mut Game) -> f32 {
    let level = game.level;
    level
        .with_random(game.host, |random| random.next_float())
        .unwrap_or(0.5)
}

/// Swallows what it can of one entity, if that is an item; false if nothing went in.
fn eat(game: &mut Game, items: &mut [Option<ItemStack>], entity: EntityRef) -> bool {
    let Some(item) = game.host.item_entity(entity) else {
        return false;
    };
    let Some(lying) = item.stack(&*game.host) else {
        return false;
    };
    let kind = ItemResource::of(&lying);
    let held: Vec<Option<Held>> = items
        .iter()
        .map(|slot| {
            slot.as_ref().map(|stack| Held {
                alike: kind.matches(stack),
                count: stack.count(),
            })
        })
        .collect();
    let max = game.host.max_stack_size(lying.item()).unwrap_or(1);
    let meal = swallow(&held, lying.count(), max);
    if meal.is_empty() {
        return false;
    }
    let at = entity.position(&*game.host);
    // First out of the world, then into the slots: a refusal must not double the items.
    match kind.to_stack(meal.left) {
        Some(rest) => {
            if let Err(error) = item.set_stack(game.host, rest) {
                log::error!("a hungry chest could not take from an item: {error:?}");
                return false;
            }
        }
        None => {
            if !lying_item::remove(game.host, item) {
                log::error!("a hungry chest could not take an item out of the world");
                return false;
            }
        }
    }
    for (slot, count) in meal.slots {
        items[slot] = kind.to_stack(count);
    }
    if let Some(at) = at {
        let sound = eating_sound(roll(game), roll(game));
        play(game, at, sound);
    }
    true
}

struct ChestBlock;

#[mod_api::horizon_part]
impl BlockPart for ChestBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let side = front(event.context.yaw);
        Some(event.state.with(&states, "facing", side).ok())
    }

    /// Only here is it known where the player stands, which the rule for a steep look needs.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let feet = event.placer.and_then(|placer| placer.position(&*host));
        if feet.is_some_and(|feet| steep(feet, event.pos)) {
            let mut game = Game::at(host, event.level);
            game.native_set_block_property(event.pos, "facing", STEEP_FRONT);
        }
    }
}

/// The vanilla chest's window, by its name in the GUI atlas: no `textures/`, no `.png`.
const PICTURE: &str = "minecraft:gui/container/generic_54";

/// A window is drawn every frame: a missing picture is logged once.
static NO_PICTURE: Once = Once::new();

/// Draws the window's background; false if the picture is missing. The picture has six rows: the top with
/// three of them, then the player's part.
fn panel(draw: &mut dyn DrawContext, [x, y]: [f32; 2]) -> bool {
    [(0.0, 0.0, 71.0), (126.0, 71.0, 96.0)]
        .into_iter()
        .all(|(from, to, height)| {
            let part = [0.0, from, SCREEN[0], height];
            let place = [x, y + to, SCREEN[0], height];
            draw.sprite(PICTURE, part, place, None)
        })
}

struct ChestEntity;

#[mod_api::horizon_part]
impl BlockPart for ChestEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for ChestEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        // An idle chest writes nothing back.
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let (level, pos) = (game.level, event.pos);

        let [low, high] = touch_box(pos);
        let touching = level.entities_in(&*game.host, low, high);
        let mut items = event.entity.items.clone();
        items.resize(SLOTS, None);
        let mut ate = false;
        for entity in touching.unwrap_or_default() {
            ate |= eat(&mut game, &mut items, entity);
        }

        let (news, noise) = HEARD.edit((level, pos), (), |lid| {
            if ate {
                lid.bite();
            }
            (lid.news(), lid.tick())
        });
        if let Some(noise) = noise {
            let sound = noise.sound(roll(&mut game));
            play(&mut game, pos.map(|at| f64::from(at) + 0.5), sound);
        }

        if ate {
            event.entity.items = items;
        }
        if ate || news.is_some() {
            let mut fields = Compound::default();
            if let Some(viewers) = news {
                let viewers = i32::try_from(viewers).unwrap_or(i32::MAX);
                fields.insert(VIEWERS.into(), Tag::Int(viewers));
            }
            if ate {
                fields.insert(BITE.into(), Tag::Byte(1));
            }
            event.entity.set_client_update_fields(fields);
            *event.reply = BlockEntityTickReply::Changed;
            game.sync(pos);
        }
    }

    /// The tag has only what was just sent, so a swallow is in it once.
    fn block_entity_data_received(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockEntityDataReceivedEvent<'_>,
    ) {
        let Some(pos) = event.entity.position(host) else {
            return;
        };
        LIDS.edit(pos, event.entity, |lid| {
            if let Some(Tag::Int(viewers)) = event.tag.get(&VIEWERS.into()) {
                lid.set_viewers(u32::try_from(*viewers).unwrap_or(0));
            }
            if event.tag.contains_key(&BITE.into()) {
                lid.bite();
            }
        });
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
        _: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        // The server plays the sounds.
        LIDS.edit(event.pos, event.block_entity, Lid::tick);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SCREEN[0],
            height: SCREEN[1],
            slots: places().into_iter().map(Some).collect(),
            inventory_x: INVENTORY[0],
            inventory_y: INVENTORY[1],
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        const LABEL: u32 = 0xFF40_4040;
        let [x, y] = event.origin;
        if !panel(&mut *event.draw, event.origin) {
            NO_PICTURE.call_once(|| log::error!("{BLOCK}: the game has no picture {PICTURE}"));
        }
        event.draw.text(TITLE, [x + 8.0, y + 6.0], LABEL, false);
        let inventory = [x + 8.0, y + SCREEN[1] - 94.0];
        event.draw.text("Inventory", inventory, LABEL, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes down the pictures drawn: name and place.
    #[derive(Default)]
    struct Paper(Vec<(String, [f32; 4])>);

    impl DrawContext for Paper {
        fn sprite(&mut self, name: &str, _: [f32; 4], dst: [f32; 4], _: Option<u32>) -> bool {
            self.0.push((name.into(), dst));
            true
        }
    }

    #[test]
    fn the_background_lies_behind_the_slots() {
        let mut paper = Paper::default();
        assert!(panel(&mut paper, [10.0, 20.0]));
        let name = "minecraft:gui/container/generic_54".to_owned();
        let top = [10.0, 20.0, SCREEN[0], 71.0];
        // As in the vanilla chest, the window's last row of pixels has no picture.
        let bottom = [10.0, 91.0, SCREEN[0], SCREEN[1] - 72.0];
        assert_eq!(paper.0, [(name.clone(), top), (name, bottom)]);
    }

    #[test]
    fn a_player_who_comes_and_goes_does_not_shut_the_lid_of_a_golem() {
        let mut lid = Lid::default();
        lid.set_viewers(everyone(1, 0));
        for _ in 0..12 {
            lid.tick();
        }
        for players in [1, 0] {
            lid.set_viewers(everyone(1, players));
            lid.tick();
            assert_eq!(lid.openness(1.0), 1.0);
        }
        // The golem is done while a player looks, then that one leaves too.
        lid.set_viewers(everyone(0, 1));
        lid.tick();
        assert_eq!(lid.openness(1.0), 1.0);
        lid.set_viewers(everyone(0, 0));
        lid.tick();
        assert!(lid.openness(1.0) < 1.0);
    }
}
