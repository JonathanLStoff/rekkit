use super::deconstruction;
use super::relay;
use crate::device::ward;
use crate::essentia;
use crate::stack;
use crate::tags;
use crate::wand;
use mod_api::*;
use rekkit_hooks::Entity;
use rekkit_hooks::Stack;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use rekkit_hooks::page::{LABEL, Page};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use tc::aspect::AspectList;
use tc::bore::{self, DEFAULT_SIDE, DURABILITY, IDLE_PAUSE};
use tc::focus::{FocusKind, FocusStack};

pub const HEAD: &str = "thaumrust_4:arcane_bore";
pub const BASE: &str = "thaumrust_4:arcane_bore_base";
const KEY: &str = "Bore";
const LAMP: &str = "thaumrust_4:arcane_lamp";
const TEXTURE: &str = "thaumrust_4:gui/gui_arcane_bore";
const AIR: &str = "minecraft:air";
const FOCUS: usize = 0;
const PICK: usize = 1;
const SIZE: [f32; 2] = [176.0, 141.0];
const SLOTS: [[f32; 2]; 2] = [[26.0, 18.0], [74.0, 18.0]];
const DATA_WIDTH: usize = 0;
const DATA_SPEED: usize = 1;
const DATA_FORTUNE: usize = 2;
const DATA_SILK: usize = 3;
const DATA_DOWSING: usize = 4;
const DATA_WARN: usize = 5;
const DATA_LEN: usize = 6;
const WARN: u32 = 0xB0_FF_55_55;
const NATIVE_CLUSTERS: u32 = 12_632_256;
const FORTUNE_TEXT: u32 = 15_648_330;
const SILK_TEXT: u32 = 8_421_631;
const DIRS: [Direction; 6] = [
    Direction::Down,
    Direction::Up,
    Direction::North,
    Direction::South,
    Direction::West,
    Direction::East,
];
const NAMES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
const STEPS: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];
const PICK_TAG: &str = "minecraft:pickaxes";
static LOOK: OnceLock<ParticleKey> = OnceLock::new();

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    buffer: i32,
    target: Option<[i32; 3]>,
    hard: f32,
    need: i32,
    progress: i32,
    pause: i32,
    owed: Vec<(String, i32)>,
}

#[derive(Default, Serialize, Deserialize)]
struct Base {
    side: Option<usize>,
}

fn index(normal: [i32; 3]) -> usize {
    STEPS
        .iter()
        .position(|s| *s == normal)
        .unwrap_or(DEFAULT_SIDE)
}

fn facing(game: &Game<'_>, pos: [i32; 3]) -> usize {
    game.native_block_property(pos, "facing")
        .and_then(|name| NAMES.iter().position(|n| *n == name))
        .unwrap_or(DEFAULT_SIDE)
}

fn offset(at: [i32; 3], step: [i32; 3], d: i32) -> [i32; 3] {
    [
        at[0] + step[0] * d,
        at[1] + step[1] * d,
        at[2] + step[2] * d,
    ]
}

fn plane(step: [i32; 3], u: i32, v: i32) -> [i32; 3] {
    if step[0] != 0 {
        [0, u, v]
    } else if step[1] != 0 {
        [u, 0, v]
    } else {
        [u, v, 0]
    }
}

