use super::{ALEMBIC, cancel, to_list, to_pairs};
use crate::{device::relay, knowledge, tags, wand};
use mod_api::*;
use rekkit_hooks::game::{Game, Stack};
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use tc::aspect::AspectList;
use tc::essentia::Offer;

pub const BLOCK: &str = "thaumrust_4:advanced_alchemical_furnace";
const KEY: &str = "AdvancedFurnace";
const RESEARCH: &str = "advalchemyfurnace";
const STEP: i64 = 5;
const CAP: i32 = 500;
const DRAW: i32 = 50;
const BUSY: i32 = 5;
const FIRE: &str = "ignis";
const ENTROPY: &str = "perditio";
const WATER: &str = "aqua";
const ORDER: &str = "ordo";
const AIR: &str = "minecraft:air";
const FURNACE: &str = "thaumrust_4:alchemical_furnace";
const OUTER: &str = "thaumrust_4:advanced_alchemical_construct";
const EDGE: &str = "thaumrust_4:alchemical_construct";
const CORE: usize = 4;
const MIDDLE: usize = 13;
const SHELL: usize = 18;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    aspects: Vec<(String, i32)>,
    heat: i32,
    entropy: i32,
    water: i32,
    processed: i32,
}

pub fn load(nbt: &Compound) -> Store {
    machine::get(nbt, KEY).unwrap_or_default()
}

pub fn save(nbt: &mut Compound, store: &Store) {
    machine::put(nbt, KEY, store);
}

impl Store {
    fn list(&self) -> AspectList {
        to_list(&self.aspects)
    }

    pub fn offer(&self) -> Offer {
        let list = self.list();
        let top = list.highest();
        Offer {
            suction_aspect: None,
            suction: 0,
            minimum: 0,
            aspect: top.map(|(tag, _)| tag.to_owned()),
            amount: top.map_or(0, |(_, n)| n),
            output: true,
        }
    }

    pub fn take(&mut self, aspect: &str, n: i32) -> i32 {
        let mut list = self.list();
        let taken = list.amount(aspect).min(n.max(0));
        if taken > 0 {
            list.remove(aspect, taken);
            self.aspects = to_pairs(&list);
        }
        taken
    }

    fn accept(&mut self, incoming: &AspectList) -> bool {
        let units = incoming.visible_size();
        let mut list = self.list();
        if self.processed > 0
            || units <= 0
            || list.visible_size() + units > CAP
            || self.heat < 2 * units
            || self.entropy < units
            || self.water < units
        {
            return false;
        }
        self.heat -= 2 * units;
        self.entropy -= units;
        self.water -= units;
        for (tag, amount) in incoming.iter() {
            list.add(tag, amount);
        }
        self.aspects = to_pairs(&list);
        self.processed = BUSY + ((CAP - self.heat) / 5).max(0);
        true
    }
}

pub fn right_click(mut game: Game<'_>, event: &mut RightClickBlockEvent<'_>) {
    let pos = event.click.pos;
    let incoming = match game.held() {
        Some(held) => tags::of(held),
        None => return,
    };
    if incoming.is_empty() {
        return;
    }
    let accepted = game
        .native_with_mod_block_entity(pos, |other| {
            let mut store = load(&other.nbt);
            let ok = store.accept(&incoming);
            save(&mut other.nbt, &store);
            ok
        })
        .unwrap_or(false);
    if accepted {
        cancel(event);
        game.consume_held();
        game.sync(pos);
    }
}

fn tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let Some(game) = Game::new(host) else {
        return;
    };
    if game.native_block_property(pos, "cell").as_deref() != Some("4") {
        return;
    }
    let time = game.game_time();
    let view = &mut *event.entity;
    let mut store = load(&view.nbt);
    store.processed = (store.processed - 1).max(0);
    if time % STEP == 0 {
        store.heat = (store.heat - 1).max(0);
        if store.heat <= CAP {
            store.heat += relay::draw(&mut *game.host, pos, FIRE, DRAW);
        }
        if store.entropy <= CAP {
            store.entropy += relay::draw(&mut *game.host, pos, ENTROPY, DRAW);
        }
        if store.water <= CAP {
            store.water += relay::draw(&mut *game.host, pos, WATER, DRAW);
        }
    }
    save(&mut view.nbt, &store);
}

