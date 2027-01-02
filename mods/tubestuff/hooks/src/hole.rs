use crate::hole_look;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::{known_key, remember};
use rekkit_hooks::page::{LABEL, Page};
use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tubestuff::hole::{self, NEXT, PAGE_SLOTS, PLACES, PREVIOUS};

const BLOCK: &str = "black_hole_chest";
const MENU: &str = "tubestuff:black_hole_chest";
const TEXTURE: &str = "tubestuff:gui/black_hole_chest";
const SIZE: [f32; 2] = [242.0, 203.0];
const PAGE: &str = "page";
const STORED: &str = "pages";
const END: &str = "stored_end";
const SLOT: &str = "slot";
const COUNT: &str = "count";
const ID: &str = "id";
const COMPONENTS: &str = "components";
const PREVIOUS_AT: [f32; 2] = [194.0, 122.0];
const NEXT_AT: [f32; 2] = [220.0, 122.0];
const BUTTON: [f32; 2] = [19.0, 18.0];

type Places = Vec<Option<ItemStack>>;

static WHEEL: Mutex<Vec<i32>> = Mutex::new(Vec::new());
static WATCHED: Mutex<BTreeSet<(String, [i32; 3])>> = Mutex::new(BTreeSet::new());
static LOADED: Mutex<BTreeSet<(String, [i32; 3])>> = Mutex::new(BTreeSet::new());

fn held<T>(lock: &'static Mutex<T>) -> MutexGuard<'static, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(BLOCK).blocks(&[BLOCK]).build();
    if let Err(error) = r.block_entity_part(&entity, Chest) {
        log::error!("tubestuff:{BLOCK}: {error:?}");
    }
    let block = r.block_key(&format!("tubestuff:{BLOCK}"));
    let all = || (0..PAGE_SLOTS).collect::<Vec<_>>();
    r.block_container(
        &block,
        ModContainer {
            slots: PAGE_SLOTS,
            menu: Some(MENU.into()),
            inputs: all(),
            outputs: all(),
            faces: std::array::from_fn(|_| all()),
        },
    );
}

pub fn server_stopped() {
    held(&WATCHED).clear();
    held(&LOADED).clear();
}

pub fn viewers(game: &Game, event: &ModContainerViewersEvent<'_>) {
    if game.native_block(event.pos) != MENU {
        return;
    }
    let place = (format!("{:?}", game.level), event.pos);
    if event.viewers > 0 {
        held(&WATCHED).insert(place);
    } else {
        held(&WATCHED).remove(&place);
    }
}

