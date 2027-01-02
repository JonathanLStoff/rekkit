//! Monitors: blocks of one kind and facing join to a screen that computers write on.

use super::computers::{self, Place, beside, front, sides};
use cc::computer::{Answer, Data, SIDES, term_call};
use cc::monitors::{self, ALONE, BORDER, MARGIN, MAX_HEIGHT, MAX_WIDTH, Part, Wall, characters};
use cc::peripherals::text_scale;
use cc::terminal::{PALETTE, Terminal};
use mod_api::*;
use rekkit_hooks::game::Other;
use rekkit_hooks::{Game, machine};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

const BLOCKS: [&str; 2] = ["monitor", "advanced_monitor"];
/// The block's data: its place in the screen, and on the first block what the screen shows.
const PART: &str = "part";
const SHOWN: &str = "shown";
const FULL_BRIGHT: u32 = 0xF0F0;
const WHITE: &str = "computercraft:block/white";
/// Blocks from the face to the picture, and between its layers.
const LAYER: f32 = 0.002;

struct Picture {
    term: Terminal,
    /// Half steps of `setTextScale`.
    scale: i32,
    /// The computers on it: their block and side, the start they are in, the tick they last asked.
    users: HashMap<(Place, usize), (u32, u64)>,
}

/// The screens in use, by the block at their bottom left.
static PICTURES: LazyLock<Mutex<HashMap<Place, Picture>>> = LazyLock::new(Mutex::default);

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type("monitor").blocks(&BLOCKS).build();
    if let Err(error) = r.block_entity_part(&entity, Monitor) {
        log::error!("computercraft:monitor: {error:?}");
    }
}

pub fn stopped() {
    if let Ok(mut pictures) = PICTURES.lock() {
        pictures.clear();
    }
}

fn place(game: &Game, pos: [i32; 3]) -> Place {
    (game.level.dimension_id().to_string(), pos)
}

fn moved(pos: [i32; 3], to: Direction, by: i32) -> [i32; 3] {
    let step = beside([0; 3], to);
    std::array::from_fn(|i| pos[i] + step[i] * by)
}

/// The monitors of one kind and facing around the one at `base`, which is at (0, 0).
struct Plane {
    base: [i32; 3],
    right: Direction,
    parts: HashMap<(i32, i32), Part>,
    changed: HashMap<(i32, i32), Part>,
}

impl Wall for Plane {
    fn part(&self, at: (i32, i32)) -> Option<Part> {
        self.parts.get(&at).copied()
    }

    fn set(&mut self, at: (i32, i32), part: Part) {
        self.parts.insert(at, part);
        self.changed.insert(at, part);
    }
}

impl Plane {
    /// Reads the blocks; `own` stands for the one at `base`, whose block entity is ticking.
    fn read(game: &mut Game, base: [i32; 3], own: Option<Part>) -> Self {
        let mut plane = Self {
            base,
            right: right(game, base),
            parts: HashMap::new(),
            changed: HashMap::new(),
        };
        let kind = game.native_block(base);
        for y in 1 - 2 * MAX_HEIGHT..2 * MAX_HEIGHT {
            for x in 1 - 2 * MAX_WIDTH..2 * MAX_WIDTH {
                let pos = plane.pos((x, y));
                let part = if (x, y) == (0, 0) {
                    own
                } else if game.native_block(pos) == kind && right(game, pos) == plane.right {
                    let read = |other: &mut Other| machine::get(&other.nbt, PART);
                    let part = game.native_with_mod_block_entity(pos, read);
                    Some(part.flatten().unwrap_or(ALONE))
                } else {
                    None
                };
                if let Some(part) = part {
                    plane.parts.insert((x, y), part);
                }
            }
        }
        plane
    }

    fn pos(&self, (x, y): (i32, i32)) -> [i32; 3] {
        let [bx, by, bz] = moved(self.base, self.right, x);
        [bx, by + y, bz]
    }

    /// Saves the new parts of the other blocks and moves the pictures; the new part of `base`.
    fn write(self, game: &mut Game) -> Option<Part> {
        let origin = |at: (i32, i32), part: &Part| self.pos(monitors::origin(at, *part));
        if let Ok(mut pictures) = PICTURES.lock() {
            let any = self
                .changed
                .iter()
                .next()
                .map(|(at, part)| origin(*at, part));
            for y in 1 - 2 * MAX_HEIGHT..2 * MAX_HEIGHT {
                for x in 1 - 2 * MAX_WIDTH..2 * MAX_WIDTH {
                    let old = place(game, self.pos((x, y)));
                    if !pictures.contains_key(&old) {
                        continue;
                    }
                    let now = self.parts.get(&(x, y)).map(|part| origin((x, y), part));
                    let Some(new) = now.or(any).map(|pos| place(game, pos)) else {
                        continue;
                    };
                    if new != old
                        && !pictures.contains_key(&new)
                        && let Some(picture) = pictures.remove(&old)
                    {
                        pictures.insert(new, picture);
                    }
                }
            }
        }
        for (at, part) in &self.changed {
            let pos = self.pos(*at);
            if *at != (0, 0) {
                game.native_with_mod_block_entity(pos, |other| {
                    machine::put(&mut other.nbt, PART, part);
                });
                game.sync(pos);
            }
            game.native_set_block_property(pos, "piece", &monitors::piece(*part).to_string());
        }
        self.changed.get(&(0, 0)).copied()
    }
}

