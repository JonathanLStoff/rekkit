pub mod advanced_furnace;
mod crystallizer;
mod furnace;
mod jar;
mod machines;
mod reservoir;
pub mod thaumatorium;
mod tube;

use crate::device::mirror;
use crate::{flux, stack};
use mod_api::*;
use rekkit_hooks::game::{Game, Stack};
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use tc::aspect::{AspectList, find, shown_name};
use tc::essentia::{Alembic, Jar, Offer};
use tc::trees::Dice;

pub const ALEMBIC: &str = "thaumrust_4:arcane_alembic";
const ALEMBIC_KEY: &str = "Alembic";
pub const PHIAL_EMPTY: &str = "thaumrust_4:glass_phial";
pub const PHIAL_FULL: &str = "thaumrust_4:phial_of_essentia";
pub const LABEL: &str = "thaumrust_4:jar_label";
pub const PHIAL_AMOUNT: i32 = 8;
pub const UP: usize = 1;
pub const CRYSTALLIZER: &str = "thaumrust_4:essentia_crystallizer";
pub const RESERVOIR: &str = "thaumrust_4:essentia_reservoir";
pub const OFFSETS: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];
const STACK_MAX: u32 = 64;

#[derive(Default, Serialize, Deserialize)]
struct SavedAlembic {
    aspect: Option<String>,
    amount: i32,
    filter: Option<String>,
}

pub fn load_alembic(nbt: &Compound) -> Alembic {
    let saved: SavedAlembic = machine::get(nbt, ALEMBIC_KEY).unwrap_or_default();
    Alembic {
        aspect: saved.aspect,
        amount: saved.amount,
        filter: saved.filter,
    }
}

pub fn save_alembic(nbt: &mut Compound, alembic: &Alembic) {
    let saved = SavedAlembic {
        aspect: alembic.aspect.clone(),
        amount: alembic.amount,
        filter: alembic.filter.clone(),
    };
    machine::put(nbt, ALEMBIC_KEY, &saved);
}

pub const JAR_WARDED: &str = "thaumrust_4:warded_jar";
pub const JAR_VOID: &str = "thaumrust_4:void_jar";
const JAR_KEY: &str = "Jar";

pub fn load_jar(nbt: &Compound) -> Jar {
    machine::get(nbt, JAR_KEY).unwrap_or_default()
}

pub fn save_jar(nbt: &mut Compound, jar: &Jar) {
    machine::put(nbt, JAR_KEY, jar);
}

pub enum Vessel {
    Alembic(Alembic),
    Jar(Jar),
    Reservoir(reservoir::Store),
    Advanced(advanced_furnace::Store),
    Crystal(Jar, bool),
}

impl Vessel {
    fn load(id: &str, nbt: &Compound, front: bool) -> Option<Self> {
        match id {
            ALEMBIC => Some(Self::Alembic(load_alembic(nbt))),
            JAR_WARDED | JAR_VOID => Some(Self::Jar(Jar {
                void: id == JAR_VOID,
                ..load_jar(nbt)
            })),
            RESERVOIR => Some(Self::Reservoir(reservoir::load(nbt))),
            advanced_furnace::BLOCK => Some(Self::Advanced(advanced_furnace::load(nbt))),
            CRYSTALLIZER => Some(Self::Crystal(load_jar(nbt), front)),
            _ => None,
        }
    }

    fn save(&self, nbt: &mut Compound) {
        match self {
            Self::Alembic(a) => save_alembic(nbt, a),
            Self::Jar(j) | Self::Crystal(j, _) => save_jar(nbt, j),
            Self::Reservoir(r) => reservoir::save(nbt, r),
            Self::Advanced(a) => advanced_furnace::save(nbt, a),
        }
    }

    fn offer(&self) -> Offer {
        match self {
            Self::Alembic(a) => Offer {
                suction_aspect: None,
                suction: 0,
                minimum: 0,
                aspect: a.aspect.clone(),
                amount: a.amount,
                output: true,
            },
            Self::Jar(j) => j.offer(),
            Self::Reservoir(r) => r.offer(),
            Self::Advanced(a) => a.offer(),
            Self::Crystal(j, _) => Offer {
                output: false,
                ..j.offer()
            },
        }
    }

