use super::{engine_stack, facing_toward, held, loose};
use fo::mail::*;
use mod_api::text::TextStyle;
use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, component_text};
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

const LETTERS: &str = "forustry:letters";
const CATALOGUE: &str = "forustry:catalogue";
const MAILBOX: &str = "forustry:mail_mailbox";
const TRADER: &str = "forustry:mail_trade_station";
const COLLECTOR: &str = "forustry:mail_stamp_collector";
const LETTER_MENU: &str = "forustry:letter";
const NAME_MENU: &str = "forustry:mail_trade_name";
const CATALOGUE_MENU: &str = "forustry:catalogue";
const DATA: &str = "minecraft:custom_data";
const SAVED: &str = "forustry:letter";

const RECIPIENT: i32 = 0x20_0000;
const TEXT: i32 = 0x20_0001;
const CARRIER: i32 = 0x20_0002;
const PREVIOUS: i32 = 0x20_0003;
const NEXT: i32 = 0x20_0004;
const FILTER: i32 = 0x20_0005;
const USE: i32 = 0x20_0006;
const BACKSPACE: i32 = 8;
const ENTER: i32 = 13;

const ALERT: u8 = 0;
const ADDRESS: u8 = 1;
const LETTER: u8 = 2;
const STATION: u8 = 3;

#[derive(PayloadCodec, Clone, Default)]
pub struct Shown {
    pub kind: u8,
    pub a: i32,
    pub b: i32,
    pub text: String,
}

static SENDER: OnceLock<ToClient<Shown>> = OnceLock::new();
static INPUT: OnceLock<ToServer<Shown>> = OnceLock::new();

#[derive(Clone)]
enum What {
    Letter(i32),
    Mailbox,
    Trader(String),
    Name((String, [i32; 3]), String),
    Catalogue { filter: u8, page: usize },
}

struct Session {
    window: i32,
    what: What,
    focus: i32,
}

static SESSIONS: Mutex<BTreeMap<u128, Session>> = Mutex::new(BTreeMap::new());

static PICKED: Mutex<BTreeMap<u128, String>> = Mutex::new(BTreeMap::new());
static VIEW: Mutex<[Option<Shown>; 4]> = Mutex::new([None, None, None, None]);
static TYPED: Mutex<Vec<i32>> = Mutex::new(Vec::new());

const MOVES: &str = "moves";

static MOVED: Mutex<Vec<(LevelRef, [i32; 3])>> = Mutex::new(Vec::new());

static OFFICE: Mutex<Option<PostOffice>> = Mutex::new(None);

struct Gone {
    dimension: String,
    pos: [i32; 3],
    moves: Vec<Move>,
    drops: bool,
}

static GONE: Mutex<Vec<Gone>> = Mutex::new(Vec::new());

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn file() -> Option<ConfigPath> {
    ConfigPath::new("mail.json").ok()
}

fn office(host: &mut dyn ServerHost) -> Option<PostOffice> {
    settle(host);
    read_office(host)
}

fn read_office(host: &dyn ServerHost) -> Option<PostOffice> {
    if let Some(post) = lock(&OFFICE).clone() {
        return Some(post);
    }
    let post = match host.world_data_files().read(&file()?) {
        Ok(bytes) => ::serde_json::from_slice(&bytes)
            .map_err(|error| log::error!("forustry: mail.json is damaged: {error}"))
            .ok()?,
        Err(ConfigFileError::NotFound) => PostOffice::default(),
        Err(error) => {
            log::error!("forustry: mail is not read: {error:?}");
            return None;
        }
    };
    *lock(&OFFICE) = Some(post);
    lock(&OFFICE).clone()
}

pub fn forget() {
    *lock(&OFFICE) = None;
    lock(&MOVED).clear();
    lock(&GONE).clear();
}

fn keep(host: &dyn ServerHost, office: &PostOffice) -> bool {
    let (Some(path), Ok(bytes)) = (file(), ::serde_json::to_vec(office)) else {
        return false;
    };
    let done = host.world_data_files().write(&path, &bytes);
    if let Err(error) = &done {
        log::error!("forustry: mail is not saved: {error:?}");
        return false;
    }
    *lock(&OFFICE) = Some(office.clone());
    true
}

