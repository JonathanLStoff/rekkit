use crate::book_screen;
use crate::holder_items;
use crate::items::linking;
use crate::machines::receptacle_place;
use crate::portal;
use ::serde::{Deserialize, Serialize};
use ex::block_entities::displays;
use ex::blocks::crystal;
use mod_api::*;
use rekkit_hooks::game::{Game, Stack, build, known_key};
use rekkit_hooks::machine;
use std::collections::BTreeSet;
use std::sync::Mutex;

const KEY: &str = "Held";
const TICK_EVERY: i64 = 10;
const REACH: f64 = 8.0;

static OPENED: Mutex<Option<(u128, [i32; 3])>> = Mutex::new(None);
static POWERED: Mutex<BTreeSet<[i32; 3]>> = Mutex::new(BTreeSet::new());

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Held {
    item: String,
    count: u32,
    damage: u32,
    extra: Option<String>,
    #[serde(default)]
    owner: Option<String>,
}

impl Held {
    fn of(stack: &Stack) -> Self {
        Self {
            item: stack.item.clone(),
            count: stack.count,
            damage: stack.damage,
            extra: stack.extra.clone(),
            owner: None,
        }
    }

    pub fn stack(&self) -> Stack {
        Stack {
            item: self.item.clone(),
            count: self.count,
            damage: self.damage,
            extra: self.extra.clone(),
        }
    }
}

pub fn stored(game: &mut Game<'_>, pos: [i32; 3]) -> Option<Held> {
    if let Some(item) = holder_items::slot_book(game, pos) {
        return Some(Held::of(&game.stack(&item)));
    }
    legacy(game, pos)
}

fn legacy(game: &mut Game<'_>, pos: [i32; 3]) -> Option<Held> {
    game.native_with_mod_block_entity(pos, |e| machine::get::<Option<Held>>(&e.nbt, KEY))
        .flatten()
        .flatten()
}

fn adopt(game: &Game<'_>, entity: &mut ModBlockEntityView<'_>) {
    machine::sized(&mut entity.items, 1);
    if entity.items.first().is_some_and(Option::is_some) {
        return;
    }
    let Some(book) = machine::get::<Option<Held>>(&entity.nbt, KEY).flatten() else {
        return;
    };
    let Some(item) = game.engine(&book.stack()) else {
        return;
    };
    let Some(slot) = entity.items.first_mut() else {
        return;
    };
    *slot = Some(item);
    entity.nbt.remove(&KEY.into());
}

fn store(game: &mut Game<'_>, pos: [i32; 3], held: Option<Held>) {
    if holder_items::in_slot(game, pos) {
        let item = held.as_ref().and_then(|held| game.engine(&held.stack()));
        if held.is_some() && item.is_none() {
            return;
        }
        game.set_item_slot(pos, 0, item);
        game.native_with_mod_block_entity(pos, |e| {
            e.nbt.remove(&KEY.into());
        });
    } else {
        game.native_with_mod_block_entity(pos, |e| match &held {
            Some(held) => {
                machine::put(&mut e.nbt, KEY, held);
            }
            None => {
                e.nbt.remove(&KEY.into());
            }
        });
    }
    game.sync(pos);
}

pub fn opened_book(host: &mut dyn ServerHost, player: u128) -> Option<ItemStack> {
    let (opened, pos) = (*OPENED.lock().ok()?)?;
    if opened != player {
        return None;
    }
    let at = host.player(player)?.entity().position(&*host)?;
    let reach = [
        f64::from(pos[0]) + 0.5 - at[0],
        f64::from(pos[1]) + 0.5 - at[1],
        f64::from(pos[2]) + 0.5 - at[2],
    ];
    if reach.iter().map(|d| d * d).sum::<f64>() > REACH * REACH {
        return None;
    }
    let mut game = Game::new(host)?;
    let held = stored(&mut game, pos)?;
    game.engine(&held.stack())
}

fn facing_yaw(state: &str) -> f32 {
    let facing = state
        .split("facing=")
        .nth(1)
        .and_then(|rest| rest.split([',', ']']).next())
        .unwrap_or("");
    match facing {
        "west" => 90.0,
        "north_west" => 135.0,
        "north" => 180.0,
        "north_east" => 225.0,
        "east" => 270.0,
        "south_east" => 315.0,
        "south_west" => 45.0,
        _ => 0.0,
    }
}

fn show(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
    let state = host.block_state_string(event.state).unwrap_or_default();
    let lying = state.starts_with("mystcraft:lectern");
    let (lift, scale) = if lying {
        (0.9, 0.8)
    } else if state.starts_with("mystcraft:bookstand") {
        (0.5, 0.7)
    } else {
        return;
    };
    let shown = if lying {
        let Some(held) = machine::get::<Option<Held>>(&event.entity.nbt, KEY).flatten() else {
            return;
        };
        let Some(key) = Identifier::parse(&held.item)
            .ok()
            .and_then(|id| host.item_key(&id))
        else {
            return;
        };
        build(key, &held.stack())
    } else {
        event.entity.items.first().cloned().flatten()
    };
    let Some(shown) = shown else {
        return;
    };
    event.draw.push();
    event.draw.translate([0.5, lift, 0.5]);
    event
        .draw
        .rotate_about([0.0, 1.0, 0.0], facing_yaw(&state), [0.0; 3]);
    if lying {
        event.draw.rotate_about([1.0, 0.0, 0.0], -90.0, [0.0; 3]);
    }
    event.draw.scale([scale; 3]);
    event.draw.item(&shown, ItemDisplayContext::Fixed, None, 0);
    event.draw.pop();
}

