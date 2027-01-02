//! The printer: ink and paper in, printed pages out.

use super::computers;
use cc::computer::{Answer, Data};
use cc::peripherals::{PAGE_HEIGHT, PAGE_WIDTH, Page as Printed};
use mod_api::*;
use rekkit_hooks::page::{LABEL as GREY, Page};
use rekkit_hooks::{Game, Stack, bridge, machine};
use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::sync::OnceLock;

const NAME: &str = "printer";
const PAGE: &str = "computercraft:printed_page";
const PAPER: &str = "minecraft:paper";
const INK: u32 = 0;
const INPUTS: RangeInclusive<u32> = 1..=6;
const OUTPUTS: RangeInclusive<u32> = 7..=12;
const MENU: usize = 18;
const SIZE: [f32; 2] = [176.0, 166.0];
/// A printout's data: its title, its lines, and a hex digit for the colour of each character.
pub const TITLE: &str = "title";
pub const TEXT: &str = "text";
pub const COLOURS: &str = "colours";
/// The dyes by the number of their colour.
const DYES: [&str; 16] = [
    "black",
    "red",
    "green",
    "brown",
    "blue",
    "purple",
    "cyan",
    "light_gray",
    "gray",
    "pink",
    "lime",
    "yellow",
    "light_blue",
    "magenta",
    "orange",
    "white",
];

struct Keys {
    dyes: Vec<ItemKey>,
    papers: [ItemKey; 2],
}

static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let dyes = DYES.map(|dye| r.item_key(&format!("minecraft:{dye}_dye")));
    let papers = [PAPER, PAGE].map(|item| r.item_key(item));
    let _ = KEYS.set(Keys {
        dyes: dyes.into(),
        papers,
    });
    let entity = r.block_entity_type(NAME).blocks(&[NAME]).build();
    if let Err(error) = r.block_entity_part(&entity, Printer) {
        log::error!("computercraft:{NAME}: {error:?}");
    }
    let block = r.block_key(&format!("computercraft:{NAME}"));
    let slots = |range: RangeInclusive<u32>| range.map(|slot| slot as usize).collect::<Vec<_>>();
    // shortcut: pages leave only below; the original also gives them at its front, which a table cannot know.
    let ink = || vec![INK as usize];
    let container = ModContainer {
        slots: MENU,
        menu: Some("computercraft:generic_9x2".into()),
        inputs: slots(INK..=*INPUTS.end()),
        outputs: slots(OUTPUTS),
        faces: [slots(OUTPUTS), slots(INPUTS), ink(), ink(), ink(), ink()],
    };
    r.block_container(&block, container);
}

fn ink(item: &str) -> Option<u8> {
    let dye = item.strip_prefix("minecraft:")?.strip_suffix("_dye")?;
    DYES.iter().position(|d| *d == dye).map(|n| n as u8)
}

fn is_paper(item: &str) -> bool {
    item == PAPER || item == PAGE
}

fn slot(game: &Game, pos: [i32; 3], slot: u32) -> Option<Stack> {
    let stack = game.item_slot(pos, slot)?;
    Some(game.stack(&stack)).filter(|s| s.count > 0)
}

fn take_one(game: &mut Game, pos: [i32; 3], slot: u32, mut stack: Stack) {
    stack.count -= 1;
    let rest = (stack.count > 0).then(|| game.engine(&stack)).flatten();
    game.set_item_slot(pos, slot, rest);
}

/// The page that is being printed.
fn page(game: &mut Game, pos: [i32; 3]) -> Option<Printed> {
    game.native_with_mod_block_entity(pos, |other| machine::load::<Option<Printed>>(&other.nbt))??
}

fn keep(game: &mut Game, pos: [i32; 3], page: Option<&Printed>) {
    game.native_with_mod_block_entity(pos, |other| machine::store(&mut other.nbt, &page));
    game.sync(pos);
}

/// `inputPage`: uses an ink and a paper; a printed page keeps what is on it.
fn start(game: &mut Game, pos: [i32; 3]) -> Option<Printed> {
    let dye = slot(game, pos, INK)?;
    let colour = ink(&dye.item)?;
    let papers = |n: &u32| slot(game, pos, *n).is_some_and(|s| is_paper(&s.item));
    let from = INPUTS.into_iter().find(papers)?;
    let paper = slot(game, pos, from)?;
    let mut page = Printed::new(colour);
    if paper.item == PAGE {
        let mut data = bridge::custom_data_text(paper.extra.as_deref());
        page.title = data.remove(TITLE).unwrap_or_default();
        let text = data.remove(TEXT).unwrap_or_default();
        let colours = data.remove(COLOURS).unwrap_or_default();
        let places = (0..PAGE_HEIGHT).flat_map(|y| (0..PAGE_WIDTH).map(move |x| (x, y)));
        let glyphs = |text: &str| -> Vec<Vec<char>> {
            text.split('\n').map(|l| l.chars().collect()).collect()
        };
        let (text, colours) = (glyphs(&text), glyphs(&colours));
        for (cell, (x, y)) in page.text.cells.iter_mut().zip(places) {
            let at = |lines: &[Vec<char>]| lines.get(y as usize)?.get(x as usize).copied();
            if let Some(c) = at(&text) {
                cell.byte = u8::try_from(c).unwrap_or(b'?');
            }
            if let Some(colour) = at(&colours).and_then(|c| c.to_digit(16)) {
                cell.text = colour as u8;
            }
        }
    }
    take_one(game, pos, INK, dye);
    take_one(game, pos, from, paper);
    Some(page)
}

