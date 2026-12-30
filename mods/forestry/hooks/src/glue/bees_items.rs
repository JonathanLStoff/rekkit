//! A bee's tooltip (`ItemGE`, `Bee.addTooltip`) and the alyzers (`ItemInventoryAlyzer`, `GuiBeealyzer`).

use super::bees::{bee_item, bee_of};
use super::{alyzers, engine_stack, held};
use fo::bees::{Bee, Caste, slot};
use fo::genetics::Allele;
use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Game, Stack, game, machine};

const SHEET: &str = "forestry:gui/beealyzer2";
const SIZE: [f32; 2] = [246.0, 238.0];
/// Player data that outlives a death.
const KEPT: &str = "PlayerPersisted";
/// The specimen, the honey, and the slots a bee is analysed into; 1 to 3 and these show pages.
const SPECIMEN: usize = 0;
const ANALYSED: usize = 1;
const HONEY: usize = 5;
const SLOTS: usize = 7;
const PICKUP: i32 = 0;
const QUICK_MOVE: i32 = 1;

pub(super) const WHITE: u32 = 0xFFFF_FFFF;
const GREY: u32 = 0xFFAA_AAAA;
const YELLOW: u32 = 0xFFFF_FF55;
const GREEN: u32 = 0xFF55_FF55;
const RED: u32 = 0xFFFF_5555;
const BLUE: u32 = 0xFF55_55FF;
/// `colour.properties`: the sheet's own.
const DOMINANT: u32 = 0xFFEC_3661;
pub(super) const RECESSIVE: u32 = 0xFF36_87EC;
pub(super) const BINOMIAL: u32 = 0xFF14_D50B;

/// Which alyzer: they share the sheet, the slots and the honey, not the specimen.
#[derive(Clone, Copy)]
enum Alyzer {
    Bee,
    Butterfly,
    Tree,
}

impl Alyzer {
    const ALL: [Self; 3] = [Self::Bee, Self::Butterfly, Self::Tree];

