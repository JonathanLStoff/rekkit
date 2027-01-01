use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use mod_api::*;
use rekkit_hooks::Game;
use tf::lexicon::{self, ListMode, Screen as Kind};

use super::lexicon_screen::{self, LIST_ROWS, View};

const MOD: &str = "thermal_foundation";
const ITEM: &str = "thermal_foundation:lexicon";
const STATE: &str = "Empowered";
const KEY: &str = "empower";
const KEPT: &str = "PlayerPersisted";
const PREFERENCES: &str = "thermal_foundation:lexicon";
const INPUT: usize = 0;
const OUTPUT: usize = 1;
const SLOTS: usize = 2;

const PREVIOUS: i32 = 0;
const NEXT: i32 = 1;
const STUDY_SET: i32 = 2;
const STUDY_CLEAR: i32 = 3;
const NAME_PREVIOUS: i32 = 2;
const NAME_NEXT: i32 = 3;
const TRANSMUTE: i32 = 4;
const ROW: i32 = 4;
const JUMP: i32 = 100;

#[derive(PayloadCodec)]
struct Press {
    action: VarInt,
}

#[derive(Clone)]
struct Open {
    window: i32,
    kind: Kind,
    name: String,
    stack: usize,
    top: usize,
    input: Option<String>,
}

static PRESS: OnceLock<ToServer<Press>> = OnceLock::new();
static PRESSED: Mutex<Vec<u128>> = Mutex::new(Vec::new());
static OPEN: Mutex<BTreeMap<u128, Open>> = Mutex::new(BTreeMap::new());
static STAMPS: Mutex<BTreeMap<u128, u64>> = Mutex::new(BTreeMap::new());

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(ITEM);
    r.item_container(&item, |_: &dyn Host| Some(SLOTS as u32));
    r.item_part(item, Lexicon);
    for kind in [Kind::Study, Kind::Transmute] {
        r.menu_part(menu_id(kind), LexiconMenu(kind));
    }
    r.register_key_mapping(
        KeyRegistration::new(KEY, "key.keyboard.v")
            .label("Empower/Quell Item")
            .category("key.categories.thermal_foundation"),
    );
    let press = r
        .payload_handlers()
        .registrar("1")
        .play_to_server_typed::<Press>(
            PayloadId("thermal_foundation:empower".into()),
            |_, context| {
                let player = context.player().map_err(|error| format!("{error:?}"))?;
                let mut pressed = lock(&PRESSED);
                if !pressed.contains(&player.uuid()) {
                    pressed.push(player.uuid());
                }
                Ok(())
            },
        );
    let _ = PRESS.set(press);
}

const fn menu_id(kind: Kind) -> &'static str {
    match kind {
        Kind::Study => "thermal_foundation:lexicon_study",
        Kind::Transmute => "thermal_foundation:lexicon_transmute",
    }
}

pub fn keys(host: &mut dyn ClientHost) {
    if host.consume_click(MOD, KEY)
        && let Some(press) = PRESS.get()
    {
        let _ = press.send(host, &Press { action: VarInt(0) });
    }
}

pub fn stopped() {
    lock(&PRESSED).clear();
    lock(&OPEN).clear();
    lock(&STAMPS).clear();
}

fn is_empowered(stack: &ItemStack) -> bool {
    let patch = stack.components().map(|components| components.as_nbt());
    let Some(Tag::Compound(data)) =
        patch.and_then(|patch| patch.get(&"minecraft:custom_data".into()))
    else {
        return false;
    };
    matches!(data.get(&STATE.into()), Some(Tag::Byte(state)) if *state != 0)
}

fn empower(stack: &mut ItemStack, on: bool) -> bool {
    let patch = stack.components().map(|components| components.as_nbt());
    let mut data = match patch.and_then(|patch| patch.get(&"minecraft:custom_data".into())) {
        Some(Tag::Compound(data)) => data.clone(),
        _ => Compound::default(),
    };
    data.insert(STATE.into(), Tag::Byte(i8::from(on)));
    let mut patch = Compound::default();
    patch.insert("minecraft:custom_data".into(), Tag::Compound(data));
    patch.insert(
        "minecraft:enchantment_glint_override".into(),
        Tag::Byte(i8::from(on)),
    );
    stack.apply_components(&patch).is_ok()
}