fn moves(nbt: &Compound) -> Vec<Move> {
    match nbt.get(&MOVES.into()) {
        Some(Tag::String(text)) => {
            ::serde_json::from_str(&text.to_string_lossy()).unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

fn fold(host: &mut dyn ServerHost, at: &(String, [i32; 3]), nbt: &mut Compound) -> bool {
    let moves = moves(nbt);
    if moves.is_empty() {
        return false;
    }
    let Some(mut post) = read_office(host) else {
        return false;
    };
    if let Some(station) = post.stations.values_mut().find(|s| s.at == *at) {
        station.moved(&moves);
        if !keep(host, &post) {
            return false;
        }
    }
    nbt.remove(&MOVES.into());
    true
}

pub fn settle(host: &mut dyn ServerHost) {
    if host.transaction_lifecycle() != TransactionLifecycle::None {
        return;
    }
    let gone = std::mem::take(&mut *lock(&GONE));
    for station in gone {
        close(host, station);
    }
    let moved = std::mem::take(&mut *lock(&MOVED));
    for (level, pos) in moved {
        let Some(entity) = host.block_entity(level, pos) else {
            continue;
        };
        let Some(mut nbt) = entity.data(host) else {
            continue;
        };
        let at = (level.dimension_id().to_string(), pos);
        if fold(host, &at, &mut nbt)
            && let Err(error) = entity.replace_data(host, nbt)
        {
            log::error!("forustry: the trade station at {pos:?} was not saved: {error:?}");
        }
    }
}

fn name_of(host: &dyn ServerHost, uuid: u128) -> Option<String> {
    host.player(uuid)?.name(host)
}

fn tell(game: &mut Game, text: &str) {
    game.native_chat(text);
}

fn show(host: &mut dyn ServerHost, uuid: u128, shown: Shown) {
    if let (Some(sender), Some(player)) = (SENDER.get(), host.player(uuid)) {
        let _ = sender.send(host, player, &shown);
    }
}

fn letter_in(data: &Compound) -> Option<Letter> {
    match data.get(&DATA.into()) {
        Some(Tag::Compound(custom)) => match custom.get(&SAVED.into()) {
            Some(Tag::String(text)) => ::serde_json::from_str(&text.to_string_lossy()).ok(),
            _ => None,
        },
        _ => None,
    }
}

fn read_letter(held: &Held) -> Letter {
    let data = held.extra.as_deref().and_then(component_text::read);
    data.and_then(|data| letter_in(&data)).unwrap_or_default()
}

pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    const GREY: u32 = 0xFFAA_AAAA;
    if event.stack.item().id(host) != LETTERS {
        return;
    }
    let data = event.stack.components();
    let Some(letter) = data.and_then(|components| letter_in(components.as_nbt())) else {
        event.lines.push((Text::literal("<Blank>"), GREY));
        return;
    };
    for (label, address) in [("From", &letter.sender), ("To", &letter.recipient)] {
        if let Some(address) = address.as_ref().filter(|a| !a.name.is_empty()) {
            let line = format!("{label}: {}", address.name);
            event.lines.push((Text::literal(line), GREY));
        }
    }
}

fn letter_item(letter: &Letter) -> Held {
    let mut held = Held::new(LETTERS, 1);
    if *letter == Letter::default() {
        return held;
    }
    let mut custom = Compound::default();
    if let Ok(text) = ::serde_json::to_string(letter) {
        custom.insert(SAVED.into(), Tag::String(text.as_str().into()));
    }
    if !letter.size().is_empty() {
        custom.insert("size".into(), Tag::String(letter.size().into()));
    }
    if letter.state != State::Fresh {
        custom.insert("state".into(), Tag::String(letter.state.id().into()));
    }
    let mut data = Compound::default();
    data.insert(DATA.into(), Tag::Compound(custom));
    held.extra = component_text::write(&data);
    held
}

fn player_stack(
    game: &mut Game,
    uuid: u128,
    slot: i32,
) -> (ItemPlace, Option<ItemStack>, Option<Held>) {
    let place = ItemPlace::PlayerSlot { player: uuid, slot };
    let raw = place.stack(&mut *game.host);
    let ours = raw.as_ref().map(|stack| held(game, stack));
    (place, raw, ours)
}

fn replace(game: &mut Game, place: &ItemPlace, old: Option<ItemStack>, new: Option<&Held>) -> bool {
    let new = match new {
        Some(held) => match engine_stack(game, held) {
            Some(stack) => Some(stack),
            None => return false,
        },
        None => None,
    };
    let done = game.host.transaction(|host, tx| {
        if let Some(old) = &old
            && place.extract(host, tx, &ItemResource::of(old), old.count()) != old.count()
        {
            return Err(());
        }
        if let Some(new) = &new
            && place.insert(host, tx, &ItemResource::of(new), new.count()) != new.count()
        {
            return Err(());
        }
        Ok(())
    });
    done.is_ok()
}

fn slot_count(what: &What) -> usize {
    match what {
        What::Letter(_) => LETTER_SLOTS,
        What::Mailbox => BOX_SLOTS,
        What::Trader(_) => STATION_SLOTS,
        What::Name(..) | What::Catalogue { .. } => 1,
    }
}

fn contents(game: &mut Game, uuid: u128, what: &What, post: &mut PostOffice) -> Vec<Option<Held>> {
    let mut slots = match what {
        What::Letter(slot) => player_stack(game, uuid, *slot)
            .2
            .map_or_else(Vec::new, |held| read_letter(&held).slots),
        What::Mailbox => name_of(game.host, uuid).map_or_else(Vec::new, |name| {
            post.open_box(&name)
                .iter()
                .map(|l| l.as_ref().map(letter_item))
                .collect()
        }),
        What::Trader(name) => post
            .stations
            .get(name)
            .map_or_else(Vec::new, |s| s.slots.clone()),
        What::Name(..) | What::Catalogue { .. } => Vec::new(),
    };
    slots.resize(slot_count(what), None);
    slots
}

fn refresh(game: &mut Game, uuid: u128) {
    let Some((window, what)) = lock(&SESSIONS)
        .get(&uuid)
        .map(|s| (s.window, s.what.clone()))
    else {
        return;
    };
    let Some(mut post) = office(game.host) else {
        return;
    };
    let slots = contents(game, uuid, &what, &mut post);
    let items = slots
        .iter()
        .map(|s| s.as_ref().and_then(|s| engine_stack(game, s)))
        .collect();
    let _ = game.host.menu_set_items(uuid, window, items);
    let mut shown = Shown::default();
    match &what {
        What::Letter(slot) => {
            let Some(letter) = player_stack(game, uuid, *slot).2.map(|h| read_letter(&h)) else {
                return;
            };
            let to = letter.recipient.clone().unwrap_or(Address {
                trader: false,
                name: String::new(),
            });
            shown.kind = LETTER;
            shown.a = i32::from(to.trader);
            shown.b = i32::from(letter.processed);
            shown.text = format!("{}\n{}", to.name, letter.text);
        }
        What::Trader(name) => {
            shown.kind = ADDRESS;
            let trouble = post
                .stations
                .get(name)
                .and_then(Station::trouble)
                .unwrap_or("");
            shown.text = format!("{name}\n{trouble}");
        }
        What::Name(_, typed) => {
            shown.kind = ADDRESS;
            shown.text = typed.clone();
        }
        What::Catalogue { filter, page } => {
            let list = listed(&post, *filter);
            shown.kind = STATION;
            shown.a = if list.is_empty() {
                0
            } else {
                (*page % list.len()) as i32 + 1
            };
            shown.b = list.len() as i32;
            let mut lines = vec![["all", "online", "offline"][usize::from(*filter)].to_string()];
            if let Some((name, station)) = list.get(*page % list.len().max(1)) {
                let words = |s: &Held| format!("{}x {}", s.count, s.item_id);
                lines.push((*name).clone());
                lines.push(station.good().map(words).unwrap_or_default());
                lines.extend(station.offer().iter().map(words));
            }
            shown.text = lines.join("\n");
        }
        What::Mailbox => return,
    }
    show(game.host, uuid, shown);
}

fn listed(post: &PostOffice, filter: u8) -> Vec<(&String, &Station)> {
    let wanted = |s: &Station| match filter {
        0 => true,
        1 => s.trouble().is_none(),
        _ => s.trouble().is_some(),
    };
    post.stations
        .iter()
        .filter(|(_, s)| s.good().is_some() && wanted(s))
        .collect()
}

fn open(game: &mut Game, uuid: u128, menu_id: &str, title: &str, what: What) -> bool {
    let Some(player) = game.host.player(uuid) else {
        return false;
    };
    let Some(menu) = game
        .host
        .menu_keys()
        .into_iter()
        .find(|key| key.id(game.host) == menu_id)
    else {
        return false;
    };
    let opened = player.open_mod_menu(
        game.host,
        menu,
        Text::literal(title),
        Vec::new(),
        None,
        MenuReplace::CloseFirst,
    );
    let Ok(Some(window)) = opened else {
        return false;
    };
    lock(&SESSIONS).insert(
        uuid,
        Session {
            window,
            what,
            focus: RECIPIENT,
        },
    );
    refresh(game, uuid);
    true
}

fn trade(slot: &mut Option<Held>, cursor: &mut Option<Held>, right: bool, takes: bool, limit: u32) {
    let Some(mut carried) = cursor.take() else {
        if let Some(mut there) = slot.take() {
            let take = if right {
                there.count.div_ceil(2)
            } else {
                there.count
            };
            *cursor = Some(Held {
                count: take,
                ..there.clone()
            });
            there.count -= take;
            *slot = (there.count > 0).then_some(there);
        }
        return;
    };
    let same = slot.as_ref().is_none_or(|there| alike(there, &carried));
    if takes && same {
        let have = slot.as_ref().map_or(0, |there| there.count);
        let room = carried.max_stack_size.min(limit).saturating_sub(have);
        let put = if right { 1 } else { carried.count }.min(room);
        if put > 0 {
            *slot = Some(Held {
                count: have + put,
                ..carried.clone()
            });
            carried.count -= put;
        }
        *cursor = (carried.count > 0).then_some(carried);
    } else if takes && carried.count <= limit {
        *cursor = slot.replace(carried);
    } else {
        if let Some(there) = slot.as_ref().filter(|_| same)
            && carried.count + there.count <= carried.max_stack_size
        {
            carried.count += there.count;
            *slot = None;
        }
        *cursor = Some(carried);
    }
}

pub fn clicked(host: &mut dyn ServerHost, event: &MenuClickedEvent) {
    let (uuid, window) = (event.uuid, event.window);
    let Some(what) = lock(&SESSIONS)
        .get(&uuid)
        .filter(|s| s.window == window)
        .map(|s| s.what.clone())
    else {
        return;
    };
    let Some(menu) = host.menu(uuid, window) else {
        return;
    };
    let ours = [LETTER_MENU, MAILBOX, TRADER, NAME_MENU, CATALOGUE_MENU];
    if !menu
        .kind(host)
        .flatten()
        .is_some_and(|kind| ours.contains(&kind.as_str()))
    {
        return;
    }
    let (Ok(at), own) = (usize::try_from(event.slot), slot_count(&what)) else {
        return;
    };

    let (mode, right) = (event.mode, event.button == 1);
    if !matches!(mode, 0 | 1) || !matches!(event.button, 0 | 1) {
        return;
    }
    let cursor_place = menu.cursor();
    let Some(mut game) = Game::new(host).map(|g| g.with_player(uuid, None)) else {
        return;
    };
    let Some(mut post) = office(game.host) else {
        return;
    };
    let cursor_raw = cursor_place.stack(&mut *game.host);
    let mut cursor = cursor_raw.as_ref().map(|s| held(&game, s));
    let mut slots = contents(&mut game, uuid, &what, &mut post);
    let mut letter = match what {
        What::Letter(slot) => match player_stack(&mut game, uuid, slot).2 {
            Some(held) if held.item_id == LETTERS => Some(read_letter(&held)),
            _ => return,
        },
        _ => None,
    };
    let good = match &what {
        What::Trader(name) => post.stations.get(name).and_then(Station::good).cloned(),
        _ => None,
    };
    let accepts = |to: usize, held: &Held| match (&what, &letter) {
        (What::Letter(_), Some(letter)) => letter.accepts(to, &held.item_id),
        (What::Trader(_), _) => {
            Station::accepts(to, &held.item_id)
                && (!(30..40).contains(&to) || good.as_ref().is_some_and(|good| alike(good, held)))
        }
        _ => false,
    };
    let limit = |to: usize| match what {
        What::Letter(_) if to >= ATTACHMENTS => 1,
        _ => 99,
    };
    if at >= own {
        let index = at - own;
        let slot = if index < 27 {
            index as i32 + 9
        } else {
            index as i32 - 27
        };

        if matches!(what, What::Letter(open) if open == slot) || index >= 36 {
            return;
        }
        let (place, raw, mut there) = player_stack(&mut game, uuid, slot);
        if mode == 0 {
            trade(&mut there, &mut cursor, right, true, 99);
        } else if let Some(mut moving) = there.take() {
            let mut order: Vec<usize> = (0..own).collect();
            order.sort_by_key(|&to| stamp_value(&moving.item_id).is_some() != (limit(to) == 1));
            for to in order {
                if moving.count == 0 || !accepts(to, &moving) {
                    continue;
                }
                let mut carried = Some(moving.clone());
                if slots[to].as_ref().is_none_or(|h| alike(h, &moving)) {
                    trade(&mut slots[to], &mut carried, false, true, limit(to));
                    moving.count = carried.map_or(0, |c| c.count);
                }
            }
            there = (moving.count > 0).then_some(moving);
        }
        if !replace(&mut game, &place, raw, there.as_ref()) {
            return;
        }
    } else if mode == 0 {
        let takes = cursor.as_ref().is_some_and(|c| accepts(at, c));
        trade(&mut slots[at], &mut cursor, right, takes, limit(at));
    } else if let Some(taken) = slots[at].clone() {
        let Some(stack) = engine_stack(&game, &taken) else {
            return;
        };
        let Some(player) = game.host.player(uuid) else {
            return;
        };
        if player.give_stack(game.host, stack).is_err() {
            return;
        }
        slots[at] = None;
    }
    match &what {
        What::Letter(slot) => {
            if let Some(letter) = &mut letter {
                letter.slots = slots;
                save_letter(&mut game, uuid, *slot, letter);
            }
        }
        What::Mailbox => {
            if let Some(name) = name_of(game.host, uuid) {
                for (kept, now) in post.open_box(&name).iter_mut().zip(&slots) {
                    if now.is_none() {
                        *kept = None;
                    }
                }
                if !keep(game.host, &post) {
                    return;
                }
                alert(game.host, uuid);
            }
        }
        What::Trader(name) => {
            if let Some(station) = post.stations.get_mut(name) {
                station.slots = slots;
                if !keep(game.host, &post) {
                    return;
                }
            }
        }
        What::Name(..) | What::Catalogue { .. } => {}
    }
    let new = cursor.and_then(|c| engine_stack(&game, &c));
    let _ = game.host.transaction(|host, tx| {
        if let Some(old) = &cursor_raw
            && cursor_place.extract(host, tx, &ItemResource::of(old), old.count()) != old.count()
        {
            return Err(());
        }
        if let Some(new) = &new
            && cursor_place.insert(host, tx, &ItemResource::of(new), new.count()) != new.count()
        {
            return Err(());
        }
        Ok(())
    });
    refresh(&mut game, uuid);
}

fn save_letter(game: &mut Game, uuid: u128, slot: i32, letter: &mut Letter) {
    if !letter.processed {
        letter.sender = name_of(game.host, uuid).map(|name| Address {
            trader: false,
            name,
        });
    }
    letter.settle();
    let (place, raw, _) = player_stack(game, uuid, slot);
    replace(game, &place, raw, Some(&letter_item(letter)));
}

fn button(host: &mut dyn ServerHost, uuid: u128, id: i32) {
    let Some((what, focus)) = lock(&SESSIONS)
        .get(&uuid)
        .map(|s| (s.what.clone(), s.focus))
    else {
        return;
    };
    let Some(mut game) = Game::new(host).map(|g| g.with_player(uuid, None)) else {
        return;
    };
    let typed = u32::try_from(id)
        .ok()
        .and_then(char::from_u32)
        .filter(|c| !c.is_control());
    let edit = |text: &mut String, max: usize| {
        if id == BACKSPACE {
            text.pop();
        } else if let Some(c) = typed
            && text.chars().count() < max
        {
            text.push(c);
        }
    };
    let set = |focus: Option<i32>, what: Option<What>| {
        if let Some(session) = lock(&SESSIONS).get_mut(&uuid) {
            session.focus = focus.unwrap_or(session.focus);
            if let Some(what) = what {
                session.what = what;
            }
        }
    };
    match what {
        What::Letter(slot) => {
            if matches!(id, RECIPIENT | TEXT) {
                set(Some(id), None);
                return;
            }
            if id == ENTER {
                set(
                    Some(if focus == RECIPIENT { TEXT } else { RECIPIENT }),
                    None,
                );
                return;
            }
            let Some(held) = player_stack(&mut game, uuid, slot)
                .2
                .filter(|h| h.item_id == LETTERS)
            else {
                return;
            };
            let mut letter = read_letter(&held);
            if letter.processed {
                return;
            }
            let mut to = letter.recipient.take().unwrap_or(Address {
                trader: false,
                name: String::new(),
            });
            if id == CARRIER {
                to.trader = !to.trader;
            } else if focus == RECIPIENT {
                edit(&mut to.name, 16);
            } else {
                edit(&mut letter.text, TEXT_MAX);
            }
            letter.recipient = (to.trader || !to.name.is_empty()).then_some(to);
            save_letter(&mut game, uuid, slot, &mut letter);
        }
        What::Name(at, mut name) => {
            if id == ENTER {
                let Some((mut post, owner)) = office(game.host).zip(name_of(game.host, uuid))
                else {
                    return;
                };
                match post.register_station(&name, Station::new(owner, at)) {
                    Ok(()) if keep(game.host, &post) => {
                        open(&mut game, uuid, TRADER, "Trade Station", What::Trader(name));
                    }
                    Ok(()) => {}
                    Err(why) => tell(&mut game, why),
                }
                return;
            }
            edit(&mut name, 16);
            set(None, Some(What::Name(at, name)));
        }
        What::Catalogue {
            mut filter,
            mut page,
        } => {
            let Some(post) = office(game.host) else {
                return;
            };
            let list = listed(&post, filter);
            let len = list.len().max(1);
            match id {
                PREVIOUS => page = (page % len + len - 1) % len,
                NEXT => page = (page + 1) % len,
                FILTER => (filter, page) = ((filter + 1) % 3, 0),
                USE => {
                    let open = list.get(page % len).filter(|(_, s)| s.trouble().is_none());
                    let Some((name, _)) = open else {
                        return;
                    };
                    lock(&PICKED).insert(uuid, (*name).clone());
                    game.host.close_menu(uuid);
                    return;
                }
                _ => return,
            }
            set(None, Some(What::Catalogue { filter, page }));
        }
        What::Mailbox | What::Trader(_) => return,
    }
    refresh(&mut game, uuid);
}

static COUNTS: Mutex<BTreeMap<u128, (i32, i32)>> = Mutex::new(BTreeMap::new());

fn alert(host: &mut dyn ServerHost, uuid: u128) {
    let Some((post, name)) = office(host).zip(name_of(host, uuid)) else {
        return;
    };
    let held = post.boxes.get(&name.to_lowercase());
    let from = |trader: bool| {
        let letters = held.into_iter().flatten().flatten();
        letters
            .filter(|l| l.sender.as_ref().is_some_and(|s| s.trader) == trader)
            .count() as i32
    };
    let shown = Shown {
        kind: ALERT,
        a: from(false),
        b: from(true),
        text: String::new(),
    };
    let counts = (shown.a, shown.b);
    let before = lock(&COUNTS).insert(uuid, counts);
    if counts != (0, 0)
        && before != Some(counts)
        && let Some(game) = Game::new(&mut *host)
    {
        let mut game = game.with_player(uuid, None);
        if let Some(at) = game.feet() {
            game.play_sound("minecraft:entity.player.levelup", at, 1.0, 1.0);
        }
    }
    show(host, uuid, shown);
}

pub fn use_item_on_block(host: &HostSide, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    let HostSide::Client(host) = host else {
        return Flow::Continue;
    };
    let level = host.client_session().client_level();
    let state = level.and_then(|level| level.block_state(*host, event.click.pos));
    let ours = state.is_some_and(|state| [MAILBOX, TRADER].contains(&&*state.block().id(*host)));
    if event.phase != UsePhase::Block || !ours {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Success;
    Flow::Cancel
}

pub fn logged_in(host: &mut dyn ServerHost, uuid: u128) {
    let Some((mut post, name)) = office(host).zip(name_of(host, uuid)) else {
        return;
    };
    post.open_box(&name);
    keep(host, &post);
    lock(&COUNTS).remove(&uuid);
    alert(host, uuid);
}

struct LetterItem;

#[mod_api::horizon_part]
impl ItemPart for LetterItem {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let uuid = event.player;
        let slot = match event.hand {
            Hand::Main => host.player(uuid)?.selected_slot(host)? as i32,
            Hand::Off => 40,
        };
        let mut game = Game::new(host)?.with_player(uuid, None);
        let (place, raw, stack) = player_stack(&mut game, uuid, slot);
        let stack = stack.filter(|s| s.item_id == LETTERS)?;
        if stack.count > 1 {
            tell(&mut game, "Can only write one letter at a time.");
            return Some(InteractionResult::Success);
        }
        let mut letter = read_letter(&stack);
        let blank = letter == Letter::default();
        if !letter.processed
            && let Some(name) = lock(&PICKED).remove(&uuid)
        {
            letter.recipient = Some(Address { trader: true, name });
        }
        letter.open();
        if !blank || letter.recipient.is_some() {
            replace(&mut game, &place, raw, Some(&letter_item(&letter)));
        }
        open(&mut game, uuid, LETTER_MENU, "Letter", What::Letter(slot));
        Some(InteractionResult::Success)
    }
}

struct CatalogueItem;

#[mod_api::horizon_part]
impl ItemPart for CatalogueItem {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let uuid = event.player;
        let mut game = Game::new(host)?.with_player(uuid, None);
        let what = What::Catalogue { filter: 1, page: 0 };
        open(&mut game, uuid, CATALOGUE_MENU, "Catalogue", what);
        Some(InteractionResult::Success)
    }
}

fn turned(level: &dyn LevelHost, event: &StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
    let facing = facing_toward(event.context.yaw);
    let state = event
        .state
        .with(&level.block_states(), "facing", facing)
        .ok()?;
    Some(Some(state))
}

struct Mailbox;

#[mod_api::horizon_part]
impl BlockPart for Mailbox {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        turned(level, event)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let item = event.click.stack?;
        let uuid = event.click.player;
        let mut game = Game::new(host)?.with_player(uuid, Some(item));
        let stack = held(&game, item);
        if stack.item_id != LETTERS {
            return None;
        }
        let mut letter = read_letter(&stack);
        if !letter.processed && letter.sender.is_none() {
            letter.sender = name_of(game.host, uuid).map(|name| Address {
                trader: false,
                name,
            });
        }
        let mut post = office(game.host)?;
        match post.lodge(&letter) {
            Ok(()) => {
                if keep(game.host, &post) {
                    game.consume_held();
                    let to = letter.recipient.as_ref().filter(|r| !r.trader);
                    let online = to.and_then(|to| {
                        game.host.players().server_players().into_iter().find(|p| {
                            p.name(game.host)
                                .is_some_and(|n| n.eq_ignore_ascii_case(&to.name))
                        })
                    });
                    if let Some(player) = online {
                        let id = player.uuid();
                        alert(game.host, id);
                    }

                    alert(game.host, uuid);
                }
            }
            Err(refusal) => tell(&mut game, refusal.message()),
        }
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let uuid = event.click.player;
        let mut game = Game::new(host)?.with_player(uuid, None);
        if game.is_sneaking() {
            return Some(InteractionResult::Pass);
        }
        let name = name_of(game.host, uuid)?;
        let mut post = office(game.host)?;
        post.open_box(&name);
        keep(game.host, &post);
        open(&mut game, uuid, MAILBOX, "Mailbox", What::Mailbox);
        Some(InteractionResult::Success)
    }
}

