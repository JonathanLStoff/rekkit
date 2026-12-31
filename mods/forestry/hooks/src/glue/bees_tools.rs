//! The imprinter (`ItemInventoryImprinter`) and the habitat locator (`ItemInventoryHabitatLocator`):
//! screens of a few slots held in the item. The locator's needle is a lodestone compass's.

use super::bees::{bee_item, bee_of};
use fo::bees::locator::{HABITATS, Realm, Search, targets};
use fo::bees::{Bee, Caste, SPECIES};
use fo::genetics::climate::{self, Humidity, Temperature};
use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Game, component_text, game};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// The bee put in, where it goes, and the locator's honey.
const INPUT: usize = 0;
const OUTPUT: usize = 1;
const HONEY: usize = 2;
const INK: u32 = 0x40_4040;
const GREY: u32 = 0xFFAA_AAAA;
const TRACKER: &str = "minecraft:lodestone_tracker";
/// Sampling this far apart in height looks at one height only.
const ONE_HEIGHT: i32 = 1 << 14;

#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Imprinter,
    Locator,
}

impl Tool {
    fn id(self) -> &'static str {
        match self {
            Self::Imprinter => "forestry:imprinter",
            Self::Locator => "forestry:habitat_locator",
        }
    }

    fn slots(self) -> usize {
        match self {
            Self::Imprinter => 2,
            Self::Locator => 3,
        }
    }

    fn size(self) -> [f32; 2] {
        match self {
            Self::Imprinter => [176.0, 185.0],
            Self::Locator => [176.0, 184.0],
        }
    }
}

struct Open {
    window: i32,
    hand: Hand,
    /// The imprinter's two species.
    picks: [u8; 2],
    /// Where the player opened it.
    at: [i32; 3],
    realm: Realm,
}

/// The screen each player last opened, and the search each player's locators are at.
static OPEN: Mutex<BTreeMap<u128, Open>> = Mutex::new(BTreeMap::new());
static SEARCHES: Mutex<BTreeMap<u128, Search>> = Mutex::new(BTreeMap::new());

pub fn register(r: &mut dyn Registrar) {
    for tool in [Tool::Imprinter, Tool::Locator] {
        let key = r.item_key(tool.id());
        r.item_container(&key, move |_: &dyn Host| Some(tool.slots() as u32));
        r.item_part(key, tool);
        r.menu_part(tool.id(), tool);
    }
}

fn is_open(host: &dyn ServerHost, player: u128, window: i32, tool: Tool) -> bool {
    let menu = host.menu(player, window);
    menu.and_then(|menu| menu.kind(host).flatten())
        .is_some_and(|kind| kind == tool.id())
}

/// The biome where an entity stands, and its block.
fn stands(game: &Game, player: u128) -> Option<([i32; 3], String)> {
    let at = game.host.player(player)?.entity().position(&*game.host)?;
    let at = at.map(|along| along.floor() as i32);
    let biome = game.level.biome_at(&*game.host, at);
    Some((at, biome.unwrap_or_default()))
}

fn open(
    host: &mut dyn ServerHost,
    player: u128,
    tool: Tool,
    hand: Hand,
    picks: [u8; 2],
    replace: MenuReplace,
) -> Option<()> {
    let id = tool.id();
    let (at, biome) = stands(&Game::new(host)?.with_player(player, None), player)?;
    let realm = Realm::of(&biome);
    let data = match tool {
        Tool::Imprinter => picks.to_vec(),
        Tool::Locator => {
            let searches = SEARCHES.lock().ok()?;
            let lit = searches
                .get(&player)
                .map_or(0, |search| lights(&search.targets));
            let [low, high] = lit.to_le_bytes();
            vec![realm as u8, low, high]
        }
    };
    let found = host.player(player)?;
    let menu = host
        .menu_keys()
        .into_iter()
        .find(|key| key.id(host) == id)?;
    let title = Text::translate(format!("item.{}", id.replace(':', ".")), Vec::new());
    let window = found.open_mod_menu(host, menu, title, data, None, replace);
    let window = window.ok().flatten()?;
    let places = (0..tool.slots()).map(|slot| MenuSlotPlace::HeldItem { hand, slot });
    if let Err(error) = found.back_mod_menu_slots(host, window, places.collect()) {
        log::error!("{id} did not open: {error:?}");
        host.close_menu(player);
        return None;
    }
    let now = Open {
        window,
        hand,
        picks,
        at,
        realm,
    };
    OPEN.lock().ok()?.insert(player, now);
    Some(())
}

