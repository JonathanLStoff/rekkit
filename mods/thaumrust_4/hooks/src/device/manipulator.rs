use crate::device::relay;
use crate::stack;
use mod_api::*;
use rekkit_hooks::Entity;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use rekkit_hooks::page::{LABEL, Page};
use serde::{Deserialize, Serialize};
use tc::aspect::{AspectList, reduce};
use tc::focus::{FocusStack, UPGRADES, Upgrade};

pub const BLOCK: &str = "thaumrust_4:focal_manipulator";
const KEY: &str = "Manipulator";
const TEXTURE: &str = "thaumrust_4:gui/gui_focal_manipulator";
const SLOT: usize = 0;
const SIZE: [f32; 2] = [190.0, 234.0];
const BASE_VIS: i32 = 200;
const XP_PER_RANK: i32 = 8;
const MAX_RANK: u8 = 5;
const DRAW: i32 = 100;
const EVERY: i64 = 5;
const START: i32 = 1;
const PICK: i32 = 10;
const SHOWN: usize = 8;
const BAR: [f32; 4] = [48.0, 88.0, 96.0, 8.0];
const ICON_X: f32 = 48.0;
const ICON_Y: f32 = 104.0;
const DATA_PROGRESS: usize = 0;
const DATA_RANK: usize = 1;
const DATA_XP: usize = 2;
const DATA_VIS: usize = 3;
const DATA_PICK: usize = 4;
const DATA_OFFER: usize = 5;
const DATA_LEN: usize = DATA_OFFER + SHOWN;
const BAR_FILL: u32 = 0xE6_5A_C8_FF;
const ICONS: [u32; SHOWN] = [
    0xFF_E0_5A_3C,
    0xFF_3C_A0_E0,
    0xFF_E0_C4_3C,
    0xFF_6C_E0_5A,
    0xFF_B0_5A_E0,
    0xFF_E0_8A_3C,
    0xFF_3C_E0_C4,
    0xFF_E0_3C_A0,
];

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    pick: Option<String>,
    job: Option<Job>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Job {
    base: FocusStack,
    upgrade: String,
    left: Vec<(String, i32)>,
    total: i32,
}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(BLOCK, SlotRules);
    let entity = r
        .block_entity_type("focal_manipulator")
        .blocks(&["focal_manipulator"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Manipulator) {
        log::error!("{BLOCK}: {error:?}");
    }
    let block = r.block_key(BLOCK);
    r.block_container(&block, container());
}

fn container() -> ModContainer {
    ModContainer {
        slots: 1,
        menu: Some(BLOCK.into()),
        inputs: vec![SLOT],
        outputs: vec![SLOT],
        faces: std::array::from_fn(|_| vec![SLOT]),
    }
}

fn focus_in(items: &[Option<ItemStack>]) -> Option<FocusStack> {
    items[SLOT]
        .as_ref()
        .and_then(|stack| stack::read::<FocusStack>(stack, "focus"))
}

fn next_rank(focus: &FocusStack) -> u8 {
    focus.upgrades.len() as u8 + 1
}

fn offered(focus: &FocusStack) -> Vec<&'static Upgrade> {
    let rank = next_rank(focus);
    if rank > MAX_RANK {
        return Vec::new();
    }
    focus.offered_at(rank)
}

fn price(up: &Upgrade, rank: u8) -> AspectList {
    let mut list = AspectList::new();
    for &(tag, _) in up.aspects {
        list.add(tag, BASE_VIS << (rank - 1));
    }
    reduce(&list)
}

fn sum(list: &AspectList) -> i32 {
    list.iter().map(|(_, n)| n).sum()
}

fn progress(job: &Job) -> i32 {
    let left: i32 = job.left.iter().map(|(_, n)| n).sum();
    if job.total <= 0 {
        return 0;
    }
    ((job.total - left) * 96 / job.total).clamp(0, 96)
}

fn index_of(up: &Upgrade) -> i32 {
    UPGRADES
        .iter()
        .position(|u| u.id == up.id)
        .map_or(0, |i| i as i32 + 1)
}

fn screen_data(saved: &Saved, focus: Option<&FocusStack>) -> Vec<i32> {
    let mut data = vec![0; DATA_LEN];
    if let Some(job) = &saved.job {
        data[DATA_PROGRESS] = progress(job);
    }
    let Some(focus) = focus else {
        return data;
    };
    let rank = next_rank(focus);
    let offers = offered(focus);
    data[DATA_RANK] = i32::from(rank);
    data[DATA_XP] = i32::from(rank) * XP_PER_RANK;
    for (i, up) in offers.iter().take(SHOWN).enumerate() {
        data[DATA_OFFER + i] = index_of(up);
        if saved.pick.as_deref() == Some(up.id) {
            data[DATA_PICK] = i as i32 + 1;
            data[DATA_VIS] = sum(&price(up, rank));
        }
    }
    data
}

fn select(saved: &mut Saved, focus: &FocusStack, index: usize) {
    let Some(up) = offered(focus).get(index).copied() else {
        return;
    };
    saved.pick = if saved.pick.as_deref() == Some(up.id) {
        None
    } else {
        Some(up.id.to_owned())
    };
}