pub fn block_changed(level: &dyn LevelHost, event: &BlockChangedByEvent<'_>) {
    if level.state_block(event.old) != Some(TRADER) || level.state_block(event.new) == Some(TRADER)
    {
        return;
    }
    let BlockPos { x, y, z } = event.pos;
    lock(&GONE).push(Gone {
        dimension: event.dimension.key().id().to_string(),
        pos: [x, y, z],
        moves: event
            .old_block_entity
            .as_ref()
            .map(moves)
            .unwrap_or_default(),
        drops: *event.cause != BlockChangeCause::Command,
    });
}

fn close(host: &mut dyn ServerHost, gone: Gone) {
    let Some(level) = host.level(&gone.dimension) else {
        return;
    };
    let at = (gone.dimension, gone.pos);
    let Some(mut post) = read_office(host) else {
        return;
    };
    let Some(name) = post.station_at(&at).map(str::to_string) else {
        return;
    };
    let Some(mut station) = post.stations.remove(&name) else {
        return;
    };
    if !keep(host, &post) || !gone.drops {
        return;
    }
    station.moved(&gone.moves);
    let mut game = Game::at(host, level);
    for held in station.slots.iter().flatten() {
        game.pop_resource(gone.pos, loose(held));
    }
}

struct Trader;

#[mod_api::horizon_part]
impl BlockPart for Trader {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        turned(level, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let uuid = event.click.player;
        let mut game = Game::new(host)?.with_player(uuid, None);
        if game.is_sneaking() {
            return Some(InteractionResult::Pass);
        }
        let at = (game.level.dimension_id().to_string(), event.click.pos);
        let post = office(game.host)?;
        match post.station_at(&at) {
            Some(name) => open(
                &mut game,
                uuid,
                TRADER,
                "Trade Station",
                What::Trader(name.to_string()),
            ),
            None => open(
                &mut game,
                uuid,
                NAME_MENU,
                "Trade Station",
                What::Name(at, String::new()),
            ),
        };
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Trader {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        if !event.entity.nbt.contains_key(&MOVES.into()) {
            return;
        }
        let Some(game) = Game::new(host) else {
            return;
        };
        let at = (game.level.dimension_id().to_string(), event.pos);
        fold(game.host, &at, &mut event.entity.nbt);
    }
}

struct Goods(BlockSide);

impl Goods {
    fn station(&self, host: &mut dyn ServerHost) -> Option<(Station, Vec<Move>)> {
        let BlockSide { level, pos, .. } = self.0;
        let at = (level.dimension_id().to_string(), pos);
        let mut station = lock(&OFFICE)
            .as_ref()?
            .stations
            .values()
            .find(|s| s.at == at)?
            .clone();
        let entity = host.block_entity(level, pos)?;
        let moves = moves(&entity.data(host)?);
        station.moved(&moves);
        Some((station, moves))
    }