    fn take(&mut self, aspect: &str, n: i32) -> i32 {
        match self {
            Self::Alembic(a) => a.take(aspect, n),
            Self::Jar(j) => j.take(aspect, n),
            Self::Reservoir(r) => r.take(aspect, n),
            Self::Advanced(a) => a.take(aspect, n),
            Self::Crystal(..) => 0,
        }
    }

    fn add(&mut self, aspect: &str, n: i32) -> i32 {
        match self {
            Self::Alembic(a) => a.add(aspect, n),
            Self::Jar(j) => j.add(aspect, n),
            Self::Reservoir(r) => r.add(aspect, n),
            Self::Advanced(_) => n.max(0),
            Self::Crystal(j, front) => {
                if *front {
                    j.add(aspect, n)
                } else {
                    n.max(0)
                }
            }
        }
    }
}

pub fn vessel<R>(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    side: usize,
    f: impl FnOnce(&mut Vessel) -> R,
) -> Option<R> {
    let mut game = Game::new(host)?;
    let id = game.native_block(pos);
    let front = game
        .native_block_property(pos, "facing")
        .is_some_and(|f| face_of(&f) == side);
    game.native_with_mod_block_entity(pos, |other| {
        let mut vessel = Vessel::load(&id, &other.nbt, front)?;
        if matches!(vessel, Vessel::Jar(_)) && side != UP {
            return None;
        }
        let out = f(&mut vessel);
        vessel.save(&mut other.nbt);
        Some(out)
    })
    .flatten()
}

pub fn offer(host: &mut dyn ServerHost, pos: [i32; 3], side: usize) -> Option<Offer> {
    own_offer(host, pos, side).or_else(|| mirror::offer(host, pos))
}

pub fn take(host: &mut dyn ServerHost, pos: [i32; 3], side: usize, aspect: &str, n: i32) -> i32 {
    match own_take(host, pos, side, aspect, n) {
        0 => mirror::take(host, pos, aspect, n),
        taken => taken,
    }
}

pub fn own_offer(host: &mut dyn ServerHost, pos: [i32; 3], side: usize) -> Option<Offer> {
    vessel(host, pos, side, |v| v.offer())
}

pub fn own_take(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    side: usize,
    aspect: &str,
    n: i32,
) -> i32 {
    vessel(host, pos, side, |v| v.take(aspect, n)).unwrap_or(0)
}

pub fn add(host: &mut dyn ServerHost, pos: [i32; 3], side: usize, aspect: &str, n: i32) -> i32 {
    vessel(host, pos, side, |v| v.add(aspect, n)).unwrap_or(n.max(0))
}

pub struct Mix(u64);

impl Dice for Mix {
    fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from((self.0 >> 33) % u64::from(bound)).unwrap_or(0)
    }
}