    /// The item's, the menu's and the save's key.
    fn id(self) -> &'static str {
        match self {
            Self::Bee => "forestry:beealyzer",
            Self::Butterfly => "forestry:flutterlyzer",
            Self::Tree => "forestry:treealyzer",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Bee => "Beealyzer",
            Self::Butterfly => "Flutterlyzer",
            Self::Tree => "Treealyzer",
        }
    }

    /// Whether `held` is a specimen of its kind, and whether that one is analysed.
    fn analyzed(self, held: &Held) -> Option<bool> {
        match self {
            Self::Bee => bee_of(held).map(|(_, bee)| bee.analyzed),
            Self::Butterfly => alyzers::butterfly(held).map(|it| it.analyzed),
            Self::Tree => alyzers::tree(held).map(|it| it.analyzed),
        }
    }

    /// The specimen, analysed.
    fn study(self, specimen: &Held) -> Option<Held> {
        match self {
            Self::Bee => {
                let (caste, mut bee) = bee_of(specimen)?;
                bee.analyzed = true;
                let mut made = bee_item(caste, &bee);
                made.count = specimen.count;
                Some(made)
            }
            Self::Butterfly => alyzers::study_butterfly(specimen),
            Self::Tree => alyzers::study_tree(specimen),
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for kind in Alyzer::ALL {
        let item = r.item_key(kind.id());
        r.item_part(item, Analyzer(kind));
        r.menu_part(kind.id(), Screened(kind));
    }
}

/// An allele's name, out of its uid: "speedSlowest" is "Slowest", "toleranceUp2" is "Up 2".
pub(super) fn called(allele: &Allele) -> String {
    let uid = allele.uid;
    let from = uid.find(|c: char| c.is_ascii_uppercase()).unwrap_or(0);
    let name = &uid[from..];
    match name {
        "Vanilla" if uid.starts_with("flowers") => "Flowers".into(),
        "Mushrooms" => "Mushroom".into(),
        _ => match name.find(|c: char| c.is_ascii_digit()) {
            Some(at) => format!("{} {}", &name[..at], &name[at..]),
            None => name.into(),
        },
    }
}

/// `Bee.addTooltip`.
fn genes(bee: &Bee) -> Vec<(String, u32)> {
    let genome = &bee.genome;
    let (primary, secondary) = (bee.species(), bee.hidden_species());
    let mut lines = Vec::new();
    if primary.uid != secondary.uid {
        let hybrid = format!("{}-{} Hybrid", primary.name, secondary.name);
        lines.push((hybrid, BLUE));
    }
    if bee.generation > 0 {
        let rarity = match bee.generation {
            1000.. => 0xFFFF_55FF,
            100.. => 0xFF55_FFFF,
            10.. => YELLOW,
            _ => WHITE,
        };
        let text = format!("{} Generations in Captivity", bee.generation);
        lines.push((text, rarity));
    }
    let of = |at: usize| called(genome.active(at));
    lines.push((format!("{} Life", of(slot::LIFESPAN)), GREY));
    lines.push((format!("{} Worker", of(slot::SPEED)), GREY));
    let heat = primary.temperature.title();
    let wet = primary.humidity.title();
    lines.push((format!("T: {heat} / {}", of(slot::HEAT_TOLERANCE)), GREEN));
    lines.push((format!("H: {wet} / {}", of(slot::WET_TOLERANCE)), GREEN));
    lines.push((of(slot::FLOWERS), GREY));
    if genome.flag(slot::NOCTURNAL) {
        lines.push(("Nocturnal".into(), RED));
    }
    if genome.flag(slot::TOLERANT_FLYER) {
        lines.push(("Tolerant Flyer".into(), WHITE));
    }
    lines
}

pub(super) fn shift_down(host: &dyn ClientHost) -> bool {
    ["left", "right"]
        .iter()
        .any(|side| host.is_key_down(&format!("key.keyboard.{side}.shift")))
}

/// The stock of a bee that is not a drone, then what is known of its genes.
pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let id = event.stack.item().id(host);
    if Caste::of(&id).is_none() {
        return;
    }
    let stack = game::seen(host, event.stack);
    if stack.extra.is_none() {
        return;
    }
    let Some((caste, bee)) = bee_of(&as_held(&stack)) else {
        return;
    };
    let mut lines = Vec::new();
    if caste != Caste::Drone {
        let stock = if bee.natural { "pristine" } else { "ignoble" };
        lines.push((stock.to_string(), YELLOW));
    }
    if !bee.analyzed {
        lines.push(("<Unknown genome>".into(), GREY));
    } else if shift_down(host) {
        lines.extend(genes(&bee));
    } else {
        lines.push(("<Hold shift for details>".into(), GREY));
    }
    let lines = lines.into_iter();
    event
        .lines
        .extend(lines.map(|(text, colour)| (Text::literal(text), colour)));
}

fn as_held(stack: &Stack) -> Held {
    let mut held = Held::new(stack.item.as_str(), stack.count);
    held.extra = stack.extra.clone();
    held
}

fn load(game: &Game, player: PlayerRef, key: &str) -> Option<Vec<Option<Held>>> {
    let data = player.persistent_data(&*game.host)?;
    let mut slots: Vec<Option<Held>> = match data.get(&KEPT.into()) {
        Some(Tag::Compound(kept)) => match kept.get(&key.into()) {
            // A save that does not read is left alone, not written over.
            Some(_) => machine::get(kept, key)?,
            None => Vec::new(),
        },
        _ => Vec::new(),
    };
    slots.resize(SLOTS, None);
    Some(slots)
}

fn save(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    key: &str,
    slots: &[Option<Held>],
) -> Result<(), ()> {
    let mut data = player.persistent_data(host).ok_or(())?;
    let mut kept = match data.get(&KEPT.into()) {
        Some(Tag::Compound(kept)) => kept.clone(),
        _ => Compound::default(),
    };
    machine::put(&mut kept, key, &slots);
    data.insert(KEPT.into(), Tag::Compound(kept));
    player.set_persistent_data(host, data).map_err(|_| ())
}