    fn there(&self, host: &mut dyn ServerHost, index: usize) -> Option<Held> {
        self.station(host)?.0.slots.into_iter().nth(index)?
    }

    fn ours(&self, host: &mut dyn ServerHost, item: &ItemResource) -> Option<Held> {
        let stack = item.to_stack(1)?;
        Some(held(&Game::at(host, self.0.level), &stack))
    }

    fn record(&self, host: &mut dyn ServerHost, mut moves: Vec<Move>, next: Move) -> bool {
        let BlockSide { level, pos, .. } = self.0;
        moves.push(next);
        let Some(entity) = host.block_entity(level, pos) else {
            return false;
        };
        let (Some(mut nbt), Ok(text)) = (entity.data(host), ::serde_json::to_string(&moves)) else {
            return false;
        };
        nbt.insert(MOVES.into(), Tag::String(text.as_str().into()));
        let done = entity.replace_data(host, nbt).is_ok();
        if done {
            lock(&MOVED).push((level, pos));
        }
        done
    }
}

impl ResourceHandler<ItemResource> for Goods {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        self.station(host).map_or(0, |_| STATION_SLOTS)
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        let there = self.there(host, index)?;
        let stack = engine_stack(&Game::at(host, self.0.level), &there)?;
        Some(ItemResource::of(&stack))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        self.there(host, index).map_or(0, |there| there.count)
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> u32 {
        let (Some((station, _)), Some(item)) = (self.station(host), self.ours(host, resource))
        else {
            return 0;
        };
        if station.pipe_takes(index, &item) {
            item.max_stack_size
        } else {
            0
        }
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let (Some((station, moves)), Some(item)) = (self.station(host), self.ours(host, resource))
        else {
            return 0;
        };
        if !station.pipe_takes(index, &item) {
            return 0;
        }
        let room = match station.slots.get(index).and_then(Option::as_ref) {
            Some(there) if !alike(there, &item) => 0,
            there => item
                .max_stack_size
                .saturating_sub(there.map_or(0, |t| t.count)),
        };
        let count = amount.min(room);
        let next = Move {
            slot: index,
            stack: Held { count, ..item },
            out: false,
        };
        if count > 0 && self.record(host, moves, next) {
            count
        } else {
            0
        }
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let (Some((station, moves)), Some(item)) = (self.station(host), self.ours(host, resource))
        else {
            return 0;
        };
        let there = station.slots.get(index).and_then(Option::as_ref);
        let Some(there) = there.filter(|t| Station::pipe_gives(index) && alike(t, &item)) else {
            return 0;
        };
        let count = amount.min(there.count);
        let next = Move {
            slot: index,
            stack: Held {
                count,
                ..there.clone()
            },
            out: true,
        };
        if count > 0 && self.record(host, moves, next) {
            count
        } else {
            0
        }
    }
}

pub fn register_commands(commands: &mut Vec<Command>) {
    commands.push(Command::op("forustry mail virtualize <name:word>", 2));
    commands.push(Command::new("forustry mail trades"));
}

pub fn run_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) {
    let words: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["forustry", "mail", "virtualize"] => virtualize(host, event.command),
        ["forustry", "mail", "trades"] => trades(host),
        _ => return,
    }
    event.cancelled = true;
}

