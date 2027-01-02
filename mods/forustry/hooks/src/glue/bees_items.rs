use super::alyzers;
use super::bees::{bee_item, bee_of};
use super::bees_book;
use super::bees_escritoire::icon;
use super::bees_tools::held_in;
use fo::bees::escritoire::Specimen;
use fo::bees::{BRANCHES, Bee, Caste, slot};
use fo::genetics::Allele;
use fo::research::{Cross, Root, sort};
use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Stack, game};

const SHEET: &str = "forustry:gui/beealyzer2";
const SIZE: [f32; 2] = [246.0, 238.0];

const SPECIMEN: usize = 0;
const ANALYSED: usize = 1;
const HONEY: usize = 5;
const SLOTS: usize = 7;

pub(super) const WHITE: u32 = 0xFFFF_FFFF;
const GREY: u32 = 0xFFAA_AAAA;
const YELLOW: u32 = 0xFFFF_FF55;
const GREEN: u32 = 0xFF55_FF55;
const RED: u32 = 0xFFFF_5555;
const BLUE: u32 = 0xFF55_55FF;

const DOMINANT: u32 = 0xFFEC_3661;
pub(super) const RECESSIVE: u32 = 0xFF36_87EC;
pub(super) const BINOMIAL: u32 = 0xFF14_D50B;

#[derive(Clone, Copy)]
enum Alyzer {
    Bee,
    Butterfly,
    Tree,
}

impl Alyzer {
    const ALL: [Self; 3] = [Self::Bee, Self::Butterfly, Self::Tree];

    fn id(self) -> &'static str {
        match self {
            Self::Bee => "forustry:beealyzer",
            Self::Butterfly => "forustry:flutterlyzer",
            Self::Tree => "forustry:treealyzer",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Bee => "Beealyzer",
            Self::Butterfly => "Flutterlyzer",
            Self::Tree => "Treealyzer",
        }
    }

    fn analyzed(self, held: &Held) -> Option<bool> {
        match self {
            Self::Bee => bee_of(held).map(|(_, bee)| bee.analyzed),
            Self::Butterfly => alyzers::butterfly(held).map(|it| it.analyzed),
            Self::Tree => alyzers::tree(held).map(|it| it.analyzed),
        }
    }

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

pub(super) fn is_analyzed(held: &Held) -> Option<bool> {
    Alyzer::ALL.into_iter().find_map(|kind| kind.analyzed(held))
}

pub(super) fn studied(held: &Held) -> Option<Held> {
    Alyzer::ALL.into_iter().find_map(|kind| kind.study(held))
}

pub fn register(r: &mut dyn Registrar) {
    for kind in Alyzer::ALL {
        let item = r.item_key(kind.id());
        r.item_container(&item, |_: &dyn Host| Some(SLOTS as u32));
        r.item_part(item, Analyzer(kind));
        r.menu_part(kind.id(), Screened(kind));
    }
}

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

pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let id = event.stack.item().id(host);
    if !id.starts_with("forustry:") || Root::of_item(&id).is_none() {
        return;
    }
    let stack = game::seen(host, event.stack);
    if stack.extra.is_none() {
        return;
    }
    let Some(specimen) = alyzers::specimen_in(&as_held(&stack)) else {
        return;
    };
    let mut lines = Vec::new();
    let (analyzed, details) = match &specimen {
        Specimen::Bee(bee) => {
            if Caste::of(&id) != Some(Caste::Drone) {
                let stock = if bee.natural { "pristine" } else { "ignoble" };
                lines.push((stock.to_string(), YELLOW));
            }
            (bee.analyzed, genes(bee))
        }
        Specimen::Tree(it) => (it.analyzed, alyzers::tree_lines(it)),
        Specimen::Butterfly(it) => (it.analyzed, alyzers::butterfly_lines(it)),
    };
    if !analyzed {
        lines.push(("<Unknown genome>".into(), GREY));
    } else if shift_down(host) {
        lines.extend(details);
    } else {
        lines.push(("<Hold shift for details>".into(), GREY));
    }
    let lines = lines.into_iter();
    event
        .lines
        .extend(lines.map(|(text, colour)| (Text::literal(text), colour)));
}