fn sum(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn enchant(extra: Option<&str>, name: &str) -> i32 {
    let Some(text) = extra else {
        return 0;
    };
    let Some(at) = text.find(name) else {
        return 0;
    };
    text[at + name.len()..]
        .chars()
        .take(12)
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse()
        .unwrap_or(0)
}

fn focus_in(items: &[Option<ItemStack>]) -> Option<FocusStack> {
    items[FOCUS]
        .as_ref()
        .and_then(|stack| stack::read::<FocusStack>(stack, "focus"))
}

fn base_side(game: &mut Game<'_>, base: [i32; 3]) -> usize {
    game.native_with_mod_block_entity(base, |other| {
        let b: Base = machine::get(&other.nbt, KEY).unwrap_or_default();
        Some(b.side.unwrap_or(DEFAULT_SIDE))
    })
    .flatten()
    .unwrap_or(DEFAULT_SIDE)
}

fn hardness(game: &Game<'_>, at: [i32; 3]) -> Option<f32> {
    game.level
        .block_state(&*game.host, at)
        .and_then(|state| game.host.block_states().destroy_speed(state))
}

fn plain(game: &Game<'_>, at: [i32; 3]) -> bool {
    let id = game.native_block(at);
    game.is_loaded(at) && id != AIR && !id.contains("ward") && game.item_slots(at).is_empty()
}

fn search(game: &mut Game<'_>, pos: [i32; 3], step: [i32; 3], r: i32) -> Option<([i32; 3], f32)> {
    let mut offs: Vec<(i32, i32)> = (-r..=r)
        .flat_map(|u| (-r..=r).map(move |v| (u, v)))
        .filter(|(u, v)| u * u + v * v <= r * r)
        .collect();
    offs.sort_by_key(|(u, v)| u * u + v * v);
    for d in 1..=bore::DEPTH {
        for &(u, v) in &offs {
            let at = sum(offset(pos, step, d), plane(step, u, v));
            if !plain(game, at) || ward::guards(&mut *game.host, at, 0) {
                continue;
            }
            let Some(h) = hardness(game, at) else {
                continue;
            };
            if h < 0.0 {
                return None;
            }
            return Some((at, h));
        }
    }
    None
}

fn spill(game: &mut Game<'_>, out: [i32; 3], side: usize, drops: Vec<Stack>) {
    for stack in drops {
        if let Some(rest) = game.native_insert_item(out, DIRS[side ^ 1], stack) {
            game.pop_resource(out, rest);
        }
    }
}

fn dig(
    game: &mut Game<'_>,
    base: [i32; 3],
    side: usize,
    at: [i32; 3],
    focus: &FocusStack,
    slot: &mut Option<ItemStack>,
) {
    let Some(item) = slot.as_ref() else {
        return;
    };
    let tool = game.stack(item);
    let picked = enchant(tool.extra.as_deref(), "fortune");
    let silk = focus.rank("silk_touch") > 0 || enchant(tool.extra.as_deref(), "silk_touch") > 0;
    let mut drops = Vec::new();
    if silk {
        drops.push(Stack {
            item: game.native_block(at),
            count: 1,
            damage: 0,
            extra: None,
        });
    } else {
        let rounds = 1 + (i32::from(focus.rank("treasure")) - picked).max(0);
        for _ in 0..rounds {
            drops.extend(game.block_drops_with(at, &tool));
        }
    }
    game.set_block(at, AIR);
    spill(game, offset(base, STEPS[side], 1), side, drops);
    let mut worn = tool;
    worn.damage += 1;
    *slot = if worn.damage >= DURABILITY {
        None
    } else {
        game.engine(&worn)
    };
}

fn lamp_clear(game: &mut Game<'_>, base: [i32; 3], pos: [i32; 3], step: [i32; 3]) {
    if !STEPS
        .iter()
        .any(|s| game.native_block(sum(base, *s)).starts_with(LAMP))
    {
        return;
    }
    let at = offset(
        pos,
        step,
        1 + game.game_time().rem_euclid(i64::from(bore::DEPTH)) as i32,
    );
    if game.is_loaded(at)
        && game.native_light(at).1 < 15
        && plain(game, at)
        && !ward::guards(&mut *game.host, at, 0)
    {
        game.set_block(at, AIR);
    }
}

fn screen_data(focus: Option<&FocusStack>, pick: Option<&Stack>) -> Vec<i32> {
    let mut data = vec![0; DATA_LEN];
    let (Some(focus), Some(pick)) = (focus, pick) else {
        return data;
    };
    let picked = enchant(pick.extra.as_deref(), "fortune");
    data[DATA_WIDTH] = bore::width(focus.rank("enlarge"));
    data[DATA_SPEED] = bore::speed(
        focus.rank("potency"),
        enchant(pick.extra.as_deref(), "efficiency"),
    );
    data[DATA_FORTUNE] = bore::fortune(focus.rank("treasure"), picked);
    data[DATA_SILK] =
        i32::from(focus.rank("silk_touch") > 0 || enchant(pick.extra.as_deref(), "silk_touch") > 0);
    data[DATA_DOWSING] = i32::from(enchant(pick.extra.as_deref(), "dowsing") > 0);
    data
}

fn repair(game: &mut Game<'_>, pos: [i32; 3], entity: &mut Entity, saved: &mut Saved) {
    let Some(item) = entity.items[PICK].as_ref().cloned() else {
        saved.owed.clear();
        return;
    };
    let stack = game.stack(&item);
    let level = enchant(stack.extra.as_deref(), "repair").min(2);
    if level == 0 || stack.damage == 0 {
        saved.owed.clear();
        return;
    }
    let time = game.game_time();
    if saved.owed.is_empty() {
        if time % 40 != 0 {
            return;
        }
        let mut primal = AspectList::new();
        deconstruction::primals(&tags::of(&stack), &mut primal, 0);
        if primal.iter().next().is_none() {
            return;
        }
        saved.owed = primal
            .iter()
            .map(|(tag, n)| {
                let cost = (f64::from(2 * n).sqrt() * f64::from(level)).ceil() as i32;
                (tag.to_owned(), cost)
            })
            .collect();
    }
    if time % 5 != 0 {
        return;
    }
    for (tag, left) in saved.owed.iter_mut() {
        if *left > 0 {
            *left -= relay::draw(&mut *game.host, pos, tag, *left);
        }
    }
    if saved.owed.iter().all(|(_, left)| *left <= 0) {
        let mut worn = stack;
        worn.damage -= 1;
        entity.items[PICK] = game.engine(&worn);
        saved.owed.clear();
    }
}

fn work(game: &mut Game<'_>, pos: [i32; 3], entity: &mut Entity, saved: &mut Saved, drawn: i32) {
    saved.buffer = bore::gain(drawn, saved.buffer);
    repair(game, pos, entity, saved);
    let step = STEPS[facing(game, pos)];
    let base = [pos[0], pos[1] - 1, pos[2]];
    let side = base_side(game, base);
    let powered = game.native_neighbor_signal(pos) > 0 || game.native_neighbor_signal(base) > 0;
    let focus = focus_in(&entity.items);
    let pick_stack = entity.items[PICK].as_ref().map(|s| game.stack(s));
    let pick_ok = pick_stack
        .as_ref()
        .is_some_and(|p| p.item.ends_with("_pickaxe") && p.damage + 1 < DURABILITY);
    let focus_ok = focus
        .as_ref()
        .is_some_and(|f| f.kind == FocusKind::Excavation);
    entity.data = screen_data(focus.as_ref(), pick_stack.as_ref());
    let warn = pick_stack
        .as_ref()
        .is_some_and(|p| p.damage + 1 >= DURABILITY);
    entity.data[DATA_WARN] = i32::from(warn);
    if !(focus_ok && pick_ok && powered) {
        saved.target = None;
        saved.progress = 0;
        return;
    }
    let Some(focus) = focus else {
        return;
    };
    let speed = entity.data[DATA_SPEED];
    if saved.pause > 0 {
        saved.pause -= 1;
        return;
    }
    if let Some(at) = saved.target {
        if !plain(game, at) {
            saved.target = None;
            saved.progress = 0;
            return;
        }
        if let Some(look) = LOOK.get() {
            let centre = [
                f64::from(at[0]) + 0.5,
                f64::from(at[1]) + 0.5,
                f64::from(at[2]) + 0.5,
            ];
            game.level.send_particles(
                game.host,
                &ParticleOptions::simple(*look),
                None,
                centre,
                [0.05; 3],
                0.0,
                1,
            );
        }
        saved.progress += 1;
        if saved.progress < saved.need {
            return;
        }
        dig(game, base, side, at, &focus, &mut entity.items[PICK]);
        lamp_clear(game, base, pos, step);
        saved.buffer = (saved.buffer - 1).max(0);
        saved.pause = bore::pause(speed, saved.hard, saved.buffer < 1);
        saved.target = None;
        saved.progress = 0;
    } else {
        match search(game, pos, step, bore::radius(focus.rank("enlarge"))) {
            Some((at, h)) => {
                saved.target = Some(at);
                saved.hard = h;
                saved.need = bore::count(speed, h, saved.buffer < 1);
                saved.progress = 0;
            }
            None => saved.pause = IDLE_PAUSE,
        }
    }
}

fn tick(host: &mut dyn ServerHost, pos: [i32; 3], entity: &mut Entity) {
    let mut saved: Saved = machine::get(&entity.nbt, KEY).unwrap_or_default();
    let drawn = relay::draw(host, pos, "entropy", bore::DRAW);
    let base = [pos[0], pos[1] - 1, pos[2]];
    if saved.buffer < bore::CAP
        && (0..DIRS.len()).any(|side| essentia::take(host, base, side, "entropy", 1) > 0)
    {
        saved.buffer += bore::CAP;
    }
    if let Some(mut game) = Game::new(host) {
        work(&mut game, pos, entity, &mut saved, drawn);
    }
    machine::put(&mut entity.nbt, KEY, &saved);
}

pub fn right_click(host: &mut dyn ServerHost, event: &mut RightClickBlockEvent<'_>) {
    let pos = event.click.pos;
    let player = event.click.player;
    let held = wand::held(host, player).is_some();
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let id = game.native_block(pos);
    if !held || (id != HEAD && id != BASE) {
        return;
    }
    event.cancelled = true;
    *event.cancellation_result = InteractionResult::Success;
    let idx = index(event.click.hit.face);
    if id == HEAD {
        game.native_set_block_property(pos, "facing", NAMES[idx]);
    } else {
        game.native_with_mod_block_entity(pos, |other| {
            let mut b: Base = machine::get(&other.nbt, KEY).unwrap_or_default();
            b.side = Some(idx);
            machine::put(&mut other.nbt, KEY, &b);
            Some(())
        });
    }
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_block(pos) != HEAD {
        return;
    }
    let held: Vec<ItemStack> = game.item_slots(pos).into_iter().flatten().collect();
    for item in &held {
        let stack = game.stack(item);
        game.pop_resource(pos, stack);
    }
}

pub fn screen() -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: SLOTS.into_iter().map(Some).collect(),
        inventory_x: 8.0,
        inventory_y: 59.0,
        own_labels: true,
        ..Screen::default()
    }
}