fn say(host: &mut dyn ServerHost, line: String, color: &str) {
    let mut style = TextStyle::default();
    style.color = Some(color.into());
    let _ = host
        .commands()
        .feedback(Text::literal(line).with_style(style));
}

fn virtualize(host: &mut dyn ServerHost, command: &CommandInvocation) {
    let Some(CommandArgumentValue::String(name)) = command.argument("name") else {
        return;
    };
    let Some(mut post) = office(host) else {
        return;
    };
    let Some(station) = post.stations.get_mut(name.as_str()) else {
        let line = format!("No trade station by the name of '{name}' was found.");
        say(host, line, "red");
        return;
    };
    station.virtualised = !station.virtualised;
    let now = station.virtualised;
    if keep(host, &post) {
        say(
            host,
            format!("Set virtualization for '{name}' to {now}."),
            "green",
        );
    }
}

fn trades(host: &mut dyn ServerHost) {
    let Some(post) = office(host) else {
        return;
    };
    for (name, station) in &post.stations {
        let words = |s: &Held| format!("{}x{}", s.count, s.item_id);
        let good = station.good().map_or_else(|| "[ ? ]".into(), words);
        let offer: Vec<String> = station.offer().iter().map(words).collect();
        let demand = if offer.is_empty() {
            "[ ? ]".into()
        } else {
            offer.join(", ")
        };
        let color = if station.trouble().is_none() {
            "green"
        } else {
            "red"
        };
        say(host, format!("{name:<12} | {good:<20} | {demand}"), color);
    }
}

