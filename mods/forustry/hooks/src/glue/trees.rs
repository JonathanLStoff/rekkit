use super::{bees_book, butterflies};
use fo::butterflies::Butterfly;
use fo::genetics::climate::{self, Humidity, Temperature};
use fo::genetics::unit;
use fo::trees::shapes::{Axis, Side as Way, Site};
use fo::trees::{self, Ground, Growth, Hanging, Leaf, Look, Sprout, Tree, shapes, slot};
use mod_api::*;
use rekkit_core::util::XorShift64;
use rekkit_hooks::{Game, Stack, component_text, machine};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

pub const LEAVES: &str = "forustry:leaves";
const PLANTED: &str = "forustry:sapling_ge";
const POD: &str = "forustry:fruit_pod";
const SAPLING: &str = "forustry:sapling";
const POLLEN: &str = "forustry:pollen_fertile";
const SCOOP: &str = "forustry:scoop";

const NATURALIST_HATS: [&str; 2] = ["forustry:spectacles", "forustry:apiarist_hat"];
const GRAFTERS: [&str; 2] = ["forustry:grafter", "forustry:grafter_proven"];
const TREE: &str = "tree";
const CUSTOM_DATA: &str = "minecraft:custom_data";
const MODEL: &str = "minecraft:custom_model_data";
const NAME: &str = "minecraft:item_name";
const VANILLA_LOGS: [&str; 6] = ["oak", "dark_oak", "birch", "spruce", "jungle", "acacia"];
const AROUND: [([i32; 3], &str); 4] = [
    ([0, 0, -1], "north"),
    ([0, 0, 1], "south"),
    ([-1, 0, 0], "west"),
    ([1, 0, 0], "east"),
];

const REACH: i32 = 4;
const SPREAD: i32 = 8;

#[derive(Clone, Copy, PartialEq)]
enum Act {
    Tick,
    Meal,

    Check,

    Log,
}

static ACTS: Mutex<Vec<(String, [i32; 3], Act)>> = Mutex::new(Vec::new());

static EYE: AtomicBool = AtomicBool::new(false);

fn note(dimension: &str, pos: BlockPos, act: Act) {
    if let Ok(mut acts) = ACTS.lock() {
        acts.push((dimension.to_string(), [pos.x, pos.y, pos.z], act));
    }
}

pub fn register(r: &mut dyn Registrar) {
    for name in ["leaves", "sapling_ge", "fruit_pod"] {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, Plant) {
            log::error!("forustry:{name}: {error:?}");
        }
    }
    let own = trees::SPECIES
        .iter()
        .flat_map(|species| [species.log, species.fireproof_log]);
    let mut logs: Vec<String> = own.map(str::to_string).collect();
    logs.extend(VANILLA_LOGS.map(|wood| format!("minecraft:{wood}_log")));
    logs.sort();
    logs.dedup();
    for log in logs {
        let block = r.block_key(&log);
        r.block_part(block, Trunk);
    }
    for (id, item) in [(SAPLING, Germling::Sapling), (POLLEN, Germling::Pollen)] {
        let key = r.item_key(id);
        r.item_part(key, item);
    }
}

pub fn tints(event: &mut RegisterBlockTintSourcesEvent<'_>) {
    let layers = vec![
        TintLayer::Source(Arc::new(Green)),
        TintLayer::Source(Arc::new(Ripe)),
    ];
    event.sources.register(layers, vec![LEAVES.into()]);
}

pub fn client_tick(host: &mut dyn ClientHost) {
    const SIGHT: i32 = 128;
    let worn = host.local_equipment(EquipmentSlot::Head);
    let sees = worn.is_some_and(|worn| NATURALIST_HATS.contains(&&*worn.item().id(&*host)));
    if EYE.swap(sees, Ordering::Relaxed) == sees {
        return;
    }
    let player = host.local_player().map(|player| player.entity());
    if let Some(at) = player.and_then(|player| player.position(&*host)) {
        let at = at.map(|c| c as i32);
        let _ = host.remesh_sections(at.map(|c| c - SIGHT), at.map(|c| c + SIGHT));
    }
}

struct Green;

