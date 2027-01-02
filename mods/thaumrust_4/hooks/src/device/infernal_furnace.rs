use crate::{essentia, index, knowledge, wand};
use mod_api::*;
use rekkit_hooks::game::{Game, Stack};
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use tc::aspect::AspectList;
use tc::trees::Dice;

const BLOCK: &str = "thaumrust_4:infernal_furnace";
const BELLOWS: &str = "thaumrust_4:arcane_bellows";
const KEY: &str = "InfernalFurnace";
const RESEARCH: &str = "infernalfurnace";
const CORE: usize = 13;
const COOK: i32 = 140;
const BELLOW_CUT: i32 = 20;
const BELLOW_MAX: u32 = 3;
const BONUS_ODDS: u32 = 4;
const BELLOW_BONUS_PERCENT: u32 = 44;
const SLOTS: usize = 32;
const STACK_MAX: u32 = 64;
const AIR: &str = "minecraft:air";
const BRICK: &str = "minecraft:nether_bricks";
const OBSIDIAN: &str = "minecraft:obsidian";
const BARS: &str = "minecraft:iron_bars";
const LAVA: &str = "minecraft:lava";
const FLOWING_LAVA: &str = "minecraft:flowing_lava";
const CLICKABLE: [&str; 3] = [OBSIDIAN, BRICK, BARS];

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    cook: i32,
    bars: i32,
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

fn is_corner(cell: usize) -> bool {
    let [x, _, z] = offset(cell);
    x != 1 && z != 1
}

fn wanted(cell: usize) -> &'static [&'static str] {
    let [x, y, z] = offset(cell);
    let corner = is_corner(cell);
    let centre = x == 1 && z == 1;
    match y {
        0 if corner => &[BRICK],
        0 => &[OBSIDIAN],
        1 if corner => &[BRICK],
        1 if centre => &[LAVA, FLOWING_LAVA],
        1 => &[OBSIDIAN, BARS],
        _ if corner => &[BRICK],
        _ if centre => &[AIR],
        _ => &[OBSIDIAN],
    }
}

fn block_of(cell: usize, bars: i32) -> &'static str {
    if cell == CORE {
        LAVA
    } else if bars == cell as i32 + 1 {
        BARS
    } else if is_corner(cell) {
        BRICK
    } else {
        OBSIDIAN
    }
}

fn front(bars: i32) -> [i32; 2] {
    if bars <= 0 {
        return [0, 1];
    }
    let [x, _, z] = offset(bars as usize - 1);
    [x - 1, z - 1]
}

fn frame(game: &Game<'_>, origin: [i32; 3]) -> Option<usize> {
    let mut bars = None;
    for cell in 0..27 {
        let have = game.native_block(at(origin, cell));
        if !wanted(cell).contains(&have.as_str()) {
            return None;
        }
        if have == BARS {
            if bars.is_some() {
                return None;
            }
            bars = Some(cell);
        }
    }
    bars
}

fn find(game: &Game<'_>, pos: [i32; 3]) -> Option<([i32; 3], usize)> {
    (0..27).find_map(|i| {
        let [dx, dy, dz] = offset(i);
        let origin = [pos[0] - dx, pos[1] - dy, pos[2] - dz];
        frame(game, origin).map(|bars| (origin, bars))
    })
}