struct Lexicon;

#[mod_api::horizon_part]
impl ItemPart for Lexicon {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let kind = Kind::for_empowered(is_empowered(event.stack));
        let names = names(host);
        let first = names.first()?.clone();
        let start = Open {
            window: 0,
            kind,
            name: if kind == Kind::Study {
                first
            } else {
                String::new()
            },
            stack: 0,
            top: 0,
            input: None,
        };
        let start = chosen(host, event.player, start);
        show(host, event.player, start, MenuReplace::CloseFirst);
        Some(InteractionResult::Success)
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let on = is_empowered(event.stack);
        let state = if on {
            "Empowered: turns ores you pick up into the kind you prefer."
        } else {
            "Study ores and choose the kind you prefer."
        };
        let press = if on {
            "Press V to quell it."
        } else {
            "Press V to empower it."
        };
        for line in [state, press] {
            event.lines.push((Text::literal(line), 0xFFAA_AAAA));
        }
    }
}

fn tag_items(host: &dyn Host, name: &str) -> Vec<ItemKey> {
    let tags = host.tags();
    Identifier::parse(name)
        .ok()
        .and_then(|id| tags.key(&id))
        .and_then(|tag| tags.items(tag))
        .unwrap_or_default()
}

fn names(host: &dyn Host) -> Vec<String> {
    let all = host.tags().item_tag_names().unwrap_or_default();
    all.into_iter()
        .map(|name| name.to_string())
        .filter(|name| lexicon::default_listed(name, ListMode::Whitelist))
        .filter(|name| !tag_items(host, name).is_empty())
        .collect()
}

fn names_of(host: &dyn Host, item: ItemKey) -> Vec<String> {
    let tags = host.tags();
    let mut found: Vec<String> = tags
        .item_tags(item)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|tag| tags.name(tag))
        .map(|name| name.to_string())
        .filter(|name| lexicon::default_listed(name, ListMode::Whitelist))
        .collect();
    found.sort();
    found
}

fn preferences(host: &dyn ServerHost, player: PlayerRef) -> Compound {
    let data = player.persistent_data(host);
    match data.as_ref().and_then(|data| data.get(&KEPT.into())) {
        Some(Tag::Compound(kept)) => match kept.get(&PREFERENCES.into()) {
            Some(Tag::Compound(own)) => own.clone(),
            _ => Compound::default(),
        },
        _ => Compound::default(),
    }
}

fn preferred(host: &dyn ServerHost, uuid: u128, name: &str) -> Option<String> {
    let own = preferences(host, host.player(uuid)?);
    match own.get(&name.into()) {
        Some(Tag::String(item)) => item.to_string().ok(),
        _ => None,
    }
}

fn prefer(host: &mut dyn ServerHost, uuid: u128, name: &str, item: Option<&str>) {
    let Some(player) = host.player(uuid) else {
        return;
    };
    let mut own = preferences(host, player);
    match item {
        Some(item) => {
            own.insert(name.into(), Tag::String(item.into()));
        }
        None => {
            own.remove(&name.into());
        }
    }
    let Some(mut data) = player.persistent_data(host) else {
        return;
    };
    let mut kept = match data.get(&KEPT.into()) {
        Some(Tag::Compound(kept)) => kept.clone(),
        _ => Compound::default(),
    };
    kept.insert(PREFERENCES.into(), Tag::Compound(own));
    data.insert(KEPT.into(), Tag::Compound(kept));
    if let Err(error) = player.set_persistent_data(host, data) {
        log::error!("a lexicon preference was not saved: {error:?}");
    }
}

fn chosen(host: &dyn ServerHost, uuid: u128, mut open: Open) -> Open {
    let wanted = preferred(host, uuid, &open.name);
    let items: Vec<String> = tag_items(host, &open.name)
        .iter()
        .map(|item| item.id(host).to_string())
        .collect();
    let names: Vec<&str> = items.iter().map(String::as_str).collect();
    let stored = wanted.as_deref();
    let picked = lexicon::resolve_stack(
        stored,
        stored.is_some_and(|stored| names.contains(&stored)),
        &names,
    );
    open.stack = picked
        .and_then(|picked| names.iter().position(|name| *name == picked))
        .unwrap_or(0);
    open
}