pub fn draw(event: &mut ScreenDrawV2Event<'_>) {
    let data = |i: usize| event.data.get(i).copied().unwrap_or(0);
    let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
    page.text(&format!("Width: {}", data(DATA_WIDTH)), [112.0, 8.0], LABEL);
    page.text(
        &format!("Speed: +{}", data(DATA_SPEED)),
        [112.0, 18.0],
        LABEL,
    );
    page.text("Other properties:", [112.0, 24.0], LABEL);
    let mut y = 34.0;
    if data(DATA_DOWSING) > 0 {
        page.text("Native Clusters", [112.0, y], NATIVE_CLUSTERS);
        y += 9.0;
    }
    if data(DATA_FORTUNE) > 0 {
        page.text(
            &format!("Fortune {}", data(DATA_FORTUNE)),
            [112.0, y],
            FORTUNE_TEXT,
        );
        y += 9.0;
    }
    if data(DATA_SILK) > 0 {
        page.text("Silk Touch", [112.0, y], SILK_TEXT);
    }
    if data(DATA_WARN) > 0 {
        page.fill([74.0, 18.0, 16.0, 16.0], WARN);
    }
}

struct SlotRules;

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        event.may_place &= match event.slot {
            FOCUS => stack::read::<FocusStack>(event.stack, "focus")
                .is_some_and(|f| f.kind == FocusKind::Excavation),
            PICK => is_pick(host, event.stack.item()),
            _ => true,
        };
    }
}