pub(super) fn as_held(stack: &Stack) -> Held {
    let mut held = Held::new(stack.item.as_str(), stack.count);
    held.extra = stack.extra.clone();
    held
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
        let known = bees_book::pages(&*host, uuid);
        let window = player
            .open_mod_menu(host, menu, title, known, None, MenuReplace::CloseFirst)
            .ok()??;
        let hand = event.hand;
        let places = (0..SLOTS).map(|slot| MenuSlotPlace::HeldItem { hand, slot });
        if let Err(error) = player.back_mod_menu_slots(host, window, places.collect()) {
            log::error!("{} did not open: {error:?}", self.0.id());
            host.close_menu(uuid);
            return None;
        }
        Some(InteractionResult::Success)
    }
}

fn honey(item: &str) -> bool {
    matches!(item, "forustry:honey_drop" | "forustry:honeydew")
}

fn accepts(kind: Alyzer, at: usize, held: &Held) -> bool {
    if at == HONEY {
        return honey(&held.item_id);
    }
    kind.analyzed(held)
        .is_some_and(|analyzed| at == SPECIMEN || analyzed)
}

fn analyse(kind: Alyzer, host: &dyn Host, event: &mut MenuSlotChangedEvent<'_>) -> Option<()> {
    let slot = |at| event.context.slot(MenuContainer::Main, at);
    if slot(ANALYSED).is_some() {
        return None;
    }
    let stack = slot(SPECIMEN)?;
    let specimen = held_in(host, stack);
    let mut writes = Vec::new();
    let done = if kind.analyzed(&specimen)? {
        stack.clone()
    } else {
        let made = kind.study(&specimen)?;
        let mut honey = slot(HONEY)?.clone();
        let left = honey.count().checked_sub(1).filter(|left| *left > 0);
        let honey = left.and_then(|left| honey.set_count(left).ok().map(|()| honey));
        writes.push(MenuSlotWrite::new(HONEY, honey));
        game::build(stack.item(), &super::loose(&made))?
    };
    writes.push(MenuSlotWrite::new(SPECIMEN, None));
    writes.push(MenuSlotWrite::new(ANALYSED, Some(done)));
    event.writes.extend(writes);
    Some(())
}

struct Screened(Alyzer);

#[mod_api::horizon_part]
impl MenuPart for Screened {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if matches!(event.container, MenuContainer::Main) {
            let held = held_in(host, event.stack);
            event.may_place &= accepts(self.0, event.slot, &held);
        }
    }

    fn menu_slot_changed(&self, host: &dyn Host, event: &mut MenuSlotChangedEvent<'_>) {
        analyse(self.0, host, event);
    }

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
        let mut crosses = Vec::new();
        if let Some((4, (_, bee))) = &found {
            let own = [bee.species().uid, bee.hidden_species().uid];
            crosses = cells(host, Root::Bees, own);
            emblems(host, &mut *event.draw, origin, &crosses);
        }
        let mut page = sheet(event.draw, origin);
        match found {
            Some((1, (_, bee))) => life(&mut page, &bee),
            Some((2, (caste, bee))) => climate(&mut page, caste, &bee),
            Some((3, _)) => {
                page.text("Possible Produce:", [12.0, 12.0], WHITE);
                page.text("Possible Specialty:", [12.0, 72.0], WHITE);
            }
            Some((4, _)) => evolution(&mut page, &crosses),
            Some((6, (_, bee))) => {
                let species = bee.species();
                let branch = BRANCHES.iter().find(|branch| branch.name == species.branch);
                let genus = branch.map_or("", |branch| branch.scientific);
                classification(&mut page, Root::Bees, genus, species.binomial);
            }
            _ => overview(
                &mut page,
                "BEEALYZER",
                "Supply bee and provide honey or",
                "honeydew as a pacifier.",
            ),
        }
    }
}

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

fn produce(host: &dyn ClientHost, draw: &mut dyn DrawContext, origin: [f32; 2], bee: &Bee) {
    let species = bee.species();
    for (list, line) in [(species.products, 24.0), (species.specialties, 84.0)] {
        icons(host, draw, origin, line, list.iter().map(|&(item, _)| item));
    }
}

pub(super) fn sheet(draw: &mut dyn DrawContext, origin: [f32; 2]) -> Page<'_> {
    Page::new(draw, origin, SHEET, SIZE)
}

pub(super) fn shade(allele: &Allele) -> u32 {
    if allele.dominant { DOMINANT } else { RECESSIVE }
}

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

fn pair(bee: &Bee, at: usize, word: impl Fn(&Allele) -> String) -> [(String, u32); 2] {
    [bee.genome.active(at), bee.genome.inactive(at)].map(|gene| (word(gene), shade(gene)))
}