fn inside(
    host: &mut dyn ServerHost,
    uuid: u128,
) -> Option<Capability<dyn ResourceHandler<ItemResource>>> {
    let slot = host.player(uuid)?.selected_slot(&*host)?;
    let place = ItemPlace::PlayerSlot {
        player: uuid,
        slot: i32::try_from(slot).ok()?,
    };
    if place.stack(&mut *host)?.item().id(host) != ITEM {
        return None;
    }
    place.capability(host, &ITEM_ITEMS)
}

fn held(
    host: &mut dyn ServerHost,
    inside: &Capability<dyn ResourceHandler<ItemResource>>,
    at: usize,
) -> Option<ItemStack> {
    let count = inside.amount(host, at);
    let resource = inside.resource(host, at)?;
    (count > 0).then(|| resource.to_stack(count)).flatten()
}

fn view(host: &mut dyn ServerHost, uuid: u128, open: &Open) -> View {
    let stacks = tag_items(host, &open.name);
    let target = stacks
        .get(open.stack)
        .map(|item| item.id(host).to_string())
        .unwrap_or_default();
    let mut view = View {
        cycle: lexicon::can_cycle(stacks.len()),
        name: open.name.clone(),
        target,
        ..View::default()
    };
    match open.kind {
        Kind::Study => {
            let names = names(host);
            view.preferred = preferred(host, uuid, &open.name).is_some();
            view.top = open.top;
            view.total = names.len();
            view.rows = names.into_iter().skip(open.top).take(LIST_ROWS).collect();
        }
        Kind::Transmute => {
            if let Some(inside) = inside(host, uuid) {
                let input = held(host, &inside, INPUT);
                let output = held(host, &inside, OUTPUT);
                view.names = input
                    .as_ref()
                    .is_some_and(|input| lexicon::can_cycle(names_of(host, input.item()).len()));
                view.ready = ready(host, open, input.as_ref(), output.as_ref());
            }
        }
    }
    view
}

fn target(host: &dyn Host, open: &Open) -> Option<ItemKey> {
    tag_items(host, &open.name).get(open.stack).copied()
}

fn ready(
    host: &dyn Host,
    open: &Open,
    input: Option<&ItemStack>,
    output: Option<&ItemStack>,
) -> bool {
    let Some(target) = target(host, open) else {
        return false;
    };
    let id = |stack: &ItemStack| stack.item().id(host).to_string();
    let shares = input.is_some_and(|input| names_of(host, input.item()).contains(&open.name));
    let there = output.map(|output| (id(output), output.count()));
    lexicon::can_transmute(
        input.map(id).as_deref(),
        Some(&target.id(host).to_string()),
        shares,
        there.as_ref().map(|(item, count)| (item.as_str(), *count)),
        most(host, target),
    )
}

fn most(host: &dyn Host, item: ItemKey) -> u32 {
    host.max_stack_size(item).unwrap_or(64)
}

fn show(host: &mut dyn ServerHost, uuid: u128, mut open: Open, replace: MenuReplace) {
    lock(&OPEN).remove(&uuid);
    let data = view(host, uuid, &open).to_bytes();
    let Some(player) = host.player(uuid) else {
        return;
    };
    let wanted = menu_id(open.kind);
    let Some(menu) = host
        .menu_keys()
        .into_iter()
        .find(|key| key.id(host) == wanted)
    else {
        log::error!("{wanted} is not a known menu");
        return;
    };
    let title = Text::translate("item.thermal_foundation.lexicon", Vec::new());
    let window = match player.open_mod_menu(host, menu, title, data, None, replace) {
        Ok(Some(window)) => window,
        Ok(None) => return,
        Err(error) => {
            log::error!("{wanted} did not open: {error:?}");
            return;
        }
    };
    if open.kind == Kind::Transmute {
        let places = (0..SLOTS)
            .map(|slot| MenuSlotPlace::HeldItem {
                hand: Hand::Main,
                slot,
            })
            .collect();
        if let Err(error) = player.back_mod_menu_slots(host, window, places) {
            log::error!("{wanted} did not open: {error:?}");
            host.close_menu(uuid);
            return;
        }
    }
    open.window = window;
    lock(&OPEN).insert(uuid, open);
}