fn show(game: &mut Game, uuid: u128, window: i32, slots: &[Option<Held>]) {
    let items = slots
        .iter()
        .map(|held| held.as_ref().and_then(|held| engine_stack(game, held)))
        .collect();
    let _ = game.host.menu_set_items(uuid, window, items);
}

struct Analyzer(Alyzer);

#[mod_api::horizon_part]
impl ItemPart for Analyzer {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let uuid = event.player;
        let player = host.player(uuid)?;
        let menu = host
            .menu_keys()
            .into_iter()
            .find(|key| key.id(host) == self.0.id())?;
        let title = Text::literal(self.0.title());
        let window = player
            .open_mod_menu(host, menu, title, Vec::new(), None, MenuReplace::CloseFirst)
            .ok()??;
        let mut game = Game::new(host)?.with_player(uuid, None);
        let slots = load(&game, player, self.0.id())?;
        show(&mut game, uuid, window, &slots);
        Some(InteractionResult::Success)
    }
}

fn honey(item: &str) -> bool {
    matches!(item, "forestry:honey_drop" | "forestry:honeydew")
}

/// `canSlotAccept`: honey in its slot, any of its kind as the specimen, analysed ones in the page slots.
fn accepts(kind: Alyzer, at: usize, held: &Held) -> bool {
    if at == HONEY {
        return honey(&held.item_id);
    }
    kind.analyzed(held)
        .is_some_and(|analyzed| at == SPECIMEN || analyzed)
}

fn alike(a: &Held, b: &Held) -> bool {
    a.item_id == b.item_id && a.damage == b.damage && a.extra == b.extra
}