fn bee_in(host: &dyn Host, stack: &ItemStack) -> Option<(Caste, Bee)> {
    let mut held = Held::new(stack.item().id(host).to_string(), stack.count());
    held.extra = stack
        .components()
        .and_then(|c| component_text::write(c.as_nbt()));
    bee_of(&held)
}

/// The imprinter: the whole stack moves on as unanalysed bees of the picked species.
fn imprint(host: &dyn Host, event: &mut MenuSlotChangedEvent<'_>) -> Option<()> {
    let slot = |at| event.context.slot(MenuContainer::Main, at);
    if slot(OUTPUT).is_some() {
        return None;
    }
    let stack = slot(INPUT)?;
    let (caste, _) = bee_in(host, stack)?;
    let picks = OPEN.lock().ok()?.get(&event.context.player?)?.picks;
    let [primary, secondary] = picks.map(picked);
    let mut made = bee_item(caste, &Bee::cross(primary.uid, secondary.uid));
    made.count = stack.count();
    let made = game::build(stack.item(), &super::loose(&made))?;
    event.writes.push(MenuSlotWrite::new(INPUT, None));
    event.writes.push(MenuSlotWrite::new(OUTPUT, Some(made)));
    Some(())
}

fn picked(pick: u8) -> &'static fo::bees::Species {
    &SPECIES[usize::from(pick) % SPECIES.len()]
}

/// The locator: one honey starts the search for the bee, which moves on; the bee already there
/// starts it again until a biome is found.
fn locate(host: &dyn Host, event: &mut MenuSlotChangedEvent<'_>) -> Option<()> {
    let slot = |at| event.context.slot(MenuContainer::Main, at);
    let player = event.context.player?;
    let mut searches = SEARCHES.lock().ok()?;
    let mut writes = Vec::new();
    let bee = if let Some(stack) = slot(OUTPUT) {
        if searches.get(&player).is_some_and(|s| s.found.is_some()) {
            return None;
        }
        bee_in(host, stack)?.1
    } else {
        let stack = slot(INPUT)?;
        let mut honey = slot(HONEY)?.clone();
        let bee = bee_in(host, stack)?.1;
        let left = honey.count().checked_sub(1).filter(|left| *left > 0);
        let honey = left.and_then(|left| honey.set_count(left).ok().map(|()| honey));
        writes.push(MenuSlotWrite::new(HONEY, honey));
        writes.push(MenuSlotWrite::new(INPUT, None));
        writes.push(MenuSlotWrite::new(OUTPUT, Some(stack.clone())));
        bee
    };
    let opened = OPEN.lock().ok()?;
    let opened = opened.get(&player)?;
    let search = Search::new(targets(&bee, opened.realm), opened.at);
    searches.insert(player, search);
    event.writes.extend(writes);
    Some(())
}

/// The habitats of these biomes, a bit each.
fn lights(biomes: &[&str]) -> u16 {
    let lit = |(_, own): &(&str, &[&str])| own.iter().any(|name| biomes.contains(name));
    (0..HABITATS.len())
        .filter(|&at| lit(&HABITATS[at]))
        .fold(0, |all, at| all | 1 << at)
}

/// `HabitatLocatorLogic.onUpdate`: a step of the search, then (once a second) where the needle
/// points: nowhere, so that it spins, while nothing is found or once the player is there.
fn seek(game: &mut Game, player: u128, slot: i32, stack: &ItemStack) -> Option<()> {
    let second = game.game_time() % 20 == 0;
    let mut searches = SEARCHES.lock().ok()?;
    let mut target = None;
    if let Some(search) = searches.get_mut(&player) {
        if search.found.is_none()
            && (second || !search.slow())
            && let Some((biome, radius, step)) = search.ask()
        {
            let biome = format!("minecraft:{biome}");
            let area = BiomeSearch::new(search.center, radius, step, ONE_HEIGHT);
            let level = game.level;
            let at = level.find_closest_biome(&*game.host, &biome, area);
            let (here, _) = stands(game, player)?;
            search.answer(at.map(|result| result.position), here);
        }
        if second {
            let (_, biome) = stands(game, player)?;
            let there = biome.strip_prefix("minecraft:").unwrap_or(&biome);
            target = search.found.filter(|_| !search.targets.contains(&there));
        }
    }
    if !second {
        return None;
    }
    drop(searches);
    let had = stack
        .components()
        .and_then(|all| all.as_nbt().get(&TRACKER.into()).cloned());
    let tag = target.and_then(|pos| {
        let dimension = game.level.dimension().id(&*game.host)?.to_string();
        let mut place = Compound::default();
        place.insert("dimension".into(), Tag::String(dimension.as_str().into()));
        place.insert("pos".into(), Tag::IntArray(pos.to_vec()));
        let mut tracker = Compound::default();
        tracker.insert("target".into(), Tag::Compound(place));
        tracker.insert("tracked".into(), Tag::Byte(0));
        Some(Tag::Compound(tracker))
    });
    if had == tag {
        return None;
    }
    let mut all = stack
        .components()
        .map(|all| all.as_nbt().clone())
        .unwrap_or_default();
    all.remove(&TRACKER.into());
    if let Some(tag) = tag {
        all.insert(TRACKER.into(), tag);
    }
    let mut turned = stack.clone();
    if let Err(error) = turned.set_components(all) {
        log::error!("the locator's needle did not move: {error:?}");
        return None;
    }
    let place = ItemPlace::PlayerSlot { player, slot };
    let done = game.host.transaction(|host, tx| {
        let one = stack.count();
        let swapped = place.extract(host, tx, &ItemResource::of(stack), one) == one
            && place.insert(host, tx, &ItemResource::of(&turned), one) == one;
        swapped.then_some(()).ok_or(())
    });
    done.ok()
}