fn start(host: &mut dyn ServerHost, player: u128, items: &[Option<ItemStack>], saved: &mut Saved) {
    if saved.job.is_some() {
        return;
    }
    let Some(focus) = focus_in(items) else {
        return;
    };
    let rank = next_rank(&focus);
    let Some(id) = saved.pick.clone() else {
        return;
    };
    let Some(up) = offered(&focus).into_iter().find(|u| u.id == id) else {
        return;
    };
    let levels = i32::from(rank) * XP_PER_RANK;
    let Some(p) = host.player(player) else {
        return;
    };
    if p.is_creative(&*host) != Some(true) {
        let Some(xp) = p.experience(&*host) else {
            return;
        };
        if xp.level < levels || !p.set_experience_levels(host, xp.level - levels) {
            return;
        }
    }
    let cost = price(up, rank);
    let left: Vec<(String, i32)> = cost.iter().map(|(t, n)| (t.to_owned(), n)).collect();
    saved.job = Some(Job {
        base: focus,
        upgrade: id,
        total: sum(&cost),
        left,
    });
    saved.pick = None;
}

fn tick(host: &mut dyn ServerHost, pos: [i32; 3], entity: &mut Entity) {
    let mut saved: Saved = machine::get(&entity.nbt, KEY).unwrap_or_default();
    let now = Game::new(host).map_or(0, |g| g.game_time());
    if let Some(mut job) = saved.job.take() {
        let focus = focus_in(&entity.items);
        let valid = focus.as_ref().is_some_and(|f| *f == job.base);
        if valid && now % EVERY == 0 {
            for (tag, left) in job.left.iter_mut() {
                if *left > 0 {
                    *left -= relay::draw(host, pos, tag, (*left).min(DRAW));
                }
            }
            job.left.retain(|(_, n)| *n > 0);
        }
        if valid && job.left.is_empty() {
            if let (Some(mut focus), Some(stack)) = (focus, entity.items[SLOT].as_mut()) {
                let level = focus.rank(&job.upgrade) + 1;
                focus.upgrades.insert(job.upgrade.clone(), level);
                stack::write(stack, "focus", &focus);
            }
        } else if valid {
            saved.job = Some(job);
        }
    }
    entity.data = screen_data(&saved, focus_in(&entity.items).as_ref());
    machine::put(&mut entity.nbt, KEY, &saved);
}

fn act(host: &mut dyn ServerHost, player: u128, entity: &mut Entity, code: i32) {
    let mut saved: Saved = machine::get(&entity.nbt, KEY).unwrap_or_default();
    if saved.job.is_some() && code != START {
        return;
    }
    if code == START {
        start(host, player, &entity.items, &mut saved);
    } else if code >= PICK {
        let Some(focus) = focus_in(&entity.items) else {
            return;
        };
        select(&mut saved, &focus, (code - PICK) as usize);
    } else {
        return;
    }
    machine::put(&mut entity.nbt, KEY, &saved);
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_block(pos) != BLOCK {
        return;
    }
    let held: Vec<ItemStack> = game.item_slots(pos).into_iter().flatten().collect();
    for item in &held {
        let stack = game.stack(item);
        game.pop_resource(pos, stack);
    }
}

pub fn click(event: &mut ScreenClickEvent<'_>) -> Option<i32> {
    let at = event.at;
    if inside(at, BAR) {
        return Some(START);
    }
    (0..SHOWN)
        .find(|&i| inside(at, [ICON_X + 16.0 * i as f32, ICON_Y, 16.0, 16.0]))
        .map(|i| PICK + i as i32)
}

fn inside(at: [f32; 2], [x, y, w, h]: [f32; 4]) -> bool {
    at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h
}

pub fn screen() -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: [[80.0, 40.0]].into_iter().map(Some).collect(),
        inventory_x: 16.0,
        inventory_y: 151.0,
        own_labels: true,
        ..Screen::default()
    }
}

pub fn draw(event: &mut ScreenDrawV2Event<'_>) {
    let data = |i: usize| event.data.get(i).copied().unwrap_or(0);
    let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
    page.text("Focal Manipulator", [48.0, 12.0], LABEL);
    page.text(&format!("Rank {}", data(DATA_RANK)), [48.0, 64.0], LABEL);
    page.text(&format!("XP {}", data(DATA_XP)), [125.0, 64.0], 0xAAAAAA);
    let done = data(DATA_PROGRESS).clamp(0, 96) as f32;
    if done > 0.0 {
        page.fill([BAR[0], BAR[1], done, BAR[3]], BAR_FILL);
    }
    for (i, icon) in ICONS.iter().enumerate() {
        if data(DATA_OFFER + i) <= 0 {
            continue;
        }
        let at = [ICON_X + 16.0 * i as f32, ICON_Y];
        if data(DATA_PICK) == i as i32 + 1 {
            page.fill([at[0] - 2.0, at[1] - 2.0, 20.0, 20.0], 0xFF_FF_FF_FF);
        }
        page.fill([at[0], at[1], 16.0, 16.0], *icon);
    }
    page.text(&format!("Vis {}", data(DATA_VIS)), [48.0, 128.0], LABEL);
}

struct SlotRules;

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        if event.slot == SLOT {
            event.may_place &= stack::read::<FocusStack>(event.stack, "focus").is_some();
        }
    }
}

struct Manipulator;

#[mod_api::horizon_part]
impl BlockEntityPart for Manipulator {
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

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let mut entity = Entity::new(String::new(), (*event.entity).clone());
        act(host, event.context.player, &mut entity, event.context.id);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen())
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        click(event)
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        draw(event);
    }
}

#[mod_api::horizon_part]
impl BlockPart for Manipulator {}