fn int(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

fn number(nbt: &Compound, key: &str) -> Option<usize> {
    int(nbt, key).and_then(|value| usize::try_from(value).ok())
}

fn read(host: &dyn Host, nbt: &Compound) -> Places {
    places(nbt, |id| {
        let key = host.item_key(id)?;
        remember(&id.to_string(), key);
        Some(key)
    })
}

fn places(nbt: &Compound, item: impl Fn(&Identifier) -> Option<ItemKey>) -> Places {
    let mut places: Places = vec![None; PLACES];
    let Some(Tag::List(list)) = nbt.get(&STORED.into()) else {
        return places;
    };
    for tag in list {
        let Tag::Compound(saved) = tag else {
            continue;
        };
        let Some(Tag::String(id)) = saved.get(&ID.into()) else {
            continue;
        };
        let key = Identifier::parse(&id.to_string_lossy())
            .ok()
            .and_then(|id| item(&id));
        let count = int(saved, COUNT).and_then(|count| u32::try_from(count).ok());
        let stack = key.and_then(|key| ItemStack::new(key, count.unwrap_or(1)));
        let (Some(at), Some(mut stack)) = (number(saved, SLOT), stack) else {
            log::error!("tubestuff:{BLOCK}: a stored stack could not be read");
            continue;
        };
        if let Some(Tag::Compound(components)) = saved.get(&COMPONENTS.into())
            && let Err(error) = stack.set_components(components.clone())
        {
            log::error!("tubestuff:{BLOCK}: the components of a stack were lost: {error:?}");
        }
        if let Some(place) = places.get_mut(at) {
            *place = Some(stack);
        }
    }
    places
}

fn write(host: &dyn Host, nbt: &mut Compound, places: &Places) {
    let list = places
        .iter()
        .enumerate()
        .filter_map(|(at, place)| {
            let stack = place.as_ref()?;
            let id = stack.item().id(host).to_string();
            remember(&id, stack.item());
            let mut saved = Compound::default();
            saved.insert(SLOT.into(), Tag::Int(at as i32));
            saved.insert(COUNT.into(), Tag::Int(stack.count() as i32));
            saved.insert(ID.into(), Tag::String(id.as_str().into()));
            if let Some(components) = stack.components() {
                saved.insert(
                    COMPONENTS.into(),
                    Tag::Compound(components.as_nbt().clone()),
                );
            }
            Some(Tag::Compound(saved))
        })
        .collect();
    nbt.insert(STORED.into(), Tag::List(list));
    nbt.insert(END.into(), Tag::Int(hole::used(places) as i32));
}

fn shown(nbt: &Compound) -> usize {
    number(nbt, PAGE).unwrap_or(0).min(hole::MAX_PAGES - 1)
}

fn stored_end(host: &dyn Host, nbt: &mut Compound) -> usize {
    if let Some(end) = number(nbt, END) {
        return end;
    }
    let end = hole::used(&read(host, nbt));
    nbt.insert(END.into(), Tag::Int(end as i32));
    end
}

fn pages(end: usize, live: &[Option<ItemStack>], shown: usize) -> usize {
    let live_end = match hole::used(live) {
        0 => 0,
        used => hole::region(shown).start + used,
    };
    hole::pages(end.max(live_end)).max(shown + 1)
}

fn turn(host: &dyn Host, nbt: &mut Compound, live: &mut Places, to: usize) {
    let from = shown(nbt);
    if from == to {
        return;
    }
    live.resize(PAGE_SLOTS, None);
    let mut places = read(host, nbt);
    hole::turn(&mut places, live, from, to);
    write(host, nbt, &places);
    nbt.insert(PAGE.into(), Tag::Int(to as i32));
}

fn put(host: &dyn Host, places: &mut [Option<ItemStack>], stack: &mut Option<ItemStack>) {
    for there in places.iter_mut().flatten() {
        let Some(moving) = stack.as_ref().filter(|s| s.is_stackable_with(there)) else {
            continue;
        };
        let most = host.max_stack_size(moving.item()).unwrap_or(1);
        let count = moving.count().min(most.saturating_sub(there.count()));
        if count > 0 && there.grow(count).is_ok() {
            *stack = stack.take().and_then(|moving| moving.shrink(count));
        }
    }
    if stack.is_some()
        && let Some(empty) = places.iter_mut().find(|place| place.is_none())
    {
        *empty = stack.take();
    }
}

fn put_elsewhere(host: &dyn Host, nbt: &mut Compound, stack: &mut Option<ItemStack>) {
    let shown = shown(nbt);
    let mut places = read(host, nbt);
    for page in (0..hole::MAX_PAGES).filter(|&page| page != shown) {
        if stack.is_none() {
            break;
        }
        put(host, &mut places[hole::region(page)], stack);
    }
    write(host, nbt, &places);
}

fn settle(host: &dyn Host, nbt: &mut Compound, live: &mut Places, end: usize) {
    if live.iter().all(Option::is_some) {
        if let Some(last) = live.last_mut() {
            put_elsewhere(host, nbt, last);
        }
    } else if end > 0 && live.iter().all(Option::is_none) {
        turn(host, nbt, live, 0);
        if live.iter().all(Option::is_none) {
            let first = read(host, nbt).iter().position(Option::is_some);
            turn(host, nbt, live, first.unwrap_or(0) / PAGE_SLOTS);
        }
    }
}

struct Chest;

#[mod_api::horizon_part]
impl BlockPart for Chest {}

#[mod_api::horizon_part]
impl BlockEntityPart for Chest {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(game) = Game::new(host) else {
            return;
        };
        let place = (format!("{:?}", game.level), event.pos);
        let idle = game.game_time() % 4 == 0 && !held(&WATCHED).contains(&place);
        let host: &dyn Host = &*game.host;
        let entity = &mut *event.entity;
        entity.items.resize(PAGE_SLOTS, None);
        let mut end = stored_end(host, &mut entity.nbt);
        if held(&LOADED).insert(place) && end > 0 {
            read(host, &entity.nbt);
        }
        if idle {
            settle(host, &mut entity.nbt, &mut entity.items, end);
            end = stored_end(host, &mut entity.nbt);
        }
        let page = shown(&entity.nbt);
        entity.data = vec![page as i32, pages(end, &entity.items, page) as i32];
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let button = event.context.id;
        if !matches!(button, PREVIOUS | NEXT) {
            return;
        }
        let host: &dyn Host = &*host;
        let entity = &mut *event.entity;
        let end = stored_end(host, &mut entity.nbt);
        let page = shown(&entity.nbt);
        let to = hole::stepped(page, pages(end, &entity.items, page), button);
        turn(host, &mut entity.nbt, &mut entity.items, to);
    }

    fn menu_quick_move_v2(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuQuickMoveV2Event<'_>,
    ) -> Flow {
        if event.slot < event.container_slots {
            return Flow::Continue;
        }
        let host: &dyn Host = &*host;
        put(host, &mut event.entity.items, event.stack);
        if event.stack.is_some() {
            put_elsewhere(host, &mut event.entity.nbt, event.stack);
        }
        Flow::Cancel
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let places = places(&event.entity.nbt, |id| known_key(&id.to_string()));
        event.drops.extend(places.into_iter().flatten());
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: (0..PAGE_SLOTS)
                .map(|at| Some(hole::page_slot_position(at)))
                .collect(),
            inventory_x: 5.0,
            inventory_y: 123.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let over = |origin: [f32; 2]| {
            (0..2).all(|i| (origin[i]..origin[i] + BUTTON[i]).contains(&event.at[i]))
        };
        if event.right {
            None
        } else if over(PREVIOUS_AT) {
            Some(PREVIOUS)
        } else {
            over(NEXT_AT).then_some(NEXT)
        }
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let number = |at: usize| event.data.get(at).and_then(|&n| usize::try_from(n).ok());
        let label = hole::label(number(0).unwrap_or(0), number(1).unwrap_or(1).max(1));
        let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
        page.text(&label, [172.0, 156.0], LABEL);
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        hole_look::submit(host, event);
    }
}

fn open(host: &dyn ClientHost) -> bool {
    host.screen_menu()
        .and_then(|menu| menu.kind(host)?)
        .is_some_and(|kind| kind == MENU)
}

pub fn scroll(host: &dyn ClientHost, by: f64) -> bool {
    if by == 0.0 || !open(host) {
        return false;
    }
    held(&WHEEL).push(if by > 0.0 { PREVIOUS } else { NEXT });
    true
}

pub fn client_tick(host: &mut dyn ClientHost) {
    let turns = std::mem::take(&mut *held(&WHEEL));
    if turns.is_empty() || !open(host) {
        return;
    }
    if let Some(menu) = host.screen_menu() {
        for button in turns {
            menu.click_button(host, button);
        }
    }
}