impl BlockTintSource for Green {
    fn color(&self, state: &BlockState, metadata: &dyn BlockMetadata) -> u32 {
        let of = |name: &str| state.property(metadata, name).ok().flatten();
        let species = trees::of_state(of("species").unwrap_or("oak"));
        let look = of("look");
        let mixed = |change: fn(u32) -> u32| {
            [16, 8, 0].iter().fold(0, |sum, shift| {
                sum | change(species.colour >> shift & 255).min(255) << shift
            })
        };
        let rgb = match look {
            Some("mated") if EYE.load(Ordering::Relaxed) => species.mated,
            Some("nursing") => mixed(|part| part * 3 / 2),

            Some("dead") => {
                let part = |shift: u32, more: u32| {
                    ((species.colour >> shift & 255) + more).min(255) << shift
                };
                part(16, 92) | part(8, 61) | part(0, 0)
            }
            _ => species.colour,
        };
        0xFF00_0000 | rgb
    }
}

struct Ripe;

impl BlockTintSource for Ripe {
    fn color(&self, state: &BlockState, metadata: &dyn BlockMetadata) -> u32 {
        let shown = state.property(metadata, "fruit").ok().flatten();
        let colour = shown.and_then(|shown| {
            let (name, step) = shown.split_at_checked(shown.len().checked_sub(1)?)?;
            let fruit = trees::FRUITS
                .iter()
                .find(|fruit| fruit_state(fruit.uid) == name)?;
            let step: u32 = step.parse().ok()?;
            Some(fruit.colour((step.max(1) - 1) * fruit.period / 3))
        });
        0xFF00_0000 | colour.unwrap_or(0xFF_FFFF)
    }
}

fn fruit_state(uid: &str) -> String {
    uid.trim_start_matches("fruit").to_lowercase()
}

pub fn dice(game: &Game, [x, y, z]: [i32; 3]) -> XorShift64 {
    static THROWN: AtomicU64 = AtomicU64::new(1);
    let nth = THROWN.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
    let place = (x as u64) << 40 ^ (z as u64) << 16 ^ y as u64;
    super::rolls((nth ^ place ^ game.game_time() as u64).max(1))
}

pub fn tree_item(item: &str, tree: &Tree, count: u32) -> Stack {
    let species = tree.species();
    let title = match item {
        SAPLING => format!("{} Sapling", species.name),
        POLLEN => format!("{} Pollen", species.name),
        _ => format!("{} Leaves", species.name),
    };
    let mut data = Compound::default();
    machine::put(&mut data, TREE, tree);
    let mut model = Compound::default();
    let picture = Tag::String(species.state().as_str().into());
    model.insert("strings".into(), Tag::List(vec![picture]));
    if item != SAPLING {
        model.insert(
            "colors".into(),
            Tag::List(vec![Tag::Int(species.colour as i32)]),
        );
    }
    let mut all = Compound::default();
    all.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    all.insert(MODEL.into(), Tag::Compound(model));
    all.insert(NAME.into(), Tag::String(title.as_str().into()));
    Stack {
        item: item.into(),
        count,
        damage: 0,
        extra: component_text::write(&all),
    }
}

pub fn tree_in(stack: &Stack) -> Option<Tree> {
    match component_text::read(stack.extra.as_deref()?)?.get(&CUSTOM_DATA.into())? {
        Tag::Compound(data) => machine::get(data, TREE),
        _ => None,
    }
}

fn add([x, y, z]: [i32; 3], [dx, dy, dz]: [i32; 3]) -> [i32; 3] {
    [x + dx, y + dy, z + dz]
}

fn is_open(game: &Game, pos: [i32; 3]) -> bool {
    let state = game.level.block_state(&*game.host, pos);
    let states = game.host.block_states();
    state.and_then(|state| states.replaceable(state)) == Some(true)
}

fn is_air(game: &Game, pos: [i32; 3]) -> bool {
    matches!(
        game.native_block(pos).as_str(),
        "minecraft:air" | "minecraft:cave_air"
    )
}

fn in_tag(game: &Game, pos: [i32; 3], tag: &str) -> bool {
    let key = game.level.block(&*game.host, pos);
    key.is_some_and(|key| game.host.block_in_tag(key, tag) == Some(true))
}