fn offset(cell: usize) -> [i32; 3] {
    [
        (cell % 3) as i32,
        (cell / 9) as i32,
        ((cell / 3) % 3) as i32,
    ]
}

fn at(origin: [i32; 3], cell: usize) -> [i32; 3] {
    let [dx, dy, dz] = offset(cell);
    [origin[0] + dx, origin[1] + dy, origin[2] + dz]
}

fn wanted(cell: usize) -> &'static str {
    let [x, y, z] = offset(cell);
    let centre = x == 1 && z == 1;
    match y {
        0 if centre => FURNACE,
        0 => OUTER,
        _ if centre => AIR,
        _ if x == 1 || z == 1 => EDGE,
        _ => ALEMBIC,
    }
}

fn frame(game: &Game<'_>, origin: [i32; 3]) -> bool {
    (0..SHELL).all(|cell| game.native_block(at(origin, cell)).as_str() == wanted(cell))
        && game.native_block(at(origin, MIDDLE)).as_str() == AIR
}

fn find(game: &Game<'_>, pos: [i32; 3]) -> Option<[i32; 3]> {
    (0..SHELL).find_map(|i| {
        let [dx, dy, dz] = offset(i);
        let origin = [pos[0] - dx, pos[1] - dy, pos[2] - dz];
        frame(game, origin).then_some(origin)
    })
}

pub fn form(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) -> bool {
    let Some(origin) = Game::new(host).and_then(|game| {
        if game.native_block(pos).as_str() != OUTER {
            return None;
        }
        find(&game, pos)
    }) else {
        return false;
    };
    if !knowledge::knows(player, RESEARCH) {
        return false;
    }
    let mut cost = AspectList::new();
    cost.add(FIRE, 50);
    cost.add(WATER, 50);
    cost.add(ORDER, 50);
    if !wand::pay_whole(host, player, &cost) {
        return false;
    }
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    for cell in (0..SHELL).filter(|c| *c != MIDDLE) {
        let p = at(origin, cell);
        game.set_block(p, BLOCK);
        game.native_set_block_property(p, "cell", &cell.to_string());
    }
    game.native_with_mod_block_entity(at(origin, CORE), |other| {
        save(&mut other.nbt, &Store::default())
    });
    true
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let Some(cell) = game
        .native_block_property(pos, "cell")
        .and_then(|c| c.parse::<usize>().ok())
        .filter(|c| *c < SHELL)
    else {
        return;
    };
    let [dx, dy, dz] = offset(cell);
    let origin = [pos[0] - dx, pos[1] - dy, pos[2] - dz];
    for part in (0..SHELL).filter(|c| *c != MIDDLE) {
        let p = at(origin, part);
        if game.native_block(p).as_str() != BLOCK {
            continue;
        }
        if p != pos {
            game.set_block(p, wanted(part));
            continue;
        }
        game.set_block(p, AIR);
        game.pop_resource(
            p,
            Stack {
                item: wanted(part).into(),
                count: 1,
                damage: 0,
                extra: None,
            },
        );
    }
}

pub fn dropped(host: &mut dyn ServerHost, event: &EntityTickPostEvent<'_>) {
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let (Some(level), Some(at_pos)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    let pos = at_pos.map(|v| v.floor() as i32);
    let core = [pos[0], pos[1] - 1, pos[2]];
    let mut game = Game::at(host, level);
    if game.native_block(core).as_str() != BLOCK
        || game.native_block_property(core, "cell").as_deref() != Some("4")
        || game.native_block(pos).as_str() != AIR
    {
        return;
    }
    let Some(result) = game.lying(entity).and_then(|stack| game.smelt(&stack)) else {
        return;
    };
    if game.take_from_entity(entity, || true).is_some() {
        game.pop_resource(pos, result);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("advanced_alchemical_furnace")
        .blocks(&["advanced_alchemical_furnace"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, AdvancedPart) {
        log::error!("{BLOCK}: {error:?}");
    }
}

struct AdvancedPart;

#[mod_api::horizon_part]
impl BlockPart for AdvancedPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for AdvancedPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tick(host, event);
    }
}