struct LexiconMenu(Kind);

#[mod_api::horizon_part]
impl MenuPart for LexiconMenu {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        event.may_place &= self.0 == Kind::Transmute
            && event.slot == INPUT
            && !names_of(host, event.stack.item()).is_empty();
    }

    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(lexicon_screen::layout(self.0))
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let view = View::from_bytes(&host.screen_extra_data().unwrap_or_default());
        lexicon_screen::draw(host, event.draw, event.origin, self.0, &view);
    }

    fn menu_screen_click(
        &self,
        _: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        let [x, y] = event.at;
        lexicon_screen::button(self.0, [x, y])
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let uuid = event.context.player;
        let Some(open) = lock(&OPEN).get(&uuid).cloned() else {
            return;
        };
        if open.kind != self.0 {
            return;
        }
        let next = match self.0 {
            Kind::Study => study(host, uuid, open, event.context.id),
            Kind::Transmute => transmute(host, uuid, open, event.context.id),
        };
        if let Some(next) = next {
            show(host, uuid, next, MenuReplace::InPlace);
        }
    }
}

fn study(host: &mut dyn ServerHost, uuid: u128, mut open: Open, id: i32) -> Option<Open> {
    let stacks = tag_items(host, &open.name).len();
    match id {
        PREVIOUS | NEXT => open.stack = lexicon::cycle(open.stack, stacks, id == NEXT),
        STUDY_SET => {
            let item = target(host, &open)?.id(host).to_string();
            prefer(host, uuid, &open.name, Some(&item));
        }
        STUDY_CLEAR => prefer(host, uuid, &open.name, None),
        JUMP.. => {
            let last = names(host).len().saturating_sub(LIST_ROWS);
            open.top = usize::try_from(id - JUMP).ok()?.min(100) * last / 100;
        }
        ROW.. => {
            let row = usize::try_from(id - ROW)
                .ok()
                .filter(|row| *row < LIST_ROWS)?;
            open.name = names(host).into_iter().nth(open.top + row)?;
            open = chosen(host, uuid, open);
        }
        _ => return None,
    }
    Some(open)
}

fn transmute(host: &mut dyn ServerHost, uuid: u128, mut open: Open, id: i32) -> Option<Open> {
    let inside = inside(host, uuid)?;
    let input = held(host, &inside, INPUT)?;
    match id {
        PREVIOUS | NEXT => {
            let stacks = tag_items(host, &open.name).len();
            open.stack = lexicon::cycle(open.stack, stacks, id == NEXT);
        }
        NAME_PREVIOUS | NAME_NEXT => {
            let names = names_of(host, input.item());
            let at = names.iter().position(|name| *name == open.name)?;
            open.name = names[lexicon::cycle(at, names.len(), id == NAME_NEXT)].clone();
            open.stack = lexicon::clamp_index(open.stack, tag_items(host, &open.name).len());
        }
        TRANSMUTE => {
            let output = held(host, &inside, OUTPUT);
            if !ready(host, &open, Some(&input), output.as_ref()) {
                return None;
            }
            let wanted = target(host, &open)?;
            let there = output.as_ref().map_or(0, ItemStack::count);
            let (left, _) = lexicon::transmute_counts(input.count(), there, most(host, wanted));
            let moved = input.count() - left;
            let made = ItemResource::of(&ItemStack::new(wanted, moved)?);
            let done: Result<(), ()> = host.transaction(|host, tx| {
                let taken = inside.extract(host, tx, INPUT, &ItemResource::of(&input), moved);
                let put = inside.insert(host, tx, OUTPUT, &made, moved);
                if taken == moved && put == moved {
                    Ok(())
                } else {
                    Err(())
                }
            });
            if done.is_err() {
                log::error!("the lexicon could not turn {moved} items");
            }
        }
        _ => return None,
    }
    Some(open)
}