#[mod_api::horizon_part]
impl ItemPart for Tool {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let first = MenuReplace::CloseFirst;
        open(host, event.player, *self, event.hand, [0, 0], first)?;
        Some(InteractionResult::Success)
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        if *self != Self::Locator {
            return;
        }
        let Some(player) = host.acting_player().map(|player| player.uuid()) else {
            return;
        };
        let window = OPEN
            .lock()
            .ok()
            .and_then(|all| all.get(&player).map(|open| open.window));
        // A change to its stack closes an open locator's screen.
        if window.is_some_and(|window| is_open(host, player, window, *self)) {
            return;
        }
        if let Some(game) = Game::new(host) {
            seek(
                &mut game.with_player(player, None),
                player,
                event.slot,
                event.stack,
            );
        }
    }
}

#[mod_api::horizon_part]
impl MenuPart for Tool {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if !matches!(event.container, MenuContainer::Main) {
            return;
        }
        let item = event.stack.item().id(host).to_string();
        event.may_place &= match event.slot {
            INPUT => Caste::of(&item).is_some(),
            HONEY => matches!(item.as_str(), "forestry:honey_drop" | "forestry:honeydew"),
            _ => false,
        };
    }

    fn menu_slot_changed(&self, host: &dyn Host, event: &mut MenuSlotChangedEvent<'_>) {
        match self {
            Self::Imprinter => imprint(host, event),
            Self::Locator => locate(host, event),
        };
    }

    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        let (rows, inventory_y): (&[f32], f32) = match self {
            Self::Imprinter => (&[12.0, 72.0], 103.0),
            Self::Locator => (&[32.0, 75.0, 8.0], 102.0),
        };
        let [width, height] = self.size();
        Some(Screen {
            width,
            height,
            slots: rows.iter().map(|&y| Some([152.0, y])).collect(),
            inventory_x: 8.0,
            inventory_y,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let data = host.screen_extra_data().unwrap_or_default().to_vec();
        let byte = |at: usize| data.get(at).copied().unwrap_or(0);
        match self {
            Self::Imprinter => draw_imprinter(host, event, [byte(0), byte(1)]),
            Self::Locator => {
                let realm = match byte(0) {
                    1 => Realm::Nether,
                    2 => Realm::End,
                    _ => Realm::Overworld,
                };
                let old = u16::from_le_bytes([byte(1), byte(2)]);
                draw_locator(host, event, realm, old);
            }
        }
    }

    /// Left and right on the first species, then on the second.
    fn menu_screen_click(
        &self,
        _: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        let [x, y] = event.at;
        log::warn!("FO19 click {x} {y}");
        if *self != Self::Imprinter || !(12.0..=28.0).contains(&x) {
            return None;
        }
        let row = [32.0, 52.0]
            .iter()
            .position(|top| (*top..=top + 16.0).contains(&y))?;
        Some(row as i32 * 2 + i32::from(event.right))
    }

    /// The screen opens again with the species next to the picked one.
    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let player = event.context.player;
        log::warn!("FO19 button {}", event.context.id);
        let now = OPEN.lock().ok().and_then(|all| {
            let open = all.get(&player)?;
            Some((open.window, open.hand, open.picks))
        });
        let Some((window, hand, mut picks)) = now.filter(|_| *self == Self::Imprinter) else {
            return;
        };
        let id = event.context.id;
        let kind = host.menu(player, window).map(|menu| menu.kind(host));
        log::warn!("FO19 window {window} {kind:?}");
        // A stale window: another menu is up.
        if !(0..4).contains(&id) || !is_open(host, player, window, *self) {
            return;
        }
        let pick = &mut picks[id as usize / 2];
        let count = SPECIES.len();
        let step = if id % 2 == 0 { 1 } else { count - 1 };
        *pick = ((usize::from(*pick) + step) % count) as u8;
        let done = open(host, player, *self, hand, picks, MenuReplace::InPlace);
        log::warn!("FO19 open {done:?} {picks:?}");
    }
}