pub struct Holder;

#[mod_api::horizon_part]
impl BlockEntityPart for Holder {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == RECEPTACLE || event.block == holder_items::BOOKSTAND {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let book = machine::get::<Option<Held>>(&event.entity.nbt, KEY).flatten();
        pulse(host, pos, book.as_ref());
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.game_time() % TICK_EVERY != 0 {
            return;
        }
        let _ = game.key(displays::LINK_BOOK);
        if holder_items::in_slot(&game, pos) {
            adopt(&game, &mut event.entity);
            return;
        }
        if game.native_block(pos) != RECEPTACLE {
            return;
        }
        if !backed(&game, pos) {
            detach(&mut game, pos, book);
            return;
        }
        portal::tend(&mut game, pos, book.is_some());
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut tag = Compound::default();
        tag.insert(KEY.into(), event.entity.nbt.get(&KEY.into())?.clone());
        Some(tag)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        show(host, event);
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(holder_items::admits(event.slot, event.stack.item()))
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let Some(held) = machine::get::<Option<Held>>(&event.entity.nbt, KEY).flatten() else {
            return;
        };
        if let Some(key) = known_key(&held.item)
            && let Some(item) = build(key, &held.stack())
        {
            event.drops.push(item);
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for Holder {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let player = event.click.player;
        let mut game = Game::new(host)?.with_player(player, None);
        let kind = displays::kind(&game.native_block(pos))?;
        let book = stored(&mut game, pos)?;
        if game.held().is_none() && (game.is_sneaking() || kind.takes_back_when_empty_hand()) {
            game.give(&book.stack());
            store(&mut game, pos, None);
            portal::tend(&mut game, pos, false);
            return game.answer();
        }
        if kind == displays::Kind::Receptacle {
            return None;
        }
        let stack = game.engine(&book.stack())?;
        let title = linking::read_link(&stack)?.name;
        drop(game);
        *OPENED.lock().ok()? = Some((player, pos));
        book_screen::open(host, player, book_screen::MENU, &title)
            .map(|_| InteractionResult::Success)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let held = event.click.stack?;
        let game = Game::new(host)?;
        let kind = displays::kind(&game.native_block(pos))?;
        if !kind.accepts(&game.item_id(held.item())) {
            return None;
        }
        let mut game = game.with_player(event.click.player, Some(held));
        if stored(&mut game, pos).is_some() {
            return None;
        }
        let stack = game.held()?.clone();
        let mut held = Held::of(&stack);
        held.count = 1;
        held.owner = Some(event.click.player.to_string());
        store(&mut game, pos, Some(held));
        game.consume_held();
        portal::tend(&mut game, pos, true);
        game.answer()
    }
}

fn backed(game: &Game, pos: [i32; 3]) -> bool {
    let Some(by) = game
        .native_block_property(pos, "facing")
        .as_deref()
        .and_then(receptacle_place::step)
    else {
        return false;
    };
    game.native_block([pos[0] + by[0], pos[1] + by[1], pos[2] + by[2]]) == crystal::ID
}

fn detach(game: &mut Game<'_>, pos: [i32; 3], book: Option<Held>) {
    game.set_block(pos, "minecraft:air");
    if let Some(book) = book {
        game.pop_resource(pos, book.stack());
    }
    game.pop_resource(
        pos,
        Stack {
            item: RECEPTACLE.into(),
            count: 1,
            damage: 0,
            extra: None,
        },
    );
}

fn pulse(host: &mut dyn ServerHost, pos: [i32; 3], held: Option<&Held>) {
    let Some(game) = Game::new(host) else {
        return;
    };
    if game.native_block(pos) != RECEPTACLE {
        return;
    }
    let on = game.native_neighbor_signal(pos) > 0;
    let Ok(mut powered) = POWERED.lock() else {
        return;
    };
    let was = powered.contains(&pos);
    if on {
        powered.insert(pos);
    } else {
        powered.remove(&pos);
    }
    drop(powered);
    if !on || was {
        return;
    }
    let Some(held) = held else {
        return;
    };
    let Some(owner) = held.owner.as_deref().and_then(|o| o.parse::<u128>().ok()) else {
        return;
    };
    let Some(book) = game.engine(&held.stack()) else {
        return;
    };
    let Some(name) = linking::read_link(&book).map(|link| link.name) else {
        return;
    };
    drop(game);
    if linking::travel_from(host, owner, &book).is_some()
        && let Some(mut chat) = Game::new(host).map(|g| g.with_player(owner, None))
    {
        chat.native_chat(&format!("Linking to {name}"));
    }
}

pub const RECEPTACLE: &str = "mystcraft:receptacle";

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("book_holder")
        .blocks(&["lectern", "bookstand", "receptacle"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Holder) {
        log::error!("mystcraft book holders: {error:?}");
    }
    holder_items::register(r);
}
