use crate::worktable::PRIMALS;
use crate::{essentia, knowledge, tags};
use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use rekkit_hooks::page::{LABEL, Page};
use serde::{Deserialize, Serialize};
use tc::aspect::{AspectList, find, is_primal};
use tc::trees::Dice;

pub const BLOCK: &str = "thaumrust_4:deconstruction_table";
const KEY: &str = "Deconstruction";
const TEXTURE: &str = "thaumrust_4:gui/gui_deconstruction_table";
const SIZE: [f32; 2] = [176.0, 166.0];
const SLOT: [f32; 2] = [64.0, 16.0];
const CLAIM: i32 = 1;
const CLAIM_BOX: [f32; 4] = [64.0, 48.0, 16.0, 16.0];
const GAUGE_X: f32 = 93.0;
const GAUGE_BOTTOM: f32 = 61.0;
const GAUGE_H: i32 = 46;
const GAUGE_FILL: u32 = 0xFF_D0_8A_3C;
const DATA_PROGRESS: usize = 0;
const DATA_ASPECT: usize = 1;
const ASPECT_COLORS: [u32; 6] = [
    0xFF_E8_E8_F0,
    0xFF_5A_B0_3C,
    0xFF_E0_4A_2C,
    0xFF_3C_8A_E0,
    0xFF_F0_F0_C8,
    0xFF_6A_2C_8A,
];
const TIME: i32 = 40;
const SCALE: u32 = 80;
const DEPTH: u8 = 8;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    timer: i32,
    aspect: Option<String>,
}

fn load(nbt: &Compound) -> Saved {
    machine::get(nbt, KEY).unwrap_or_default()
}

pub fn primals(list: &AspectList, out: &mut AspectList, depth: u8) {
    for (tag, n) in list.iter() {
        if is_primal(tag) {
            out.add(tag, n);
        } else if depth < DEPTH
            && let Some((a, b)) = find(tag).and_then(|x| x.parts)
        {
            for part in [a, b] {
                let mut one = AspectList::new();
                one.add(part, n);
                primals(&one, out, depth + 1);
            }
        }
    }
}

fn tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let Some(game) = Game::new(host) else {
        return;
    };
    let time = game.game_time();
    let view = &mut *event.entity;
    let mut mix = essentia::seed(pos, time);
    let mut saved = load(&view.nbt);
    let held = view
        .items
        .first()
        .and_then(|s| s.as_ref())
        .map(|s| game.stack(s));
    let tagged = held.as_ref().is_some_and(|s| !tags::of(s).is_empty());
    if saved.aspect.is_none() && tagged {
        if saved.timer > 0 {
            saved.timer -= 1;
        } else {
            saved.timer = TIME;
            let mut reduced = AspectList::new();
            let whole = held.as_ref().map(tags::of).unwrap_or_default();
            primals(&whole, &mut reduced, 0);
            let total = reduced.visible_size().max(0) as u32;
            view.items[0] = view.items[0].take().and_then(|s| s.shrink(1));
            if total >= SCALE || mix.below(SCALE) < total {
                let kinds: Vec<&str> = reduced.iter().map(|(tag, _)| tag).collect();
                if !kinds.is_empty() {
                    let pick = kinds[mix.below(kinds.len() as u32) as usize];
                    saved.aspect = Some(pick.to_owned());
                }
            }
        }
    } else if !tagged {
        saved.timer = TIME;
    }
    let progress = if saved.aspect.is_none() && tagged {
        ((TIME - saved.timer) * GAUGE_H / TIME).clamp(0, GAUGE_H)
    } else {
        0
    };
    let aspect = saved
        .aspect
        .as_deref()
        .and_then(|a| PRIMALS.iter().position(|p| *p == a))
        .map_or(0, |i| i as i32 + 1);
    view.data = vec![progress, aspect];
    machine::put(&mut view.nbt, KEY, &saved);
}

fn claim(host: &mut dyn ServerHost, player: u128, nbt: &mut Compound) {
    let mut saved = load(nbt);
    let Some(aspect) = saved.aspect.take() else {
        return;
    };
    machine::put(nbt, KEY, &saved);
    knowledge::change(host, player, |know| {
        *know.pools.entry(aspect).or_insert(0) += 1;
    });
}

fn inside(at: [f32; 2], [x, y, w, h]: [f32; 4]) -> bool {
    at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h
}

pub fn click(event: &mut ScreenClickEvent<'_>) -> Option<i32> {
    inside(event.at, CLAIM_BOX).then_some(CLAIM)
}

pub fn screen() -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: [SLOT].into_iter().map(Some).collect(),
        inventory_x: 8.0,
        inventory_y: 84.0,
        own_labels: true,
        ..Screen::default()
    }
}

pub fn draw(event: &mut ScreenDrawV2Event<'_>) {
    let data = |i: usize| event.data.get(i).copied().unwrap_or(0);
    let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
    page.text("Deconstruction Table", [8.0, 6.0], LABEL);
    let done = data(DATA_PROGRESS).clamp(0, GAUGE_H) as f32;
    if done > 0.0 {
        page.fill([GAUGE_X, GAUGE_BOTTOM - done, 9.0, done], GAUGE_FILL);
    }
    let aspect = data(DATA_ASPECT);
    if aspect > 0
        && let Some(rgb) = ASPECT_COLORS.get((aspect - 1) as usize)
    {
        page.fill(
            [CLAIM_BOX[0], CLAIM_BOX[1], CLAIM_BOX[2], CLAIM_BOX[3]],
            *rgb,
        );
    }
}

struct Deconstruction;

#[mod_api::horizon_part]
impl BlockPart for Deconstruction {}

#[mod_api::horizon_part]
impl BlockEntityPart for Deconstruction {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == BLOCK {
            event.ticks = true;
        }
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tick(host, event);
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if event.context.id == CLAIM {
            claim(host, event.context.player, &mut event.entity.nbt);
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

pub fn right_click(mut game: Game<'_>, event: &mut RightClickBlockEvent<'_>) {
    let pos = event.click.pos;
    if game.native_block(pos).as_str() != BLOCK {
        return;
    }
    let Some(held) = game.held().filter(|h| !tags::of(h).is_empty()).cloned() else {
        return;
    };
    if game.item_slots(pos).first().is_some_and(Option::is_none) {
        let one = rekkit_hooks::game::Stack { count: 1, ..held };
        if let Some(item) = game.engine(&one) {
            game.set_item_slot(pos, 0, Some(item));
            game.consume_held();
            game.sync(pos);
            essentia::cancel(event);
        }
    }
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_block(pos).as_str() != BLOCK {
        return;
    }
    for item in game.item_slots(pos).into_iter().flatten() {
        let stack = game.stack(&item);
        game.pop_resource(pos, stack);
    }
}

fn container() -> ModContainer {
    ModContainer {
        slots: 1,
        menu: Some(BLOCK.into()),
        inputs: vec![0],
        outputs: vec![0],
        faces: std::array::from_fn(|_| vec![0]),
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("deconstruction_table")
        .blocks(&["deconstruction_table"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Deconstruction) {
        log::error!("{BLOCK}: {error:?}");
    }
    let block = r.block_key(BLOCK);
    r.block_container(&block, container());
}
