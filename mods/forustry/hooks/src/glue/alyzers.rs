use super::bees::{bee_item, bee_of};
use super::bees_items::{
    RECESSIVE, WHITE, as_held, called, cells, classification, emblems, evolution, headings, icons,
    overview, row, shade, sheet, shown,
};
use super::{butterflies, trees};
use fo::bees::escritoire::Specimen;
use fo::bees::{Bee, Caste};
use fo::butterflies::{Butterfly, slot as fly};
use fo::genetics::{Allele, Value};
use fo::research::{Root, Sort};
use fo::trees::{FRUITS, Genes, Tree, slot as wood};
use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_hooks::Stack;
use rekkit_hooks::page::Page;

fn stack(held: &Held) -> Stack {
    Stack {
        item: held.item_id.as_str().into(),
        count: 1,
        damage: 0,
        extra: held.extra.clone(),
    }
}

pub(super) fn butterfly(held: &Held) -> Option<Butterfly> {
    matches!(
        &*held.item_id,
        butterflies::BUTTERFLY | butterflies::SERUM | butterflies::CATERPILLAR
    )
    .then(|| butterflies::held_or_plain(&stack(held)))
}

pub(super) fn tree(held: &Held) -> Option<Tree> {
    if let Some(kind) = vanilla(held) {
        return Some(Tree::of(kind));
    }
    if !matches!(
        &*held.item_id,
        "forustry:sapling" | "forustry:pollen_fertile"
    ) {
        return None;
    }
    Some(trees::tree_in(&stack(held)).unwrap_or_else(|| Tree::of("treeOak")))
}

fn carrying(held: &Held, made: Stack) -> Held {
    let mut out = held.clone();
    out.extra = made.extra;
    out
}

pub(super) fn study_butterfly(held: &Held) -> Option<Held> {
    let mut it = butterfly(held)?;
    it.analyzed = true;
    Some(carrying(
        held,
        butterflies::butterfly_item(&held.item_id, &it),
    ))
}

fn vanilla(held: &Held) -> Option<&'static str> {
    fo::trees::of_vanilla(&held.item_id).filter(|_| held.item_id.ends_with("_sapling"))
}

pub(super) fn transplanted(held: &Held) -> Option<Held> {
    let it = Tree::of(vanilla(held)?);
    let mut sapling = held.clone();
    sapling.item_id = "forustry:sapling".into();
    let made = trees::tree_item(&sapling.item_id, &it, 1);
    Some(carrying(&sapling, made))
}

pub(super) fn study_tree(held: &Held) -> Option<Held> {
    let mut it = tree(held)?;
    it.analyzed = true;
    let specimen = transplanted(held).unwrap_or_else(|| held.clone());
    let made = trees::tree_item(&specimen.item_id, &it, 1);
    Some(carrying(&specimen, made))
}

pub(super) fn specimen_in(held: &Held) -> Option<Specimen> {
    bee_of(held)
        .map(|(_, bee)| Specimen::Bee(bee))
        .or_else(|| tree(held).map(Specimen::Tree))
        .or_else(|| butterfly(held).map(Specimen::Butterfly))
}

pub(super) fn emblem(sort: Sort) -> Held {
    match sort.root {
        Root::Bees => bee_item(Caste::Drone, &Bee::of(sort.uid)),
        Root::Trees => as_held(&trees::tree_item(
            "forustry:sapling",
            &Tree::of(sort.uid),
            1,
        )),
        Root::Butterflies => as_held(&butterflies::butterfly_item(
            butterflies::BUTTERFLY,
            &Butterfly::of(sort.uid),
        )),
    }
}

const GREY: u32 = 0xFFAA_AAAA;
const YELLOW: u32 = 0xFFFF_FF55;
const GREEN: u32 = 0xFF55_FF55;
const RED: u32 = 0xFFFF_5555;
const BLUE: u32 = 0xFF55_55FF;

pub(super) fn tree_lines(it: &Tree) -> Vec<(String, u32)> {
    let of = |at: usize| called(it.genes().active(at));
    let (one, two) = (it.species(), it.hidden_species());
    let mut lines = Vec::new();
    if one.uid != two.uid {
        lines.push((format!("{}-{} Hybrid", one.name, two.name), BLUE));
    }
    let girth = it.girth();
    lines.push((
        format!("S: {}, M: {}", of(wood::FERTILITY), of(wood::MATURATION)),
        YELLOW,
    ));
    lines.push((
        format!("H: {}, G: {girth}x{girth}", of(wood::HEIGHT)),
        0xFFFF_55FF,
    ));
    lines.push((
        format!("Y: {}, S: {}", of(wood::YIELD), of(wood::SAPPINESS)),
        WHITE,
    ));
    if it.genes().flag(wood::FIREPROOF) {
        lines.push(("Fireproof".into(), RED));
    }
    if it.genes().name(wood::FRUITS) != "fruitNone" {
        let colour = if it.fruit().is_some() { GREEN } else { GREY };
        lines.push((format!("F: {}", of(wood::FRUITS)), colour));
    }
    lines
}