pub fn weather(game: &Game, pos: [i32; 3]) -> (f32, f32) {
    let biome = game.level.biome_at(&*game.host, pos);
    biome.map_or((0.5, 0.5), |id| climate::of_biome(&id))
}

pub fn climate_at(game: &Game, pos: [i32; 3]) -> (Temperature, Humidity) {
    if super::bees_world::hellish(game, pos) {
        return (Temperature::Hellish, Humidity::Arid);
    }
    let biome = game.level.biome_at(&*game.host, pos);
    let (heat, rain) = biome.map_or((0.5, 0.5), |id| climate::of_biome_at(&id, pos[1]));
    (Temperature::of(heat), Humidity::of(rain))
}

fn holds(game: &Game, pos: [i32; 3], tree: &Tree) -> bool {
    let id = game.native_block(pos);
    in_tag(game, pos, "minecraft:dirt")
        || matches!(
            id.as_str(),
            "minecraft:grass_block" | "minecraft:farmland" | "forustry:soil_humus"
        )
        || (tree.likes_sand() && in_tag(game, pos, "minecraft:sand"))
}

struct Spot<'a, 'b> {
    game: &'a Game<'b>,
    pos: [i32; 3],
}

impl Ground for Spot<'_, '_> {
    fn is_open(&self, at: [i32; 3]) -> bool {
        is_open(self.game, at)
    }

    fn light(&self, at: [i32; 3]) -> i32 {
        let (block, sky) = self.game.native_light(at);
        let day = (0..13_000).contains(&self.game.native_day_time().rem_euclid(24_000));

        i32::from(block).max(i32::from(sky) - if day { 0 } else { 11 })
    }

    fn climate(&self) -> (f32, f32) {
        weather(self.game, self.pos)
    }

    fn sapling(&self, at: [i32; 3]) -> Option<&'static str> {
        if self.game.native_block(at) != PLANTED {
            return None;
        }
        let species = self.game.native_block_property(at, "species")?;
        Some(trees::of_state(&species).uid)
    }
}

fn kept<T: serde::de::DeserializeOwned>(game: &Game, pos: [i32; 3]) -> Option<T> {
    let entity = game.host.block_entity(game.level, pos)?;
    machine::load(&entity.data(&*game.host)?)
}

fn keep<T: serde::Serialize>(game: &mut Game, pos: [i32; 3], what: &T) {
    game.native_with_mod_block_entity(pos, |entity| machine::store(&mut entity.nbt, what));
}

pub fn leaf_at(game: &Game, pos: [i32; 3]) -> Option<Leaf> {
    if game.native_block(pos) != LEAVES {
        return None;
    }
    kept(game, pos)
}

pub(crate) fn fruit_at(game: &Game, pos: [i32; 3]) -> Option<bool> {
    if game.native_block(pos) == POD {
        return Some(stage(game, pos) >= 2);
    }
    let leaf = leaf_at(game, pos).filter(|leaf| !leaf.plain)?;
    let ripe = leaf
        .fruit()
        .is_some_and(|fruit| leaf.ripe * 10 >= fruit.period * 9);
    Some(ripe)
}

pub fn set_leaf(game: &mut Game, pos: [i32; 3], leaf: &Leaf) {
    let look = match leaf.look() {
        Look::Usual => "usual",
        Look::Mated => "mated",
        Look::Dead => "dead",
        Look::Nursing => "nursing",
    };
    let fruit = leaf.shows();
    let fruit = fruit.map_or("none".into(), |(fruit, step)| {
        format!("{}{step}", fruit_state(fruit.uid))
    });
    let species = leaf.tree.species().state();
    let states = [
        ("species", species.as_str()),
        ("look", look),
        ("fruit", fruit.as_str()),
    ];
    if game.native_block(pos) == LEAVES {
        for (key, value) in states {
            game.native_set_block_property(pos, key, value);
        }
    } else if !game.set_block_with(pos, LEAVES, &states) {
        return;
    }
    keep(game, pos, leaf);
}