pub fn closed(host: &mut dyn ServerHost, uuid: u128, window: i32) {
    let open = {
        let mut all = lock(&OPEN);
        match all.get(&uuid) {
            Some(open) if open.window == window => all.remove(&uuid),
            _ => None,
        }
    };
    if open.is_none_or(|open| open.kind != Kind::Transmute) {
        return;
    }
    let Some(inside) = inside(host, uuid) else {
        return;
    };
    for slot in [INPUT, OUTPUT] {
        let Some(stack) = held(host, &inside, slot) else {
            continue;
        };
        let count = stack.count();
        let taken: Result<(), ()> = host.transaction(|host, tx| {
            let taken = inside.extract(host, tx, slot, &ItemResource::of(&stack), count);
            if taken == count { Ok(()) } else { Err(()) }
        });
        if taken.is_ok()
            && let Some(mut game) = Game::new(host).map(|game| game.with_player(uuid, None))
        {
            let back = game.stack(&stack);
            game.give(&back);
        }
    }
}

pub fn player_tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let pressed = {
        let mut all = lock(&PRESSED);
        let before = all.len();
        all.retain(|other| *other != uuid);
        all.len() != before
    };
    if pressed {
        toggle(host, player);
    }
    let selected = player.selected_slot(&*host).unwrap_or(0) as i32;
    let empowered = [selected, 40].into_iter().any(|slot| {
        let place = ItemPlace::PlayerSlot { player: uuid, slot };
        place
            .stack(&mut *host)
            .is_some_and(|stack| stack.item().id(host) == ITEM && is_empowered(&stack))
    });
    if empowered && let Some(now) = now(host) {
        lock(&STAMPS).insert(uuid, now);
    }
    follow_input(host, uuid);
}

fn now(host: &mut dyn ServerHost) -> Option<u64> {
    u64::try_from(Game::new(host)?.game_time()).ok()
}

fn toggle(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let Some(slot) = player.selected_slot(&*host) else {
        return;
    };
    let Some(mut game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
        return;
    };
    let Some(stack) = game.slot(slot).filter(|stack| stack.item == ITEM) else {
        return;
    };
    let Some(mut lexicon) = game.engine(&stack) else {
        return;
    };
    let on = !is_empowered(&lexicon);
    if !empower(&mut lexicon, on) {
        return;
    }
    let changed = game.stack(&lexicon);
    game.set_slot(slot, Some(&changed));
    if let Some(at) = game.feet() {
        let (sound, volume, pitch) = lexicon::empower_sound(on);
        game.play_sound(sound, at, volume, pitch);
    }
}

fn follow_input(host: &mut dyn ServerHost, uuid: u128) {
    let Some(mut open) = lock(&OPEN).get(&uuid).cloned() else {
        return;
    };
    if open.kind != Kind::Transmute {
        return;
    }
    let input = inside(host, uuid).and_then(|inside| held(host, &inside, INPUT));
    let id = input
        .as_ref()
        .map(|input| input.item().id(host).to_string());
    if id == open.input {
        return;
    }
    open.name = input
        .and_then(|input| names_of(host, input.item()).into_iter().next())
        .unwrap_or_default();
    open.input = id;
    let open = chosen(host, uuid, open);
    show(host, uuid, open, MenuReplace::InPlace);
}

pub fn picked_up(host: &mut dyn ServerHost, event: &mut ItemPickedUpEvent<'_>) {
    let Some(stamp) = lock(&STAMPS).get(&event.player).copied() else {
        return;
    };
    if event.item.pickup_delay(host) != Some(0) {
        return;
    }
    let Some(lying) = event.item.stack(host) else {
        return;
    };
    let Some(name) = names_of(host, lying.item()).into_iter().next() else {
        return;
    };
    if !now(host).is_some_and(|now| lexicon::pickup_converts(true, now, stamp)) {
        return;
    }
    let open = Open {
        window: 0,
        kind: Kind::Study,
        name,
        stack: 0,
        top: 0,
        input: None,
    };
    let open = chosen(host, event.player, open);
    let wanted = target(host, &open).filter(|wanted| *wanted != lying.item());
    if let Some(stack) = wanted.and_then(|wanted| ItemStack::new(wanted, lying.count()))
        && let Err(error) = event.item.set_stack(host, stack)
    {
        log::error!("a picked up item was not turned: {error:?}");
    }
}