pub(super) fn butterfly_lines(it: &Butterfly) -> Vec<(String, u32)> {
    let of = |at: usize| called(it.genes().active(at));
    let (one, two) = (it.species(), it.hidden_species());
    let mut lines = Vec::new();
    if one.uid != two.uid {
        lines.push((format!("Hybrid: {}-{}", one.name, two.name), BLUE));
    }
    if it.mate.is_some() {
        lines.push(("FECUNDATED".into(), RED));
    }
    lines.push((of(fly::SIZE), YELLOW));
    lines.push((of(fly::SPEED), 0xFF00_AA00));
    lines.push((format!("{} Life", of(fly::LIFESPAN)), GREY));
    let heat = one.temperature.title();
    let wet = one.humidity.title();
    lines.push((format!("T: {heat} / {}", of(fly::HEAT_TOLERANCE)), GREEN));
    lines.push((format!("H: {wet} / {}", of(fly::WET_TOLERANCE)), GREEN));
    let active = match (it.genes().flag(fly::NOCTURNAL), one.nocturnal) {
        (true, true) => "Nocturnal, Diurnal",
        (true, false) => "Diurnal, Nocturnal",
        (false, true) => "Nocturnal",
        (false, false) => "Diurnal",
    };
    lines.push((active.into(), RED));
    if it.genes().flag(fly::TOLERANT_FLYER) {
        lines.push(("Tolerant Flyer".into(), WHITE));
    }
    lines
}

fn yes(on: bool) -> String {
    if on { "Yes" } else { "No" }.to_string()
}

fn word(gene: &Allele) -> String {
    match gene.value {
        Value::Int(n) => n.to_string(),
        Value::Bool(on) => yes(on),
        _ => called(gene),
    }
}

fn rows(
    page: &mut Page,
    top: f32,
    genes: impl Fn(usize) -> [&'static Allele; 2],
    list: &[(&str, usize)],
    word: impl Fn(usize, &Allele) -> String,
) {
    for (&(name, at), line) in list.iter().zip(0..) {
        let values = genes(at).map(|gene| (word(at, gene), shade(gene)));
        row(page, top + 12.0 * line as f32, name, values);
    }
}

fn metabolism(n: i32) -> &'static str {
    match n {
        19.. => "Highest",
        16.. => "Higher",
        13.. => "High",
        10.. => "Average",
        7.. => "Slow",
        4.. => "Slower",
        _ => "Slowest",
    }
}

pub(super) fn draw_butterfly(host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
    let found = shown(host, |held| butterfly(held).filter(|it| it.analyzed));
    let origin = event.origin;
    if let Some((3, it)) = &found {
        let species = it.species();
        for (list, line) in [(species.loot, 24.0), (species.caterpillar_loot, 84.0)] {
            let items = list.iter().map(|&(item, _)| item);
            icons(host, &mut *event.draw, origin, line, items);
        }
    }
    let mut page = sheet(event.draw, origin);
    match found {
        Some((4, _)) => evolution(&mut page, &[]),
        Some((6, it)) => {
            let species = it.species();
            classification(
                &mut page,
                Root::Butterflies,
                species.branch,
                species.binomial,
            );
        }
        Some((1, it)) => butterfly_life(&mut page, &it),
        Some((2, it)) => butterfly_climate(&mut page, &it),
        Some((3, _)) => {
            page.text("Possible Butterfly Loot:", [12.0, 12.0], WHITE);
            page.text("Possible Caterpillar Loot:", [12.0, 72.0], WHITE);
        }
        _ => overview(
            &mut page,
            "FLUTTERLYZER",
            "Supply butterfly and provide honey or",
            "honeydew as a pacifier.",
        ),
    }
}

fn butterfly_life(page: &mut Page, it: &Butterfly) {
    headings(page);
    let genes = |at| [it.genes().active(at), it.genes().inactive(at)];
    let [active, inactive] = genes(fly::SPECIES);
    let names = [
        (it.species().name.to_string(), shade(active)),
        (it.hidden_species().name.to_string(), shade(inactive)),
    ];
    row(page, 36.0, "Species", names);
    let list = [
        ("Size", fly::SIZE),
        ("Lifespan", fly::LIFESPAN),
        ("Production", fly::SPEED),
        ("Metabolism", fly::METABOLISM),
        ("Fertility", fly::FERTILITY),
        ("Flower Type", fly::FLOWERS),
        ("Effect", fly::EFFECT),
    ];
    rows(page, 48.0, genes, &list, |at, gene| match gene.value {
        Value::Int(n) if at == fly::METABOLISM => metabolism(n).to_string(),
        _ => word(gene),
    });
}