pub(crate) fn pollinate(game: &mut Game, pos: [i32; 3], pollen: &Tree) -> bool {
    let Some(mut leaf) = nursery(game, pos).filter(|leaf| leaf.takes(pollen)) else {
        return false;
    };
    leaf.tree.mate = Some(pollen.genome.clone());
    set_leaf(game, pos, &leaf);
    true
}

pub(crate) fn pollen_at(game: &mut Game, pos: [i32; 3]) -> Option<Tree> {
    let leaf = nursery(game, pos).filter(|leaf| !leaf.plain)?;
    Some(Tree {
        mate: None,
        ..leaf.tree
    })
}

pub fn nursery(game: &mut Game, pos: [i32; 3]) -> Option<Leaf> {
    let id = game.native_block(pos);
    if id == LEAVES {
        return kept(game, pos);
    }
    let kind = trees::of_vanilla(&id).filter(|_| id.ends_with("_leaves"))?;
    let grown = game.native_block_property(pos, "persistent").as_deref() == Some("false");
    grown.then(|| Leaf::new(Tree::of(kind)))
}

pub(crate) fn pick_fruit(game: &mut Game, pos: [i32; 3]) -> Vec<Stack> {
    let got = if game.native_block(pos) == POD {
        let stage = stage(game, pos);
        let hanging: Option<Hanging> = kept(game, pos);
        game.native_set_block_property(pos, "age", "0");
        hanging.and_then(|hanging| hanging.harvest(stage))
    } else {
        let mut rng = dice(game, pos);
        leaf_at(game, pos).and_then(|mut leaf| {
            let got = leaf.pick(&mut rng);
            set_leaf(game, pos, &leaf);
            got
        })
    };
    got.map(|(item, count)| plain(item, count))
        .into_iter()
        .collect()
}

pub fn plain(item: &str, count: u32) -> Stack {
    Stack {
        item: item.into(),
        count,
        damage: 0,
        extra: None,
    }
}

fn leaf_drops(
    game: &mut Game,
    pos: [i32; 3],
    leaf: &mut Leaf,
    modifier: f32,
    breaker: Option<u128>,
) -> Vec<Stack> {
    if leaf.plain {
        return Vec::new();
    }
    let mut rng = dice(game, pos);
    let climate = climate_at(game, pos);

    let known = breaker
        .filter(|_| leaf.tree.mate.is_some())
        .map(|breaker| bees_book::memorised(&*game.host, breaker))
        .unwrap_or_default();
    let helps = |m: &trees::Mutation| known.contains(&bees_book::line(m.parents, m.result));
    let sapling = leaf.tree.saplings(&mut rng, climate, &helps, modifier);
    let mut drops: Vec<_> = sapling
        .iter()
        .map(|tree| tree_item(SAPLING, tree, 1))
        .collect();
    drops.extend(leaf.pick(&mut rng).map(|(item, count)| plain(item, count)));
    drops
}

fn is_held(game: &Game, pos: [i32; 3]) -> bool {
    let mut seen = std::collections::HashSet::from([pos]);
    let mut edge = vec![pos];
    for _ in 0..SPREAD {
        let mut next = Vec::new();
        for at in edge {
            for step in [
                [1, 0, 0],
                [-1, 0, 0],
                [0, 1, 0],
                [0, -1, 0],
                [0, 0, 1],
                [0, 0, -1],
            ] {
                let to = add(at, step);
                let near = (0..3).all(|axis| (to[axis] - pos[axis]).abs() <= REACH);
                if !near || !seen.insert(to) {
                    continue;
                }
                if in_tag(game, to, "minecraft:logs") {
                    return true;
                }
                if in_tag(game, to, "minecraft:leaves") {
                    next.push(to);
                }
            }
        }
        edge = next;
    }
    false
}