/// Vanilla's left or right click of the cursor on a slot; `takes`: whether the slot may get the
/// cursor's item.
fn trade(slot: &mut Option<Held>, cursor: &mut Option<Held>, right: bool, takes: bool) {
    let Some(mut held) = cursor.take() else {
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
    if takes && slot.as_ref().is_none_or(|there| alike(there, &held)) {
        let have = slot.as_ref().map_or(0, |there| there.count);
        let room = held.max_stack_size.saturating_sub(have);
        let put = if right { 1 } else { held.count }.min(room);
        if put > 0 {
            *slot = Some(Held {
                count: have + put,
                ..held.clone()
            });
            held.count -= put;
        }
        *cursor = (held.count > 0).then_some(held);
    } else if takes {
        *cursor = slot.replace(held);
    } else {
        *cursor = Some(held);
    }
}

/// `onSlotClick`: the specimen moves on, analysed for one honey if it was not yet.
fn analyse(kind: Alyzer, slots: &mut [Option<Held>]) {
    if slots[ANALYSED].is_some() {
        return;
    }
    let Some(specimen) = slots[SPECIMEN].as_ref() else {
        return;
    };
    let Some(analyzed) = kind.analyzed(specimen) else {
        return;
    };
    if !analyzed {
        let Some(made) = kind.study(specimen) else {
            return;
        };
        let Some(mut fed) = slots[HONEY].take() else {
            return;
        };
        fed.count -= 1;
        slots[HONEY] = (fed.count > 0).then_some(fed);
        slots[SPECIMEN] = Some(made);
    }
    slots[ANALYSED] = slots[SPECIMEN].take();
}

/// The player's slot behind a menu slot: the main inventory's rows, then the hotbar.
fn player_slot(menu_slot: usize) -> Option<i32> {
    let at = menu_slot.checked_sub(SLOTS)?;
    match at {
        0..27 => Some(at as i32 + 9),
        27..36 => Some(at as i32 - 27),
        _ => None,
    }
}

/// A place whose stack is replaced: (place, what is there, what comes).
type Change = (ItemPlace, Option<ItemStack>, Option<ItemStack>);

fn change(
    host: &mut dyn ServerHost,
    tx: &Transaction,
    (place, old, new): &Change,
) -> Result<(), ()> {
    if let Some(old) = old
        && place.extract(host, tx, &ItemResource::of(old), old.count()) != old.count()
    {
        return Err(());
    }
    if let Some(new) = new
        && place.insert(host, tx, &ItemResource::of(new), new.count()) != new.count()
    {
        return Err(());
    }
    Ok(())
}

/// A click in an open alyzer (`Hooks::menu_clicked`).
pub fn clicked(host: &mut dyn ServerHost, event: &MenuClickedEvent) {
    let (uuid, window) = (event.uuid, event.window);
    let Some(menu) = host.menu(uuid, window) else {
        return;
    };
    let open = menu.kind(host).flatten();
    let Some(kind) = Alyzer::ALL
        .into_iter()
        .find(|kind| open.as_deref() == Some(kind.id()))
    else {
        return;
    };
    let Ok(at) = usize::try_from(event.slot) else {
        return;
    };
    let (mode, button) = (event.mode, event.button);
    if !matches!(mode, PICKUP | QUICK_MOVE) || !matches!(button, 0 | 1) {
        return;
    }
    let cursor = menu.cursor();
    let Some(player) = host.player(uuid) else {
        return;
    };
    let Some(mut game) = Game::new(host).map(|game| game.with_player(uuid, None)) else {
        return;
    };
    let Some(mut slots) = load(&game, player, kind.id()) else {
        return;
    };
    let mut changes: Vec<Change> = Vec::new();
    // What a shift click sends back, wherever it fits in the inventory.
    let mut give = None;
    let read = |game: &mut Game, place: &ItemPlace| {
        let raw = place.stack(&mut *game.host);
        let ours = raw.as_ref().map(|stack| held(game, stack));
        (raw, ours)
    };
    if mode == PICKUP {
        let (cursor_raw, mut carried) = read(&mut game, &cursor);
        let right = button == 1;
        if at < SLOTS {
            let takes = carried.as_ref().is_some_and(|held| accepts(kind, at, held));
            trade(&mut slots[at], &mut carried, right, takes);
        } else if let Some(slot) = player_slot(at) {
            let place = ItemPlace::PlayerSlot { player: uuid, slot };
            let (raw, mut there) = read(&mut game, &place);
            trade(&mut there, &mut carried, right, true);
            let new = there.and_then(|held| engine_stack(&game, &held));
            changes.push((place, raw, new));
        }
        let new = carried.and_then(|held| engine_stack(&game, &held));
        changes.push((cursor, cursor_raw, new));
    } else if at < SLOTS {
        give = slots[at].take().and_then(|held| engine_stack(&game, &held));
    } else if let Some(slot) = player_slot(at) {
        let place = ItemPlace::PlayerSlot { player: uuid, slot };
        let (raw, there) = read(&mut game, &place);
        let Some(mut moving) = there else {
            return;
        };
        let to = if honey(&moving.item_id) {
            HONEY
        } else {
            SPECIMEN
        };
        if !accepts(kind, to, &moving) {
            return;
        }
        let have = slots[to].as_ref().map_or(0, |held| held.count);
        if slots[to].as_ref().is_some_and(|held| !alike(held, &moving)) {
            return;
        }
        let put = moving.count.min(moving.max_stack_size.saturating_sub(have));
        slots[to] = Some(Held {
            count: have + put,
            ..moving.clone()
        });
        moving.count -= put;
        let left = (moving.count > 0).then_some(moving);
        let new = left.and_then(|held| engine_stack(&game, &held));
        changes.push((place, raw, new));
    }
    analyse(kind, &mut slots);
    let done = game.host.transaction(|host, tx| {
        for one in &changes {
            change(host, tx, one)?;
        }
        if let Some(stack) = &give {
            let kind = ItemResource::of(stack);
            let mut left = stack.count();
            for slot in 0..36 {
                if left > 0 {
                    let into = ItemPlace::PlayerSlot { player: uuid, slot };
                    left -= into.insert(host, tx, &kind, left).min(left);
                }
            }
            if left > 0 {
                return Err(());
            }
        }
        // Last, so that a move that failed saves nothing.
        save(host, player, kind.id(), &slots)
    });
    if done.is_ok() {
        show(&mut game, uuid, window, &slots);
    }
}

struct Screened(Alyzer);

#[mod_api::horizon_part]
impl MenuPart for Screened {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        let places = [26.0, 57.0, 75.0, 93.0, 111.0, 8.0, 129.0];
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: places.iter().map(|&y| Some([223.0, y])).collect(),
            inventory_x: 43.0,
            inventory_y: 156.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let found = match self.0 {
            Alyzer::Bee => shown(host, |held| bee_of(held).filter(|(_, bee)| bee.analyzed)),
            Alyzer::Butterfly => return alyzers::draw_butterfly(host, event),
            Alyzer::Tree => return alyzers::draw_tree(host, event),
        };
        let origin = event.origin;
        if let Some((3, (_, bee))) = &found {
            produce(host, &mut *event.draw, origin, bee);
        }
        let mut page = sheet(event.draw, origin);
        match found {
            Some((1, (_, bee))) => life(&mut page, &bee),
            Some((2, (caste, bee))) => climate(&mut page, caste, &bee),
            Some((3, _)) => {
                page.text("Possible Produce:", [12.0, 12.0], WHITE);
                page.text("Possible Specialty:", [12.0, 72.0], WHITE);
            }
            // shortcut: the overview, mutations and classification pages show this only
            _ => {
                page.text("Supply bee and provide honey or", [12.0, 12.0], WHITE);
                page.text("honeydew as a pacifier.", [12.0, 24.0], WHITE);
            }
        }
    }
}