pub(super) fn overview(page: &mut Page, title: &str, first: &str, second: &str) {
    let lines = [
        (title, 88.0, 24.0),
        (first, 16.0, 42.0),
        (second, 16.0, 52.0),
        ("Analytics available:", 16.0, 72.0),
        ("I  : General", 16.0, 84.0),
        ("II : Environment", 16.0, 96.0),
        ("III: Produce", 16.0, 108.0),
        ("IV : Evolution", 16.0, 120.0),
    ];
    for (text, x, y) in lines {
        page.text(text, [x, y], WHITE);
    }
}

pub(super) struct Cell {
    at: [f32; 2],
    chance: f32,
    known: u8,
    pair: [&'static str; 2],
}

pub(super) fn cells(host: &dyn ClientHost, root: Root, own: [&'static str; 2]) -> Vec<Cell> {
    let book = host.screen_extra_data().unwrap_or_default();
    let mut cells = Vec::new();
    for (nth, cross) in Cross::all().into_iter().enumerate() {
        let known = book.get(nth).copied().unwrap_or(0);
        if cross.root != root || (cross.secret && known == 0) {
            continue;
        }
        let [first, second] = cross.parents;
        let Some(mine) = own
            .into_iter()
            .rev()
            .find(|&uid| uid == first || uid == second)
        else {
            continue;
        };
        let partner = if first == mine { second } else { first };
        let at = cells.len();
        cells.push(Cell {
            at: [12.0 + 50.0 * (at % 4) as f32, 24.0 + 16.0 * (at / 4) as f32],
            chance: cross.chance,
            known,
            pair: [partner, cross.result],
        });
    }
    cells
}

pub(super) fn emblems(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    [left, top]: [f32; 2],
    cells: &[Cell],
) {
    for cell in cells.iter().filter(|cell| cell.known > 0) {
        for (uid, x) in cell.pair.into_iter().zip([0.0, 33.0]) {
            let stack = sort(uid).and_then(|sort| icon(host, &alyzers::emblem(sort)));
            if let Some(stack) = stack {
                let place = [left + cell.at[0] + x, top + cell.at[1]];
                draw.item_stack(&stack, place, 16.0);
            }
        }
    }
}

pub(super) fn evolution(page: &mut Page, cells: &[Cell]) {
    page.text("Possible Mutations:", [12.0, 12.0], WHITE);
    for cell in cells {
        let [x, y] = cell.at;
        let colour = match cell.chance {
            20.0.. => 0xFF55_FFFF,
            15.0.. => GREEN,
            12.0.. => 0xFFAA_FF55,
            10.0.. => YELLOW,
            5.0.. => 0xFFFF_AA55,
            _ => RED,
        };
        page.text("->", [x + 18.0, y + 4.0], colour);
        if cell.known == 0 {
            page.part([x, y], [78.0, 240.0], [16.0, 16.0]);
            page.part([x + 32.0, y], [78.0, 240.0], [16.0, 16.0]);
        } else if cell.known > 1 {
            page.text("+", [x + 27.0, y], 0xFF00_0000);
        }
    }
}

pub(super) fn classification(page: &mut Page, root: Root, genus: &str, binomial: &str) {
    page.text("Classification:", [12.0, 12.0], WHITE);
    let initial: String = genus.chars().take(1).collect();
    let binomial = format!("{initial}. {}", binomial.to_lowercase());
    let above = [
        ("KINGDOM", 0xFF77_C3FF),
        ("CLASS", 0xFF7B_FF77),
        ("ORDER", 0xFFBE_FF77),
        ("FAMILY", 0xFFFF_FD77),
    ];
    let names = root.lineage(genus);
    let mut ranks: Vec<(&str, &str, u32)> = names
        .iter()
        .flatten()
        .zip(above)
        .map(|(&name, (rank, colour))| (name, rank, colour))
        .collect();
    ranks.push((genus, "GENUS", 0xFFFF_BA77));
    ranks.push((&binomial, "SPECIES", 0xFFEB_AE85));
    let end = 26.0 + 10.0 * ranks.len() as f32;
    for ((name, rank, colour), line) in ranks.into_iter().zip(0..) {
        let y = 24.0 + 10.0 * line as f32;
        page.text(name, [12.0 + 12.0 * line as f32, y], colour);
        page.text(rank, [170.0, y], colour);
    }
    page.text("Authority: Sengir", [12.0, end], WHITE);
}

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