fn tick_leaf(game: &mut Game, pos: [i32; 3]) {
    let Some(mut leaf) = leaf_at(game, pos) else {
        return;
    };
    if leaf.plain {
        return;
    }
    let before = leaf.clone();
    if leaf.loose {
        if !is_held(game, pos) {
            game.set_block(pos, "minecraft:air");
            loosen(game, pos, 1);
            for stack in leaf_drops(game, pos, &mut leaf, 1.0, None) {
                game.pop_resource(pos, stack);
            }
            return;
        }
        leaf.loose = false;
    }
    let mut rng = dice(game, pos);

    if unit(&mut rng) <= 0.1 {
        let genes = leaf.tree.genes();
        let (sappiness, given) = (genes.float(slot::SAPPINESS), genes.float(slot::YIELD));
        butterflies::from_leaf(game, pos, &mut rng, sappiness, given);
        let room = !butterflies::crowded(game);
        let grown = leaf.tick(&mut rng, |guest| {
            room && butterflies::can_fly(game, pos, guest)
        });
        if let Some(grown) = grown {
            butterflies::hatch(game, pos, &grown);
            leaf.caterpillar = None;
            leaf.matured = 0;
        }
    }
    if leaf != before {
        set_leaf(game, pos, &leaf);
    }
}

pub fn nurse(game: &mut Game, pos: [i32; 3], guest: &Butterfly) -> bool {
    let free = |leaf: &Leaf| !leaf.plain && !leaf.is_dead() && leaf.caterpillar.is_none();
    let Some(mut leaf) = nursery(game, pos).filter(free) else {
        return false;
    };
    leaf.caterpillar = Some(guest.clone());
    leaf.matured = 0;
    set_leaf(game, pos, &leaf);
    true
}

fn loosen(game: &mut Game, [x, y, z]: [i32; 3], reach: i32) {
    let near = |c: i32| c - reach..=c + reach;
    let cells = near(x).flat_map(|x| near(y).flat_map(move |y| near(z).map(move |z| [x, y, z])));
    for pos in cells {
        if let Some(mut leaf) = leaf_at(game, pos).filter(|leaf| !leaf.plain && !leaf.loose) {
            leaf.loose = true;
            keep(game, pos, &leaf);
        }
    }
}

struct Builder<'a, 'b> {
    game: &'a mut Game<'b>,
    pos: [i32; 3],
    tree: Tree,
    rng: XorShift64,
}

impl Site for Builder<'_, '_> {
    fn is_air(&self, at: [i32; 3]) -> bool {
        is_air(self.game, add(self.pos, at))
    }

    fn is_open(&self, at: [i32; 3]) -> bool {
        is_open(self.game, add(self.pos, at))
    }

    fn log(&mut self, at: [i32; 3], axis: Axis) {
        let axis = match axis {
            Axis::X => "x",
            Axis::Y => "y",
            Axis::Z => "z",
        };
        let log = self.tree.log();
        self.game
            .set_block_with(add(self.pos, at), log, &[("axis", axis)]);
    }

    fn leaf(&mut self, at: [i32; 3]) {
        let leaf = Leaf::new(Tree {
            analyzed: false,
            mate: None,
            ..self.tree.clone()
        });
        set_leaf(self.game, add(self.pos, at), &leaf);
    }

    fn vine(&mut self, at: [i32; 3], side: Way) {
        let side = match side {
            Way::North => "north",
            Way::South => "south",
            Way::West => "west",
            Way::East => "east",
        };
        let at = add(self.pos, at);
        self.game
            .set_block_with(at, "minecraft:vine", &[(side, "true")]);
    }

    fn pod(&mut self, at: [i32; 3]) {
        if self.tree.sappy(&mut self.rng) {
            hang(self.game, add(self.pos, at), &self.tree);
        }
    }
}

fn bears(game: &Game, pos: [i32; 3]) -> bool {
    let id = game.native_block(pos);
    id == "minecraft:jungle_log"
        || (!id.starts_with("minecraft:") && in_tag(game, pos, "minecraft:logs"))
}

fn hang(game: &mut Game, pos: [i32; 3], tree: &Tree) -> bool {
    let Some(fruit) = tree.pod() else {
        return false;
    };
    let Growth::Pod { block } = fruit.growth else {
        return false;
    };
    let side = AROUND.iter().find(|(step, _)| bears(game, add(pos, *step)));
    let Some((_, side)) = side else {
        return false;
    };
    if block != POD {
        return game.set_block_with(pos, block, &[("facing", side)]);
    }
    let kind = fruit_state(fruit.uid);
    let placed = game.set_block_with(pos, POD, &[("facing", side), ("kind", &kind)]);
    if placed {
        let sappiness = tree.genes().float(slot::SAPPINESS);
        keep(
            game,
            pos,
            &Hanging {
                fruit: fruit.uid.into(),
                sappiness,
            },
        );
    }
    placed
}