struct Collector;

#[mod_api::horizon_part]
impl BlockPart for Collector {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        turned(level, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if game.is_sneaking() {
            return Some(InteractionResult::Pass);
        }
        let player = game.host.player(event.click.player)?;
        game.open_menu(event.click.pos, player);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Collector {
    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen_of(COLLECTOR))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let mut page = Page::new(
            event.draw,
            event.origin,
            sheet(COLLECTOR),
            layout(COLLECTOR).0,
        );
        page.text("Filter", [46.0, 23.0], LABEL);
    }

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
        if game.game_time() % 20 != 0 {
            return;
        }
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        let shelf: Vec<Option<Held>> = entity
            .items
            .iter()
            .map(|i| i.as_ref().map(|i| held(&game, i)))
            .collect();
        let filter = shelf
            .first()
            .and_then(Option::as_ref)
            .and_then(|f| stamp_value(&f.item_id));
        let Some(mut post) = office(game.host) else {
            return;
        };
        let Some(value) = post.take_stamp(filter) else {
            return;
        };

        let mut stamp = Held::new(format!("forustry:stamps_{value}n"), 1);
        let fits = |s: &Option<Held>| {
            s.as_ref()
                .is_none_or(|h| alike(h, &stamp) && h.count < h.max_stack_size)
        };
        let Some(to) = shelf.iter().skip(1).position(fits).map(|i| i + 1) else {
            return;
        };
        stamp.count += shelf[to].as_ref().map_or(0, |h| h.count);
        let (Some(slot), Some(made)) = (entity.items.get_mut(to), engine_stack(&game, &stamp))
        else {
            return;
        };
        *slot = Some(made);
        if keep(game.host, &post) {
            *event.entity = (*entity).clone();
        }
    }
}