/// The first analysed specimen in a page slot, and that slot: its page.
pub(super) fn shown<T>(
    host: &dyn ClientHost,
    read: impl Fn(&Held) -> Option<T>,
) -> Option<(usize, T)> {
    let menu = host.screen_menu()?;
    [0, 1, 2, 3, 4, 6].into_iter().find_map(|at| {
        let stack = menu.slot(host, at)??;
        Some((at, read(&as_held(&game::seen(host, &stack)))?))
    })
}

/// Item icons in rows of eight from `line` down, over the sheet.
pub(super) fn icons<'a>(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    [left, top]: [f32; 2],
    line: f32,
    items: impl Iterator<Item = &'a str>,
) {
    for (at, item) in items.enumerate() {
        let id = Identifier::parse(item).ok();
        let Some(key) = id.and_then(|id| host.item_key(&id)) else {
            continue;
        };
        let place = [
            left + 12.0 + 18.0 * (at % 8) as f32,
            top + line + 12.0 * (at / 8) as f32,
        ];
        draw.item(key, place, 16.0);
    }
}

/// The items of page 3.
fn produce(host: &dyn ClientHost, draw: &mut dyn DrawContext, origin: [f32; 2], bee: &Bee) {
    let species = bee.species();
    for (list, line) in [(species.products, 24.0), (species.specialties, 84.0)] {
        icons(host, draw, origin, line, list.iter().map(|&(item, _)| item));
    }
}

/// A sheet page of the alyzers.
pub(super) fn sheet(draw: &mut dyn DrawContext, origin: [f32; 2]) -> Page<'_> {
    Page::new(draw, origin, SHEET, SIZE)
}

pub(super) fn shade(allele: &Allele) -> u32 {
    if allele.dominant { DOMINANT } else { RECESSIVE }
}

/// A row: its name, then the active and the inactive gene's text in their colours.
pub(super) fn row(page: &mut Page, y: f32, name: &str, values: [(String, u32); 2]) {
    page.text(name, [12.0, y], WHITE);
    for ((text, colour), x) in values.into_iter().zip([90.0, 155.0]) {
        page.text(&text, [x, y], colour);
    }
}