fn rise(game: &Game, pos: [i32; 3], tree: &Tree, rng: &mut XorShift64) -> Option<i32> {
    let height = shapes::height(tree.species().uid, tree.genes().float(slot::HEIGHT), rng);
    tree.can_grow(&Spot { game, pos }, pos, height)
        .then_some(height)
}

fn wants_meal(game: &mut Game, pos: [i32; 3]) -> bool {
    let Some(sprout) = kept::<Sprout>(game, pos) else {
        return false;
    };
    let mut rng = dice(game, pos);
    sprout.ticks < sprout.tree.maturity() || rise(game, pos, &sprout.tree, &mut rng).is_some()
}

fn grow(game: &mut Game, pos: [i32; 3], tree: &Tree) -> bool {
    let mut rng = dice(game, pos);
    let Some(height) = rise(game, pos, tree, &mut rng) else {
        return false;
    };
    let modifier = tree.genes().float(slot::HEIGHT);
    let uid = tree.species().uid;
    let own = dice(game, pos);
    let mut site = Builder {
        game,
        pos,
        tree: tree.clone(),
        rng: own,
    };
    let pods = tree.pod().is_some();

    let girth = tree.girth();
    for x in 0..girth {
        for z in 0..girth {
            let at = [x - (girth - 1) / 2, 0, z - (girth - 1) / 2];
            site.game.set_block(add(pos, at), "minecraft:air");
        }
    }
    shapes::build(
        uid,
        &mut site,
        &mut rng,
        height,
        tree.girth(),
        modifier,
        pods,
    );
    true
}

fn tick_sapling(game: &mut Game, pos: [i32; 3], meal: bool) {
    let Some(mut sprout) = kept::<Sprout>(game, pos) else {
        return;
    };
    let maturity = sprout.tree.maturity();
    if !meal {
        sprout.ticks += 1;
    }
    if sprout.ticks < maturity {
        if meal {
            sprout.ticks = maturity;
        }
    } else if grow(game, pos, &sprout.tree) {
        return;
    }
    keep(game, pos, &sprout);
}

fn plant(game: &mut Game, pos: [i32; 3], tree: &Tree) -> bool {
    let species = tree.species().state();
    let placed = game.set_block_with(pos, PLANTED, &[("species", &species)]);
    if placed {
        keep(
            game,
            pos,
            &Sprout {
                tree: tree.clone(),
                ticks: 0,
            },
        );
    }
    placed
}

fn stage(game: &Game, pos: [i32; 3]) -> u32 {
    let age = game.native_block_property(pos, "age");
    age.and_then(|age| age.parse().ok()).unwrap_or(0)
}

fn hangs(game: &Game, pos: [i32; 3]) -> bool {
    let facing = game.native_block_property(pos, "facing");
    let step = AROUND
        .iter()
        .find(|(_, side)| Some(*side) == facing.as_deref());
    step.is_some_and(|(step, _)| bears(game, add(pos, *step)))
}

fn tick_pod(game: &mut Game, pos: [i32; 3], meal: bool) {
    let stage = stage(game, pos);
    let Some(hanging) = kept::<Hanging>(game, pos).filter(|_| stage < 2) else {
        return;
    };
    if meal || unit(&mut dice(game, pos)) <= hanging.sappiness {
        game.native_set_block_property(pos, "age", &(stage + 1).to_string());
    }
}

fn fall(game: &mut Game, pos: [i32; 3]) {
    let id = game.native_block(pos);
    let drop = if id == PLANTED {
        let sprout: Option<Sprout> = kept(game, pos);
        let Some(sprout) = sprout.filter(|s| !holds(game, add(pos, [0, -1, 0]), &s.tree)) else {
            return;
        };
        Some(tree_item(SAPLING, &sprout.tree, 1))
    } else if id == POD && !hangs(game, pos) {
        pick_fruit(game, pos).pop()
    } else {
        return;
    };
    game.set_block(pos, "minecraft:air");
    if let Some(drop) = drop {
        game.pop_resource(pos, drop);
    }
}