/// Where a wall goes on to the right, for who looks at it.
fn right(game: &Game, pos: [i32; 3]) -> Direction {
    sides(front(game, pos), false)[5]
}

/// The new part of the monitor at `pos` when its wall is not as it was.
fn join(game: &mut Game, pos: [i32; 3], own: Option<Part>) -> Option<Part> {
    let Some(part) = own else {
        // Just placed. A block that was swapped in one go leaves a screen that still counts on it.
        let mut plane = Plane::read(game, pos, None);
        let hole = plane.parts.iter().find_map(|(at, part)| {
            let (x, y) = monitors::origin(*at, *part);
            let (x, y) = (-x, -y);
            let inside = (0..part.w).contains(&x) && (0..part.h).contains(&y);
            inside.then_some(Part { x, y, ..*part })
        });
        if let Some(hole) = hole {
            monitors::split(&mut plane, (0, 0), hole);
        }
        plane.set((0, 0), ALONE);
        monitors::expand(&mut plane, (0, 0));
        return plane.write(game);
    };
    let (kind, to) = (game.native_block(pos), right(game, pos));
    let from = monitors::origin((0, 0), part);
    let cell = |x: i32, y: i32| {
        let [bx, by, bz] = moved(pos, to, from.0 + x);
        [bx, by + from.1 + y, bz]
    };
    // The first block looks after all of them, the others after the first.
    let first = part.x == 0 && part.y == 0;
    let (w, h) = if first { (part.w, part.h) } else { (1, 1) };
    let mut gone = None;
    for y in 0..h {
        for x in 0..w {
            let at = cell(x, y);
            if !game.is_loaded(at) {
                return None;
            }
            if game.native_block(at) != kind || right(game, at) != to {
                gone.get_or_insert((x, y));
            }
        }
    }
    let (x, y) = gone?;
    let mut plane = Plane::read(game, pos, own);
    monitors::split(&mut plane, (from.0 + x, from.1 + y), Part { x, y, ..part });
    plane.write(game)
}

/// The first block of the screen a monitor belongs to, and that block's part.
fn screen_of(game: &mut Game, pos: [i32; 3]) -> Option<([i32; 3], Part)> {
    let read = |other: &mut Other| machine::get::<Part>(&other.nbt, PART);
    let part = game.native_with_mod_block_entity(pos, read)??;
    let [x, y, z] = moved(pos, right(game, pos), -part.x);
    Some(([x, y - part.y, z], part))
}

fn sized(part: Part, scale: i32) -> Terminal {
    let (w, h) = characters(part.w, part.h, scale);
    Terminal::new(w, h)
}

/// A running computer has a monitor at its side.
pub fn attach(game: &mut Game, pos: [i32; 3], user: (Place, usize), boot: u32, tick: u64) {
    let Some((first, part)) = screen_of(game, pos) else {
        return;
    };
    let Ok(mut pictures) = PICTURES.lock() else {
        return;
    };
    let picture = pictures
        .entry(place(game, first))
        .or_insert_with(|| Picture {
            term: sized(part, 2),
            scale: 2,
            users: HashMap::new(),
        });
    if picture.users.get(&user).is_some_and(|(b, _)| *b != boot) {
        picture.users.remove(&user);
    }
    if picture.users.is_empty() {
        (picture.term, picture.scale) = (sized(part, 2), 2);
    }
    picture.users.insert(user, (boot, tick));
}

pub fn call(game: &mut Game, pos: [i32; 3], name: &str, args: &[Data]) -> Answer {
    let coloured = game.native_block(pos) == "computercraft:advanced_monitor";
    let Some((first, part)) = screen_of(game, pos) else {
        return Ok(Vec::new());
    };
    let first = place(game, first);
    let Ok(mut pictures) = PICTURES.lock() else {
        return Ok(Vec::new());
    };
    let Some(picture) = pictures.get_mut(&first) else {
        return Ok(Vec::new());
    };
    if name == "setTextScale" {
        let scale = text_scale(args)?;
        if scale != picture.scale {
            picture.scale = scale;
            let (w, h) = characters(part.w, part.h, scale);
            picture.term.resize(w, h);
        }
        return Ok(Vec::new());
    }
    term_call(&mut picture.term, coloured, name, args).unwrap_or_else(|| Ok(Vec::new()))
}