pub(super) fn headings(page: &mut Page) {
    page.text("Active", [90.0, 12.0], WHITE);
    page.text("Inactive", [155.0, 12.0], WHITE);
}

/// Both genes of a chromosome, worded by `word`.
fn pair(bee: &Bee, at: usize, word: impl Fn(&Allele) -> String) -> [(String, u32); 2] {
    [bee.genome.active(at), bee.genome.inactive(at)].map(|gene| (word(gene), shade(gene)))
}

/// Page 1: species, life and flowers.
fn life(page: &mut Page, bee: &Bee) {
    headings(page);
    let species = bee.genome.active(slot::SPECIES);
    let hidden = bee.genome.inactive(slot::SPECIES);
    let names = [
        (bee.species().name.to_string(), shade(species)),
        (bee.hidden_species().name.to_string(), shade(hidden)),
    ];
    row(page, 36.0, "Species", names);
    let rows = [
        ("Lifespan", slot::LIFESPAN),
        ("Production", slot::SPEED),
        ("Pollination", slot::FLOWERING),
        ("Flower Type", slot::FLOWERS),
        ("Fertility", slot::FERTILITY),
        ("Territory", slot::TERRITORY),
        ("Effect", slot::EFFECT),
    ];
    for ((name, at), line) in rows.into_iter().zip(0..) {
        let word = |gene: &Allele| match gene.value {
            fo::genetics::Value::Int(n) => n.to_string(),
            _ => called(gene),
        };
        row(page, 60.0 + 12.0 * line as f32, name, pair(bee, at, word));
    }
}

/// Page 2: climate, the hours and places it works in, and its stock.
fn climate(page: &mut Page, caste: Caste, bee: &Bee) {
    headings(page);
    let both = [bee.species(), bee.hidden_species()];
    let shades = pair(bee, slot::SPECIES, |_| String::new()).map(|(_, colour)| colour);
    let heat = [0, 1].map(|i| (both[i].temperature.title().to_string(), shades[i]));
    let wet = [0, 1].map(|i| (both[i].humidity.title().to_string(), shades[i]));
    let tolerance = |gene: &Allele| format!("({})", called(gene));
    row(page, 24.0, "Climate", heat);
    row(
        page,
        36.0,
        "  Tolerance",
        pair(bee, slot::HEAT_TOLERANCE, tolerance),
    );
    row(page, 52.0, "Humidity", wet);
    row(
        page,
        64.0,
        "  Tolerance",
        pair(bee, slot::WET_TOLERANCE, tolerance),
    );
    let yes = |on: bool| if on { "Yes" } else { "No" }.to_string();
    // A species that works by night does not work by day, unless the gene gives it both.
    let genes = [
        bee.genome.active(slot::NOCTURNAL),
        bee.genome.inactive(slot::NOCTURNAL),
    ];
    let hours = [0, 1].map(|i| {
        let gene = genes[i].value == fo::genetics::Value::Bool(true);
        (gene || !both[i].nocturnal, gene || both[i].nocturnal)
    });
    row(
        page,
        80.0,
        "Diurnal",
        hours.map(|(day, _)| (yes(day), RECESSIVE)),
    );
    row(
        page,
        90.0,
        "Nocturnal",
        hours.map(|(_, night)| (yes(night), RECESSIVE)),
    );
    let flag = |gene: &Allele| yes(gene.value == fo::genetics::Value::Bool(true));
    row(
        page,
        100.0,
        "Tolerant Flyer",
        pair(bee, slot::TOLERANT_FLYER, flag),
    );
    row(
        page,
        110.0,
        "Cave Dwelling",
        pair(bee, slot::CAVE_DWELLING, flag),
    );
    if matches!(caste, Caste::Queen | Caste::Princess) {
        let stock = if bee.natural {
            "Pristine Stock"
        } else {
            "Ignoble Stock"
        };
        page.text(stock, [75.0, 122.0], BINOMIAL);
    }
    let born = format!("{} Generations in Captivity", bee.generation);
    page.text(&born, [48.0, 132.0], BINOMIAL);
}