pub fn seed(pos: [i32; 3], time: i64) -> Mix {
    let [x, y, z] = pos.map(|v| v as u64);
    Mix(((time as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (x << 40) ^ (y << 20) ^ z) | 1)
}

pub fn cancel(event: &mut RightClickBlockEvent<'_>) {
    event.cancelled = true;
    *event.cancellation_result = InteractionResult::Success;
}

pub fn right_click_block(mut host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    tube::right_click(host.reborrow(), event);
    thaumatorium::right_click(host.reborrow(), event);
    let HostSide::Server(host) = host else {
        return;
    };
    let (pos, player, held, hand) = (
        event.click.pos,
        event.click.player,
        event.click.stack,
        event.click.hand,
    );
    if hand != Hand::Main {
        return;
    }
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(player, held);
    let block = game.native_block(pos);
    if matches!(block.as_str(), JAR_WARDED | JAR_VOID) {
        jar::right_click(game, event);
        return;
    }
    if block == advanced_furnace::BLOCK {
        advanced_furnace::right_click(game, event);
        return;
    }
    if block != ALEMBIC {
        return;
    }
    let item = game.held().map(|s| s.item.clone()).unwrap_or_default();
    if item == LABEL {
        let set = vessel(&mut *game.host, pos, UP, |v| match v {
            Vessel::Alembic(a) if a.filter.is_none() => {
                a.filter = a.aspect.clone();
                a.filter.is_some()
            }
            _ => false,
        })
        .unwrap_or(false);
        if set {
            cancel(event);
            game.consume_held();
            game.sync(pos);
        }
        return;
    }
    if item != PHIAL_EMPTY {
        return;
    }
    let got = game
        .native_with_mod_block_entity(pos, |other| {
            let mut alembic = load_alembic(&other.nbt);
            let aspect = alembic.aspect.clone()?;
            let taken = alembic.take(&aspect, PHIAL_AMOUNT);
            save_alembic(&mut other.nbt, &alembic);
            Some((aspect, taken))
        })
        .flatten();
    let Some((aspect, taken)) = got.filter(|(_, n)| *n > 0) else {
        return;
    };
    let Some(key) = game.key(PHIAL_FULL) else {
        return;
    };
    let Some(mut phial) = ItemStack::new(key, 1) else {
        return;
    };
    stack::write(&mut phial, "aspects", &vec![(aspect, taken)]);
    let full = game.stack(&phial);
    cancel(event);
    game.consume_held();
    game.give(&full);
    game.sync(pos);
}

pub fn face_of(facing: &str) -> usize {
    match facing {
        "down" => 0,
        "up" => 1,
        "south" => 3,
        "west" => 4,
        "east" => 5,
        _ => 2,
    }
}

pub fn place(game: &mut Game<'_>, at: [i32; 3], stack: Stack) -> bool {
    let slots = game.item_slots(at);
    if slots.is_empty() {
        game.pop_resource(at, stack);
        return true;
    }
    let merge = slots.iter().position(|s| {
        s.as_ref().is_some_and(|s| {
            let have = game.stack(s);
            have.item == stack.item
                && have.extra == stack.extra
                && have.count + stack.count <= STACK_MAX
        })
    });
    let Some(slot) = merge.or_else(|| slots.iter().position(Option::is_none)) else {
        return false;
    };
    let have = slots[slot].as_ref().map_or(0, |s| game.stack(s).count);
    let next = Stack {
        count: have + stack.count,
        ..stack
    };
    let Some(item) = game.engine(&next) else {
        return false;
    };
    game.set_item_slot(at, slot as u32, Some(item))
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("arcane_alembic")
        .blocks(&["arcane_alembic"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, AlembicPart) {
        log::error!("{ALEMBIC}: {error:?}");
    }
    furnace::register(r);
    tube::register(r);
    jar::register(r);
    machines::register(r);
    thaumatorium::register(r);
    crystallizer::register(r);
    reservoir::register(r);
    advanced_furnace::register(r);
}

pub fn to_list(pairs: &[(String, i32)]) -> AspectList {
    let mut list = AspectList::new();
    for (tag, amount) in pairs {
        list.add(tag, *amount);
    }
    list
}

pub fn to_pairs(list: &AspectList) -> Vec<(String, i32)> {
    list.iter()
        .map(|(tag, amount)| (tag.to_owned(), amount))
        .collect()
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    advanced_furnace::broken(host, pos);
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_block(pos).as_str() != RESERVOIR {
        return;
    }
    let held = game
        .native_with_mod_block_entity(pos, |other| reservoir::load(&other.nbt).total())
        .unwrap_or(0);
    flux::spill(&mut game, pos, held);
}

pub fn tooltip(event: &mut ItemTooltipEvent<'_>) {
    let aspects: Vec<(String, i32)> = stack::read(event.stack, "aspects").unwrap_or_default();
    for (tag, amount) in &aspects {
        let colour = find(tag).map_or(0xFFAA_AAAA, |a| a.colour | 0xFF00_0000);
        event.lines.push((
            Text::literal(format!("{}: {amount}", shown_name(tag))),
            colour,
        ));
    }
    if let Some(filter) = stack::read::<String>(event.stack, "filter") {
        event.lines.push((
            Text::literal(format!("Filter: {}", shown_name(&filter))),
            0xFFAA_AAAA,
        ));
    }
}

struct AlembicPart;

#[mod_api::horizon_part]
impl BlockPart for AlembicPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for AlembicPart {
    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        crate::hud::seen_block(event.pos, &event.entity.nbt);
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }
}