struct CollectorSlots;

#[mod_api::horizon_part]
impl MenuPart for CollectorSlots {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if matches!(event.container, MenuContainer::Main) {
            event.may_place &= stamp_value(&event.stack.item().id(host).to_string()).is_some();
        }
    }
}

struct Screened(&'static str);

const UNSEEN: Option<[f32; 2]> = Some([8.0, 2000.0]);

fn grid(at: [f32; 2], across: usize, count: usize) -> impl Iterator<Item = Option<[f32; 2]>> {
    (0..count).map(move |i| {
        Some([
            at[0] + (i % across) as f32 * 18.0,
            at[1] + (i / across) as f32 * 18.0,
        ])
    })
}

fn layout(menu: &str) -> ([f32; 2], Vec<Option<[f32; 2]>>, [f32; 2]) {
    match menu {
        LETTER_MENU => {
            let mut slots: Vec<_> = grid([17.0, 98.0], 9, ATTACHMENTS).collect();
            slots.extend(
                grid([150.0, 14.0], 1, 4)
                    .enumerate()
                    .map(|(i, p)| p.map(|[x, y]| [x, y + i as f32])),
            );
            ([194.0, 227.0], slots, [17.0, 145.0])
        }
        MAILBOX => (
            [230.0, 227.0],
            grid([8.0, 8.0], 12, BOX_SLOTS).collect(),
            [35.0, 145.0],
        ),
        TRADER => {
            let mut slots = vec![Some([78.0, 109.0])];
            slots.extend(grid([69.0, 55.0], 2, 4));
            slots.extend(grid([15.0, 73.0], 2, 6));
            slots.extend(grid([15.0, 37.0], 2, 4));
            slots.extend(grid([123.0, 19.0], 5, 15));
            slots.extend(grid([123.0, 91.0], 5, 10));
            ([228.0, 220.0], slots, [33.0, 138.0])
        }
        COLLECTOR => {
            let mut slots = vec![Some([80.0, 19.0])];
            slots.extend(grid([8.0, 46.0], 9, 27));
            ([176.0, 193.0], slots, [8.0, 111.0])
        }
        NAME_MENU => ([176.0, 90.0], vec![UNSEEN], [8.0, 2000.0]),
        _ => ([194.0, 227.0], vec![UNSEEN], [17.0, 145.0]),
    }
}

fn screen_of(menu: &str) -> Screen {
    let ([width, height], slots, [inventory_x, inventory_y]) = layout(menu);
    Screen {
        width,
        height,
        slots,
        inventory_x,
        inventory_y,
        own_labels: true,
        ..Screen::default()
    }
}

fn buttons(menu: &str) -> &'static [([f32; 4], i32, &'static str)] {
    match menu {
        LETTER_MENU => &[
            ([18.0, 12.0, 26.0, 15.0], CARRIER, ""),
            ([46.0, 13.0, 93.0, 13.0], RECIPIENT, ""),
            ([17.0, 31.0, 122.0, 57.0], TEXT, ""),
        ],
        CATALOGUE_MENU => &[
            ([12.0, 110.0, 40.0, 20.0], PREVIOUS, "<"),
            ([56.0, 110.0, 40.0, 20.0], NEXT, ">"),
            ([100.0, 110.0, 40.0, 20.0], FILTER, "Filter"),
            ([144.0, 110.0, 40.0, 20.0], USE, "Use"),
        ],
        _ => &[],
    }
}

fn sheet(menu: &str) -> &'static str {
    match menu {
        MAILBOX => "forustry:gui/mailbox",
        TRADER => "forustry:gui/mailtrader2",
        COLLECTOR => "forustry:gui/philatelist",
        NAME_MENU => "forustry:gui/tradername",
        _ => "forustry:gui/letter",
    }
}