pub fn server_tick(host: &mut dyn ServerHost) {
    let acts = ACTS
        .lock()
        .map(|mut acts| std::mem::take(&mut *acts))
        .unwrap_or_default();
    for (dimension, pos, act) in acts {
        let Some(level) = host.level(&dimension) else {
            continue;
        };
        let game = &mut Game::at(host, level);
        let id = game.native_block(pos);
        match (act, id.as_str()) {
            (Act::Log, _) => loosen(game, pos, REACH),
            (Act::Check, _) => fall(game, pos),
            (Act::Tick, LEAVES) => tick_leaf(game, pos),
            (Act::Meal, LEAVES) => {
                if let Some(mut leaf) = leaf_at(game, pos)
                    && let Some(fruit) = leaf.fruit()
                {
                    leaf.ripe = fruit.period;
                    set_leaf(game, pos, &leaf);
                }
            }
            (Act::Tick, PLANTED) => {
                fall(game, pos);
                if unit(&mut dice(game, pos)) <= 0.1 {
                    tick_sapling(game, pos, false);
                }
            }
            (Act::Meal, PLANTED) => tick_sapling(game, pos, true),
            (Act::Tick | Act::Meal, POD) => {
                fall(game, pos);
                tick_pod(game, pos, act == Act::Meal);
            }
            _ => {}
        }
    }
}

pub fn forget() {
    if let Ok(mut acts) = ACTS.lock() {
        acts.clear();
    }
}

struct Trunk;

#[mod_api::horizon_part]
impl BlockPart for Trunk {
    fn on_block_state_change(&self, level: LevelSide, event: &mut OnBlockStateChangeEvent) {
        if matches!(level, LevelSide::Server(_)) && event.old.block() != event.new.block() {
            note(event.dimension.key().id(), event.pos, Act::Log);
        }
    }
}

struct Plant;

#[mod_api::horizon_part]
impl BlockEntityPart for Plant {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }
}