/// A line in the middle of the panel's dark part.
fn middle(event: &MenuScreenDrawEvent<'_>, text: &str) -> f32 {
    8.0 + ((138.0 - event.draw.text_width(text)) / 2.0).floor()
}

/// `GuiImprinter`: each picked species' drone and name.
fn draw_imprinter(host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>, picks: [u8; 2]) {
    const TITLE: &str = "GENOME IMPRINTER";
    const CHEATER: &str = "(You Cheater!)";
    let [title, cheater] = [TITLE, CHEATER].map(|text| middle(event, text));
    let size = Tool::Imprinter.size();
    let mut sheet = Page::new(event.draw, event.origin, "forestry:gui/imprinter", size);
    sheet.text(TITLE, [title, 16.0], INK);
    sheet.text(CHEATER, [cheater, 76.0], INK);
    for (species, y) in picks.map(picked).into_iter().zip([32.0, 52.0]) {
        sheet.text(species.name, [32.0, y + 4.0], INK);
    }
    for (species, y) in picks.map(picked).into_iter().zip([32.0, 52.0]) {
        let drone = bee_item(Caste::Drone, &Bee::of(species.uid));
        let key = Identifier::parse(&drone.item_id).ok();
        let key = key.and_then(|id| host.item_key(&id));
        if let Some(stack) = key.and_then(|key| game::build(key, &super::loose(&drone))) {
            let at = [event.origin[0] + 12.0, event.origin[1] + y];
            event.draw.item_stack(&stack, at, 16.0);
        }
    }
}

/// `GuiHabitatLocator`: the habitats the bee in the screen, else the last search, is after.
fn draw_locator(
    host: &dyn ClientHost,
    event: &mut MenuScreenDrawEvent<'_>,
    realm: Realm,
    old: u16,
) {
    const TITLE: &str = "HABITAT LOCATOR";
    let title = middle(event, TITLE);
    let size = Tool::Locator.size();
    let mut sheet = Page::new(event.draw, event.origin, "forestry:gui/biomefinder", size);
    sheet.text(TITLE, [title, 16.0], INK);
    let stack = host.screen_menu().and_then(|menu| menu.slot(host, OUTPUT)?);
    let bee = stack.and_then(|stack| bee_in(host, &stack));
    let lit = bee.map_or(old, |(_, bee)| lights(&targets(&bee, realm)));
    for (at, (name, _)) in HABITATS.iter().enumerate() {
        let to = [
            event.origin[0] + 18.0 + 20.0 * (at % 6) as f32,
            event.origin[1] + if at < 6 { 32.0 } else { 50.0 },
            16.0,
            16.0,
        ];
        let tint = (lit & 1 << at == 0).then_some(0x3333_3333);
        let sprite = format!("forestry:item/habitat_{name}");
        event.draw.sprite(&sprite, [0.0, 0.0, 16.0, 16.0], to, tint);
    }
}

/// The climate where the player stands, on the locator (`ItemHabitatLocator.addInformation`).
pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    if event.stack.item().id(host) != Tool::Locator.id() {
        return;
    }
    let biome = || {
        let at = host.local_player()?.entity().position(host)?;
        let level = host.client_session().client_level()?;
        level.client_biome(host, at.map(|along| along.floor() as i32))
    };
    let Some(biome) = biome() else {
        return;
    };
    let (heat, wet) = climate::of_biome(&biome);
    let heat = match Realm::of(&biome) {
        Realm::Nether => Temperature::Hellish,
        _ => Temperature::of(heat),
    };
    let name = Text::translate(format!("biome.{}", biome.replace(':', ".")), Vec::new());
    let current = Text::translate("forestry.current_biome", vec![name]);
    let lines = [
        current,
        Text::literal(format!("Temperature: {}", heat.title())),
        Text::literal(format!("Humidity: {}", Humidity::of(wet).title())),
    ];
    event.lines.extend(lines.map(|line| (line, GREY)));
}