#[mod_api::horizon_part]
impl MenuPart for Screened {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(screen_of(self.0))
    }

    fn menu_screen_click(
        &self,
        _: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        let [x, y] = event.at;
        let inside = |[l, t, w, h]: [f32; 4]| (l..l + w).contains(&x) && (t..t + h).contains(&y);
        buttons(self.0).iter().find(|b| inside(b.0)).map(|b| b.1)
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        button(host, event.context.player, event.context.id);
    }

    fn menu_screen_draw(&self, _: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let view = lock(&VIEW).clone();
        let text = |kind: u8| {
            view[usize::from(kind)]
                .as_ref()
                .map(|s| s.text.clone())
                .unwrap_or_default()
        };
        let (size, _, _) = layout(self.0);
        let mut page = Page::new(event.draw, event.origin, sheet(self.0), size);
        for (place, _, label) in buttons(self.0).iter().filter(|b| !b.2.is_empty()) {
            page.button(*place, label);
        }
        match self.0 {
            LETTER_MENU => {
                let shown = text(LETTER);
                let (to, body) = shown.split_once('\n').unwrap_or_default();
                let trader = view[usize::from(LETTER)].as_ref().is_some_and(|s| s.a == 1);
                page.text(if trader { "Trade" } else { "To" }, [20.0, 16.0], LABEL);
                page.text(to, [49.0, 16.0], 0xFF_FFFF);
                let letters: Vec<char> = body.chars().collect();
                for (line, y) in letters
                    .chunks(20)
                    .zip((0..).map(|i| 34.0 + 10.0 * i as f32))
                {
                    page.text(&line.iter().collect::<String>(), [20.0, y], 0xFF_FFFF);
                }
            }
            TRADER => {
                let shown = text(ADDRESS);
                let (name, trouble) = shown.split_once('\n').unwrap_or_default();
                page.text(name, [19.0, 22.0], LABEL);
                page.text(trouble, [19.0, 8.0], 0xAA_0000);
            }
            NAME_MENU => {
                page.text("Station name, then Enter", [20.0, 20.0], LABEL);
                page.text(&text(ADDRESS), [20.0, 42.0], 0xFF_FFFF);
            }
            CATALOGUE_MENU => {
                let shown = view[usize::from(STATION)].clone().unwrap_or_default();
                page.text(&format!("{} / {}", shown.a, shown.b), [122.0, 12.0], LABEL);
                for (line, at) in shown.text.split('\n').zip(0..) {
                    page.text(line, [16.0, 12.0 + 12.0 * at as f32], LABEL);
                }
                if shown.b == 0 {
                    page.text("No trade station", [16.0, 36.0], LABEL);
                }
            }
            _ => {}
        }
    }
}

fn typing(host: &dyn ClientHost) -> bool {
    let kind = host.screen_menu().and_then(|m| m.kind(host).flatten());
    kind.is_some_and(|k| k == LETTER_MENU || k == NAME_MENU)
}

pub fn typed(host: &dyn ClientHost, c: char) -> bool {
    let ours = typing(host);
    if ours {
        lock(&TYPED).push(c as i32);
    }
    ours
}

pub fn key(host: &dyn ClientHost, key: &str) -> bool {
    if !typing(host) || key == "key.keyboard.escape" {
        return false;
    }
    match key {
        "key.keyboard.backspace" => lock(&TYPED).push(BACKSPACE),
        "key.keyboard.enter" | "key.keyboard.tab" => lock(&TYPED).push(ENTER),
        _ => {}
    }
    true
}

pub fn client_tick(host: &mut dyn ClientHost) {
    let typed = std::mem::take(&mut *lock(&TYPED));
    let Some(input) = INPUT.get() else {
        return;
    };
    for id in typed {
        let _ = input.send(
            host,
            &Shown {
                a: id,
                ..Shown::default()
            },
        );
    }
}

pub fn hud(draw: &mut dyn DrawContext) {
    let Some(shown) = lock(&VIEW)[usize::from(ALERT)]
        .clone()
        .filter(|s| s.a + s.b > 0)
    else {
        return;
    };
    let mut page = Page::new(draw, [0.0, 0.0], "forustry:gui/mailalert", [98.0, 17.0]);
    page.text(&shown.a.to_string(), [35.0, 5.0], 0xFF_FFFF);
    page.text(&shown.b.to_string(), [83.0, 5.0], 0xFF_FFFF);
}

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let sender =
        view.play_to_client_typed::<Shown>(PayloadId("forustry:mail".into()), |value, _| {
            let at = usize::from(value.kind);
            if let Some(slot) = lock(&VIEW).get_mut(at) {
                *slot = Some(Shown {
                    kind: value.kind,
                    a: value.a,
                    b: value.b,
                    text: value.text.clone(),
                });
            }
            Ok(())
        });
    let _ = SENDER.set(sender);
    let input =
        view.play_to_server_typed::<Shown>(PayloadId("forustry:mail_key".into()), |value, cx| {
            let player = cx.player().map_err(|error| format!("{error:?}"))?;
            let host = cx.server_host().map_err(|error| format!("{error:?}"))?;
            button(host, player.uuid(), value.a);
            Ok(())
        });
    let _ = INPUT.set(input);
    let letters = r.item_key(LETTERS);
    r.item_part(letters, LetterItem);
    let catalogue = r.item_key(CATALOGUE);
    r.item_part(catalogue, CatalogueItem);
    let box_key = r.block_key(MAILBOX);
    r.block_part(box_key, Mailbox);
    let station = r
        .block_entity_type("mail_trade_station")
        .blocks(&["mail_trade_station"])
        .build();
    if let Err(error) = r.block_entity_part(&station, Trader) {
        log::error!("{TRADER}: {error:?}");
    }
    r.block_entity_capability(&ITEMS, &station, |host, at| {
        read_office(host)?;
        Some(Box::new(Goods(at)) as Box<dyn ResourceHandler<ItemResource>>)
    });
    let collector = r.block_key(COLLECTOR);
    let entity = r
        .block_entity_type("mail_stamp_collector")
        .blocks(&["mail_stamp_collector"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Collector) {
        log::error!("{COLLECTOR}: {error:?}");
    }
    r.block_container(
        &collector,
        ModContainer {
            slots: 28,
            menu: Some(COLLECTOR.into()),
            inputs: vec![],
            outputs: (1..28).collect(),
            faces: std::array::from_fn(|_| (1..28).collect()),
        },
    );
    r.menu_part(COLLECTOR, CollectorSlots);
    for menu in [LETTER_MENU, MAILBOX, TRADER, NAME_MENU, CATALOGUE_MENU] {
        r.menu_part(menu, Screened(menu));
    }
}