/// Forgets the pictures no computer uses any more.
pub fn clean(tick: u64) {
    if let Ok(mut pictures) = PICTURES.lock() {
        pictures.retain(|_, picture| {
            picture.users.retain(|_, (_, seen)| *seen + 2 > tick);
            !picture.users.is_empty()
        });
    }
}

/// What the first block tells the clients.
#[derive(Serialize, Deserialize)]
struct Shown {
    width: i32,
    height: i32,
    /// A character for each cell, and two hex digits: its colour and the one behind it.
    text: String,
    colours: String,
    cursor: Option<(i32, i32, u8)>,
}

fn shown(term: &Terminal) -> Shown {
    let hex = |c: u8| char::from_digit(u32::from(c & 15), 16).unwrap_or('0');
    Shown {
        width: term.width,
        height: term.height,
        text: term.cells.iter().map(|c| char::from(c.byte)).collect(),
        colours: term
            .cells
            .iter()
            .flat_map(|c| [hex(c.text), hex(c.back)])
            .collect(),
        cursor: term.blinking().then_some((term.x, term.y, term.text)),
    }
}

fn tick(game: &mut Game, pos: [i32; 3], nbt: &mut Compound) {
    let before = nbt.clone();
    let own = machine::get(nbt, PART);
    let mut part = own;
    if let Some(new) = join(game, pos, own) {
        machine::put(nbt, PART, &new);
        part = Some(new);
    }
    let part = part.unwrap_or(ALONE);
    let mut now = None;
    if part.x == 0
        && part.y == 0
        && let Ok(mut pictures) = PICTURES.lock()
        && let Some(picture) = pictures.get_mut(&place(game, pos))
    {
        let (w, h) = characters(part.w, part.h, picture.scale);
        picture.term.resize(w, h);
        now = Some(shown(&picture.term));
    }
    match now {
        Some(now) => {
            machine::put(nbt, SHOWN, &now);
        }
        None => {
            nbt.remove(&SHOWN.into());
        }
    }
    if *nbt != before {
        game.sync(pos);
    }
}

#[derive(Clone, Copy)]
struct Monitor;

#[mod_api::horizon_part]
impl BlockPart for Monitor {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(computers::toward_player(level, event))
    }

    /// A touch on the picture tells every computer on it.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let (pos, hit) = (event.click.pos, &event.click.hit);
        let mut game = Game::new(host)?;
        let front = front(&game, pos);
        if hit.face != beside([0; 3], front) {
            return None;
        }
        let (first, part) = screen_of(&mut game, pos)?;
        let first = place(&game, first);
        let across = moved([0; 3], sides(front, false)[5], 1);
        let along = |i: usize| hit.point[i] - f64::from(pos[i]);
        let x: f64 = (0..3)
            .map(|i| match across[i] {
                1 => along(i),
                -1 => 1.0 - along(i),
                _ => 0.0,
            })
            .sum();
        let x = x as f32 + part.x as f32;
        let y = 1.0 - along(1) as f32 + (part.h - part.y - 1) as f32;
        let (users, cell) = {
            let pictures = PICTURES.lock().ok()?;
            let Some(picture) = pictures.get(&first) else {
                return Some(InteractionResult::Success);
            };
            let cell = monitors::touched(&picture.term, part.w, part.h, x, y);
            let users: Vec<_> = picture.users.keys().cloned().collect();
            (users, cell)
        };
        if let Some((x, y)) = cell {
            for (computer, side) in users {
                let args = vec![SIDES[side].into(), f64::from(x).into(), f64::from(y).into()];
                computers::with(&computer, |c| c.queue("monitor_touch", args));
            }
        }
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Monitor {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        if let Some(mut game) = Game::new(host) {
            let mut nbt = event.entity.nbt.clone();
            tick(&mut game, event.pos, &mut nbt);
            if nbt != event.entity.nbt {
                event.entity.nbt = nbt;
            }
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        for key in [PART, SHOWN] {
            // An empty picture is sent too: the client keeps the entries it gets no news of.
            let tag = event.entity.nbt.get(&key.into()).cloned();
            sent.insert(
                key.into(),
                tag.unwrap_or_else(|| Tag::String("null".into())),
            );
        }
        Some(sent)
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        let part = machine::get::<Part>(&event.entity.nbt, PART).unwrap_or(ALONE);
        if part.x == 0 && part.y == 0 {
            // Whichever way it faces.
            let far = part.w.max(part.h) as f32;
            for i in 0..3 {
                event.bounds[i] = event.bounds[i].min(-far);
                event.bounds[i + 3] = event.bounds[i + 3].max(far);
            }
        }
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let nbt = &event.entity.nbt;
        let part = machine::get::<Part>(nbt, PART).unwrap_or(ALONE);
        if part.x == 0 && part.y == 0 {
            let shown = machine::get::<Shown>(nbt, SHOWN);
            let state = host.block_state_string(event.state).unwrap_or_default();
            let facing = state.split_once("facing=").map(|(_, rest)| rest);
            let facing = facing.and_then(|f| f.split([',', ']']).next());
            let turn = match facing {
                Some("north") => 180.0,
                Some("west") => -90.0,
                Some("east") => 90.0,
                _ => 0.0,
            };
            draw(event.draw, turn, part, shown.as_ref());
        }
    }
}