/// `outputPage`: false when the tray is full.
fn finish(game: &mut Game, pos: [i32; 3], page: &Printed) -> bool {
    let empty = |n: &u32| slot(game, pos, *n).is_none();
    let Some(to) = OUTPUTS.into_iter().find(empty) else {
        return false;
    };
    let hex = |c: u8| char::from_digit(u32::from(c & 15), 16).unwrap_or('0');
    let rows = |f: &dyn Fn(&cc::terminal::Cell) -> char| {
        let rows =
            (0..page.text.height).map(|y| page.text.row(y).iter().map(f).collect::<String>());
        rows.collect::<Vec<_>>().join("\n")
    };
    let data = HashMap::from([
        (TITLE.to_string(), page.title.clone()),
        (TEXT.to_string(), rows(&|c| char::from(c.byte))),
        (COLOURS.to_string(), rows(&|c| hex(c.text))),
    ]);
    let plain = Stack {
        item: PAGE.into(),
        count: 1,
        damage: 0,
        extra: None,
    };
    let Some(mut stack) = game.engine(&plain) else {
        return false;
    };
    bridge::set_custom_data(&mut stack, &data, None);
    game.set_item_slot(pos, to, Some(stack))
}

pub fn call(game: &mut Game, pos: [i32; 3], name: &str, args: &[Data]) -> Answer {
    let mut now = page(game, pos);
    if let Some(answer) = Printed::call(now.as_mut(), name, args) {
        if answer.is_ok() && now.is_some() && !name.starts_with("get") {
            keep(game, pos, now.as_ref());
        }
        return answer;
    }
    Ok(match name {
        "newPage" => {
            if let Some(old) = &now {
                if !finish(game, pos, old) {
                    return Ok(vec![false.into()]);
                }
                keep(game, pos, None);
            }
            let new = start(game, pos);
            if new.is_some() {
                keep(game, pos, new.as_ref());
            }
            vec![new.is_some().into()]
        }
        "endPage" => {
            let Some(old) = &now else {
                return Err("Page not started".into());
            };
            let done = finish(game, pos, old);
            if done {
                keep(game, pos, None);
            }
            vec![done.into()]
        }
        "getInkLevel" => {
            let dye = slot(game, pos, INK).filter(|s| ink(&s.item).is_some());
            vec![dye.map_or(0.0, |s| s.count as f64).into()]
        }
        "getPaperLevel" => {
            let papers = INPUTS.filter_map(|n| slot(game, pos, n));
            let papers = papers.filter(|s| is_paper(&s.item));
            vec![papers.map(|s| s.count as f64).sum::<f64>().into()]
        }
        _ => Vec::new(),
    })
}

#[derive(Clone, Copy)]
struct Printer;

#[mod_api::horizon_part]
impl BlockPart for Printer {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(computers::toward_player(level, event))
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Printer {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    /// The face shows paper in the slots above and below.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let holds = |slots: RangeInclusive<u32>| {
            let mut stacks = slots.filter_map(|n| event.entity.items.get(n as usize)?.as_ref());
            stacks.any(|stack| is_paper(&game.stack(stack).item))
        };
        let paper = u8::from(holds(INPUTS)) + 2 * u8::from(holds(OUTPUTS));
        game.native_set_block_property(event.pos, "paper", &paper.to_string());
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let printing = machine::load::<Option<Printed>>(&event.entity.nbt).flatten();
        let mut sent = Compound::default();
        machine::put(&mut sent, "printing", &printing.is_some());
        Some(sent)
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let (keys, item) = (KEYS.get()?, event.stack.item());
        Some(match event.slot {
            INK => keys.dyes.contains(&item),
            1..=6 => keys.papers.contains(&item),
            _ => false,
        })
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let row = |y: f32| (0..6).map(move |i| Some([61.0 + i as f32 * 18.0, y]));
        let mut slots = vec![Some([13.0, 35.0])];
        slots.extend(row(22.0).chain(row(49.0)));
        slots.resize(MENU, None);
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots,
            inventory_x: 8.0,
            inventory_y: 84.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let texture = "computercraft:gui/printer";
        let mut page = Page::new(event.draw, event.origin, texture, SIZE);
        let level = host.client_session().client_level();
        let data = level
            .zip(event.pos)
            .and_then(|(level, pos)| host.block_entity(level, pos)?.data(host));
        let printing = data.is_some_and(|nbt| machine::get(&nbt, "printing").unwrap_or(false));
        if printing {
            page.part([34.0, 21.0], [176.0, 0.0], [25.0, 45.0]);
        }
        page.title("Printer", SIZE[0], 6.0);
        page.text("Inventory", [8.0, 72.0], GREY);
    }
}