fn is_pick(host: &dyn Host, item: ItemKey) -> bool {
    let tags = host.tags();
    let key = Identifier::parse(PICK_TAG)
        .ok()
        .and_then(|id| tags.key(&id));
    key.and_then(|tag| tags.is_in_tag(item, tag)) == Some(true)
}

struct Head;

#[mod_api::horizon_part]
impl BlockEntityPart for Head {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(host, event.pos, &mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen())
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        draw(event);
    }
}

#[mod_api::horizon_part]
impl BlockPart for Head {}

struct Plinth;

#[mod_api::horizon_part]
impl BlockEntityPart for Plinth {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }
}

#[mod_api::horizon_part]
impl BlockPart for Plinth {}

fn container() -> ModContainer {
    ModContainer {
        slots: 2,
        menu: Some(HEAD.into()),
        inputs: vec![FOCUS, PICK],
        outputs: vec![FOCUS, PICK],
        faces: std::array::from_fn(|_| vec![FOCUS, PICK]),
    }
}

pub fn register(r: &mut dyn Registrar) {
    LOOK.get_or_init(|| r.particle_key("minecraft:electric_spark"));
    r.menu_part(HEAD, SlotRules);
    let head = r
        .block_entity_type("arcane_bore")
        .blocks(&["arcane_bore"])
        .build();
    if let Err(error) = r.block_entity_part(&head, Head) {
        log::error!("{HEAD}: {error:?}");
    }
    let base = r
        .block_entity_type("arcane_bore_base")
        .blocks(&["arcane_bore_base"])
        .build();
    if let Err(error) = r.block_entity_part(&base, Plinth) {
        log::error!("{BASE}: {error:?}");
    }
    let block = r.block_key(HEAD);
    r.block_container(&block, container());
}