#[mod_api::horizon_part]
impl BlockPart for Plant {
    fn random_tick(&self, _: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        note(event.dimension.key().id(), event.pos, Act::Tick);
        Flow::Cancel
    }

    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        note(event.dimension.key().id(), event.pos, Act::Check);
    }

    fn is_valid_bonemeal_target(
        &self,
        level: LevelSide,
        event: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        let level: &dyn LevelHost = match level {
            LevelSide::Server(level) => level,
            LevelSide::Client(level) => level,
        };
        let BlockPos { x, y, z } = event.pos;
        if level.state_property(event.state, "look").is_some()
            && let Some(nbt) = level.block_entity_data_at([x, y, z])
            && let Some(leaf) = machine::load::<Leaf>(&nbt)
        {
            return Some(leaf.fruit().is_some() && !leaf.is_ripe());
        }
        let fruit = level.state_property(event.state, "fruit");
        let age = level.state_property(event.state, "age");
        Some(fruit.is_none_or(|fruit| fruit != "none" && !fruit.ends_with('4')) && age != Some("2"))
    }

    fn is_bonemeal_success(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut IsBonemealSuccessEvent,
    ) {
        let sapling = host.state_property(event.state, "fruit").is_none()
            && host.state_property(event.state, "age").is_none();
        let Some(mut random) = host.random() else {
            return;
        };
        let roll = random.next_int_bound(100).unwrap_or(0);
        host.set_random(random);
        event.success = !sapling || roll < 45;
    }

    fn perform_bonemeal(&self, _: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent) {
        note(event.dimension.key().id(), event.pos, Act::Meal);
    }

    fn fire_odds(&self, level: &dyn LevelHost, event: &mut FireOddsEvent) -> Option<(i32, i32)> {
        level.state_property(event.state, "look")?;
        let spread = match event.face {
            Direction::Down => 20,
            Direction::Up => 5,
            _ => 10,
        };
        Some((spread, 60))
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let game = &mut Game::at(host, event.level);
        if game.native_block(event.pos) != LEAVES {
            return;
        }
        let tree = event
            .stack
            .map(|stack| game.stack(stack))
            .and_then(|stack| tree_in(&stack));
        let tree = tree.unwrap_or_else(|| Tree::of("treeOak"));
        let leaf = Leaf {
            plain: true,
            ..Leaf::new(Tree::of(tree.species().uid))
        };
        set_leaf(game, event.pos, &leaf);
    }

    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let game = &mut Game::new(host)?.with_player(event.player, event.tool);
        if game.is_creative() {
            return None;
        }
        let pos = event.pos;
        let tool = game
            .held()
            .map(|held| held.item.clone())
            .unwrap_or_default();
        let drops = match game.native_block(pos).as_str() {
            LEAVES => {
                let grafter = GRAFTERS.contains(&tool.as_str());
                let Some(mut leaf) = leaf_at(game, pos) else {
                    if grafter {
                        game.damage_held(1);
                    }
                    return None;
                };
                loosen(game, pos, 1);
                if tool == "minecraft:shears" {
                    game.damage_held(1);
                    vec![tree_item(LEAVES, &Tree::of(leaf.tree.species().uid), 1)]
                } else {
                    let grafts = grafter && !leaf.plain;
                    if grafts {
                        game.damage_held(1);
                    }
                    let modifier = if grafts { 100.0 } else { 1.0 };
                    leaf_drops(game, pos, &mut leaf, modifier, Some(event.player))
                }
            }
            PLANTED => {
                let sprout: Sprout = kept(game, pos)?;
                vec![tree_item(SAPLING, &sprout.tree, 1)]
            }
            _ => pick_fruit(game, pos),
        };
        for stack in drops {
            game.pop_resource(pos, stack);
        }
        None
    }

    fn on_block_exploded(&self, host: &mut dyn ServerHost, event: &mut OnBlockExplodedEvent<'_>) {
        let BlockPos { x, y, z } = event.pos;
        let pos = [x, y, z];
        let decays = event.explosion.interaction == BlockInteraction::DestroyWithDecay;
        let kept = if decays {
            event.explosion.radius.max(1.0).recip()
        } else {
            1.0
        };
        let Some(game) = &mut Game::new(host) else {
            return;
        };
        let Some(mut leaf) = leaf_at(game, pos) else {
            return;
        };
        let mut rng = dice(game, pos);
        for stack in leaf_drops(game, pos, &mut leaf, 1.0, None) {
            if unit(&mut rng) <= kept {
                game.pop_resource(pos, stack);
            }
        }
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let game = &mut Game::new(host)?.with_player(event.click.player, Some(held));
        let pos = event.click.pos;
        match game.held()?.item.as_str() {
            SCOOP => {}
            "minecraft:bone_meal" if game.native_block(pos) == PLANTED => {
                return (!wants_meal(game, pos)).then_some(InteractionResult::Consume);
            }
            _ => return None,
        }
        let mut leaf = leaf_at(game, pos)?;
        let guest = leaf.caterpillar.take()?;
        leaf.matured = 0;
        set_leaf(game, pos, &leaf);
        let stack = butterflies::butterfly_item(butterflies::CATERPILLAR, &guest);
        game.pop_resource(pos, stack);
        Some(InteractionResult::Success)
    }
}

enum Germling {
    Sapling,
    Pollen,
}

#[mod_api::horizon_part]
impl ItemPart for Germling {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let game = &mut Game::new(host)?.with_player(event.player, Some(event.stack));
        let tree = tree_in(game.held()?).unwrap_or_else(|| Tree::of("treeOak"));
        let pos = event.pos;
        let done = match self {
            Self::Pollen => {
                let done = pollinate(game, pos, &Tree { mate: None, ..tree });
                if done {
                    let at = pos.map(|c| f64::from(c) + 0.5);
                    game.play_sound("minecraft:block.grass.break", at, 1.0, 0.8);
                }
                done
            }
            Self::Sapling => {
                let above = add(pos, [0, 1, 0]);
                let to = if is_open(game, pos) { pos } else { above };
                (to == pos || is_air(game, to))
                    && holds(game, add(to, [0, -1, 0]), &tree)
                    && plant(game, to, &tree)
            }
        };
        if !done {
            return None;
        }
        if !game.is_creative() {
            game.consume_held();
        }
        Some(InteractionResult::Success)
    }
}