fn butterfly_climate(page: &mut Page, it: &Butterfly) {
    headings(page);
    let genes = |at| [it.genes().active(at), it.genes().inactive(at)];
    let species = it.species();
    let shades = genes(fly::SPECIES).map(shade);
    let tolerance = |at| genes(at).map(|gene| (format!("({})", called(gene)), shade(gene)));

    let heat = shades.map(|colour| (species.temperature.title().to_string(), colour));
    let wet = shades.map(|colour| (species.humidity.title().to_string(), colour));
    row(page, 24.0, "Climate", heat);
    row(page, 36.0, "  Tolerance", tolerance(fly::HEAT_TOLERANCE));
    row(page, 48.0, "Humidity", wet);
    row(page, 60.0, "  Tolerance", tolerance(fly::WET_TOLERANCE));
    let both = [species, it.hidden_species()];
    let night = genes(fly::NOCTURNAL).map(|gene| gene.value == Value::Bool(true));
    let diurnal = [0, 1].map(|i| (yes(night[i] || !both[i].nocturnal), RECESSIVE));
    let nocturnal = [0, 1].map(|i| (yes(night[i] || both[i].nocturnal), RECESSIVE));
    row(page, 80.0, "Diurnal", diurnal);
    row(page, 92.0, "Nocturnal", nocturnal);
    let list = [
        ("Tolerant Flyer", fly::TOLERANT_FLYER),
        ("Fireproof", fly::FIRE_RESIST),
    ];
    rows(page, 104.0, genes, &list, |_, gene| word(gene));
}

pub(super) fn draw_tree(host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
    let found = shown(host, |held| tree(held).filter(|it| it.analyzed));
    let origin = event.origin;
    if let Some((3, it)) = &found
        && let Some(fruit) = it.fruit()
    {
        let items = std::iter::once(fruit.item);
        icons(host, &mut *event.draw, origin, 24.0, items);
    }
    let mut crosses = Vec::new();
    if let Some((4, it)) = &found {
        let own = [it.species().uid, it.hidden_species().uid];
        crosses = cells(host, Root::Trees, own);
        emblems(host, &mut *event.draw, origin, &crosses);
    }
    let mut page = sheet(event.draw, origin);
    match found {
        Some((4, _)) => evolution(&mut page, &crosses),
        Some((6, it)) => {
            let species = it.species();
            classification(&mut page, Root::Trees, species.branch, species.binomial);
        }
        Some((1, it)) => tree_life(&mut page, &it),
        Some((2, it)) => tree_growth(&mut page, &it),
        Some((3, _)) => {
            page.text("Possible Produce:", [12.0, 12.0], WHITE);

            page.text("Possible Specialty:", [12.0, 72.0], WHITE);
        }
        _ => overview(
            &mut page,
            "TREEALYZER",
            "Supply sapling and provide honey or",
            "honeydew as catalyst.",
        ),
    }
}

fn tree_life(page: &mut Page, it: &Tree) {
    headings(page);
    let genes = |at| [it.genes().active(at), it.genes().inactive(at)];
    let [active, inactive] = genes(wood::SPECIES);
    let names = [
        (it.species().name.to_string(), shade(active)),
        (it.hidden_species().name.to_string(), shade(inactive)),
    ];
    row(page, 36.0, "Species", names);
    let list = [
        ("Saplings", wood::FERTILITY),
        ("Matures", wood::MATURATION),
        ("Height", wood::HEIGHT),
        ("Girth", wood::GIRTH),
        ("Yield", wood::YIELD),
        ("Sappiness", wood::SAPPINESS),
        ("Fireproof", wood::FIREPROOF),
        ("Effect", wood::EFFECT),
    ];
    rows(page, 48.0, genes, &list, |at, gene| match gene.value {
        Value::Int(n) if at == wood::GIRTH => format!("{n}x{n}"),
        _ => word(gene),
    });
}

fn tree_growth(page: &mut Page, it: &Tree) {
    headings(page);
    let genes = |at| [it.genes().active(at), it.genes().inactive(at)];
    let both = [it.species(), it.hidden_species()];
    let shades = genes(wood::SPECIES).map(shade);
    let plant = |gene: &Allele| gene.uid.trim_start_matches("plantType").to_string();
    rows(page, 36.0, genes, &[("Growth", wood::GROWTH)], |_, gene| {
        called(gene)
    });

    let soil = [0, 1].map(|i| {
        let own = Genes::of(both[i].uid);
        (plant(own.active(wood::PLANT)), shades[i])
    });
    row(page, 48.0, "Soil", soil);
    rows(
        page,
        60.0,
        genes,
        &[("Tolerates", wood::PLANT)],
        |_, gene| plant(gene),
    );
    let families = |i: usize| {
        let names = both[i].families.iter().map(|family| format!("{family:?}"));
        (names.collect::<Vec<_>>().join(", "), shades[i])
    };
    row(page, 72.0, "Supports", [families(0), families(1)]);
    let fruits = genes(wood::FRUITS);
    let found = fruits.map(|gene| {
        FRUITS
            .iter()
            .find(|fruit| Value::Name(fruit.uid) == gene.value)
    });
    let name = |i: usize| {
        let uid = fruits[i].uid.trim_start_matches("fruit");
        (uid.to_string(), shade(fruits[i]))
    };
    row(page, 96.0, "Fruits", [name(0), name(1)]);
    let family = |i: usize| {
        let name = found[i].map_or_else(String::new, |fruit| format!("{:?}", fruit.family));
        (name, shade(fruits[i]))
    };
    row(page, 108.0, "Family", [family(0), family(1)]);
}