fn draw(draw: &mut dyn BlockEntityDrawContext, turn: f32, part: Part, shown: Option<&Shown>) {
    let blinks = shown.is_some_and(|s| s.cursor.is_some());
    let lit = blinks && draw.game_time() / 6 % 2 == 0;
    draw.push();
    draw.rotate_about([0.0, 1.0, 0.0], turn, [0.5; 3]);
    draw.set_light(FULL_BRIGHT);
    let (w, h) = (part.w as f32, part.h as f32);
    // From the left, from the top, in blocks.
    let fill =
        |draw: &mut dyn BlockEntityDrawContext, x: [f32; 2], y: [f32; 2], z: f32, colour: u32| {
            let z = 1.0 - z * LAYER;
            let [top, bottom] = y.map(|y| h - y);
            let corners = [
                [x[0], top, z],
                [x[0], bottom, z],
                [x[1], bottom, z],
                [x[1], top, z],
            ];
            draw.quad(WHITE, corners, [0.0, 0.0, 16.0, 16.0], colour);
        };
    fill(
        draw,
        [BORDER, w - BORDER],
        [BORDER, h - BORDER],
        4.0,
        PALETTE[0],
    );
    if let Some(shown) = shown {
        let edge = BORDER + MARGIN;
        let (columns, rows) = (shown.width.max(1), shown.height.max(1));
        let cell = [
            (w - 2.0 * edge) / columns as f32,
            (h - 2.0 * edge) / rows as f32,
        ];
        let colours: Vec<usize> = shown
            .colours
            .chars()
            .map(|c| c.to_digit(16).unwrap_or(0) as usize)
            .collect();
        let letters: Vec<char> = shown.text.chars().collect();
        // The colour at the rim reaches over the margin.
        let from = |i: i32, n: usize| {
            if i == 0 {
                BORDER
            } else {
                edge + i as f32 * cell[n]
            }
        };
        let to = |i: i32, n: usize, count: i32, whole: f32| {
            if i == count {
                whole - BORDER
            } else {
                edge + i as f32 * cell[n]
            }
        };
        let back = |x: i32, y: i32| colours.get(((y * columns + x) * 2 + 1) as usize).copied();
        for y in 0..rows {
            let mut x = 0;
            while x < columns {
                let colour = back(x, y);
                let mut end = x + 1;
                while end < columns && back(end, y) == colour {
                    end += 1;
                }
                if let Some(colour) = colour.filter(|c| *c != 0) {
                    let across = [from(x, 0), to(end, 0, columns, w)];
                    let down = [from(y, 1), to(y + 1, 1, rows, h)];
                    fill(draw, across, down, 3.0, PALETTE[colour]);
                }
                x = end;
            }
        }
        draw.push();
        draw.translate([edge, h - edge, 1.0 - 2.0 * LAYER]);
        draw.scale([cell[0] / 6.0, -cell[1] / 9.0, 1.0]);
        let mut widths = HashMap::new();
        let mut letter =
            |draw: &mut dyn BlockEntityDrawContext, c: char, x: i32, y: i32, colour: u32| {
                let text = Text::literal(c.to_string());
                let width = *widths
                    .entry(c)
                    .or_insert_with(|| draw.text_width(&text).unwrap_or(6.0));
                let inset = ((6.0 - width) / 2.0).ceil().max(0.0);
                let at = [x as f32 * 6.0 + inset, y as f32 * 9.0];
                let _ = draw.text(&text, at, colour, true, None);
            };
        for (i, c) in letters.into_iter().enumerate().filter(|(_, c)| *c > ' ') {
            let colour = colours.get(i * 2).copied().unwrap_or(15);
            letter(
                draw,
                c,
                i as i32 % columns,
                i as i32 / columns,
                PALETTE[colour],
            );
        }
        if let Some((x, y, colour)) = shown.cursor.filter(|_| lit) {
            letter(draw, '_', x, y, PALETTE[usize::from(colour & 15)]);
        }
        draw.pop();
    }
    draw.pop();
    if !blinks {
        draw.keep();
    }
}