pub fn form(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) -> bool {
    let Some(found) = Game::new(host).and_then(|game| {
        if !CLICKABLE.contains(&game.native_block(pos).as_str()) {
            return None;
        }
        find(&game, pos)
    }) else {
        return false;
    };
    if !knowledge::knows(player, RESEARCH) {
        return false;
    }
    let (origin, bars) = found;
    let mut cost = AspectList::new();
    cost.add("ignis", 50);
    cost.add("terra", 50);
    if !wand::pay_whole(host, player, &cost) {
        return false;
    }
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    for cell in 0..27 {
        if wanted(cell) == [AIR] {
            continue;
        }
        let p = at(origin, cell);
        game.set_block(p, BLOCK);
        game.native_set_block_property(p, "cell", &cell.to_string());
    }
    let core = at(origin, CORE);
    game.native_with_mod_block_entity(core, |other| {
        machine::put(
            &mut other.nbt,
            KEY,
            &Saved {
                cook: 0,
                bars: bars as i32 + 1,
            },
        );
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
        .filter(|c| *c < 27)
    else {
        return;
    };
    let [dx, dy, dz] = offset(cell);
    let origin = [pos[0] - dx, pos[1] - dy, pos[2] - dz];
    let core = at(origin, CORE);
    let bars = game
        .native_with_mod_block_entity(core, |other| {
            let saved: Saved = machine::get(&other.nbt, KEY).unwrap_or_default();
            saved.bars
        })
        .unwrap_or(0);
    let above = [core[0], core[1] + 1, core[2]];
    for item in game.item_slots(core).into_iter().flatten() {
        let stack = game.stack(&item);
        game.pop_resource(above, stack);
    }
    for part in 0..27 {
        let p = at(origin, part);
        if game.native_block(p) != BLOCK {
            continue;
        }
        if p != pos {
            game.set_block(p, block_of(part, bars));
            continue;
        }
        game.set_block(p, AIR);
        if part != CORE {
            game.pop_resource(
                p,
                Stack {
                    item: block_of(part, bars).into(),
                    count: 1,
                    damage: 0,
                    extra: None,
                },
            );
        }
    }
}

fn bellows(game: &Game<'_>, core: [i32; 3]) -> u32 {
    [
        ([1, 0], "west"),
        ([-1, 0], "east"),
        ([0, 1], "north"),
        ([0, -1], "south"),
    ]
    .iter()
    .filter(|(d, face)| {
        let p = [core[0] + 2 * d[0], core[1], core[2] + 2 * d[1]];
        game.native_block(p) == BELLOWS
            && game.native_block_property(p, "facing").as_deref() == Some(*face)
    })
    .count() as u32
}

fn bonus(game: &mut Game<'_>, pos: [i32; 3], out: [i32; 3], input: &str, boost: u32) {
    let name = input.rsplit(':').next().unwrap_or(input);
    let Some((_, text)) = index::SMELTING_BONUS.iter().find(|(key, _)| *key == name) else {
        return;
    };
    let Ok(json) = ::serde_json::from_str::<::serde_json::Value>(text) else {
        return;
    };
    let (Some(id), Some(count)) = (
        json["output"]["id"].as_str(),
        json["output"]["count"].as_u64(),
    ) else {
        return;
    };
    let mut mix = essentia::seed(pos, game.game_time());
    let extra = if boost == 0 {
        u64::from(mix.below(BONUS_ODDS) == 0)
    } else {
        (0..boost)
            .filter(|_| mix.below(100) < BELLOW_BONUS_PERCENT)
            .count() as u64
    };
    if extra > 0 {
        game.pop_resource(
            out,
            Stack {
                item: id.into(),
                count: (count * extra) as u32,
                damage: 0,
                extra: None,
            },
        );
    }
}

fn cook(game: &mut Game<'_>, pos: [i32; 3], nbt: &mut Compound, items: &mut [Option<ItemStack>]) {
    let mut saved: Saved = machine::get(nbt, KEY).unwrap_or_default();
    let boost = bellows(game, pos).min(BELLOW_MAX);
    let time = COOK - BELLOW_CUT * boost as i32;
    let ready = items.iter().position(|s| {
        s.as_ref()
            .is_some_and(|s| game.smelt(&game.stack(s)).is_some())
    });
    match ready {
        None => saved.cook = 0,
        Some(slot) => {
            saved.cook += 1;
            if saved.cook >= time {
                saved.cook = 0;
                let input = items[slot].as_ref().map(|s| game.stack(s));
                if let Some(result) = input.as_ref().and_then(|input| game.smelt(input)) {
                    let [fx, fz] = front(saved.bars);
                    let out = [pos[0] + 2 * fx, pos[1], pos[2] + 2 * fz];
                    items[slot] = items[slot].take().and_then(|s| s.shrink(1));
                    game.pop_resource(out, result);
                    if let Some(input) = input {
                        bonus(game, pos, out, &input.item, boost);
                    }
                }
            }
        }
    }
    machine::put(nbt, KEY, &saved);
}

fn insert(game: &mut Game<'_>, core: [i32; 3], stack: &Stack) -> bool {
    let slots = game.item_slots(core);
    let merge = slots.iter().position(|s| {
        s.as_ref()
            .is_some_and(|s| game.stack(s).item == stack.item && game.stack(s).count < STACK_MAX)
    });
    let Some(slot) = merge.or_else(|| slots.iter().position(Option::is_none)) else {
        return false;
    };
    let count = slots[slot].as_ref().map_or(0, |s| game.stack(s).count) + 1;
    let next = Stack {
        item: stack.item.clone(),
        count,
        damage: stack.damage,
        extra: stack.extra.clone(),
    };
    let Some(item) = game.engine(&next) else {
        return false;
    };
    game.set_item_slot(core, slot as u32, Some(item))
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
    if game.native_block(core) != BLOCK
        || game.native_block_property(core, "cell").as_deref() != Some("13")
        || game.native_block(pos) != AIR
    {
        return;
    }
    let Some(mut stack) = game.lying(entity) else {
        return;
    };
    stack.count = 1;
    if game.smelt(&stack).is_none() {
        let bars = game
            .native_with_mod_block_entity(core, |other| {
                let saved: Saved = machine::get(&other.nbt, KEY).unwrap_or_default();
                saved.bars
            })
            .unwrap_or(0);
        let [fx, fz] = front(bars);
        if game.take_from_entity(entity, || true).is_none() {
            return;
        }
        game.pop_resource([pos[0] + 2 * fx, pos[1], pos[2] + 2 * fz], stack);
        return;
    }
    if insert(&mut game, core, &stack) {
        game.take_from_entity(entity, || true);
    }
}

struct Arcane;

#[mod_api::horizon_part]
impl BlockPart for Arcane {}

#[mod_api::horizon_part]
impl BlockEntityPart for Arcane {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == BLOCK {
            event.ticks = true;
        }
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.native_block_property(pos, "cell").as_deref() != Some("13") {
            return;
        }
        let view = &mut *event.entity;
        cook(&mut game, pos, &mut view.nbt, &mut view.items);
    }
}

fn container() -> ModContainer {
    ModContainer {
        slots: 32,
        menu: None,
        inputs: (0..SLOTS).collect(),
        outputs: Vec::new(),
        faces: std::array::from_fn(|_| (0..SLOTS).collect()),
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("infernal_furnace")
        .blocks(&["infernal_furnace"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Arcane) {
        log::error!("{BLOCK}: {error:?}");
    }
    let block = r.block_key(BLOCK);
    r.block_container(&block, container());
}
