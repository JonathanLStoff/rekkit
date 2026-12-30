//! The screens of the factory machines: slot places and gauges of each `Gui*` and `Container*`.

use super::circuits;
use fo::circuits::Board;
use fo::machines::{Kind, MAX_HEAT, Machine, World, part};
use mod_api::*;
use rekkit_core::fluid::FluidTank;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Stack, game};
use std::sync::atomic::{AtomicBool, Ordering};

const WIDTH: f32 = 176.0;
/// A tank's gauge is 58 pixels high, over a scale at the right of the sheet.
const TANK_PX: f32 = 58.0;

pub const fn title(kind: Kind) -> &'static str {
    match kind {
        Kind::Bottler => "Bottler",
        Kind::Carpenter => "Carpenter",
        Kind::Centrifuge => "Centrifuge",
        Kind::Fermenter => "Fermenter",
        Kind::Moistener => "Moistener",
        Kind::Squeezer => "Squeezer",
        Kind::Still => "Still",
        Kind::Raintank => "Rain Tank",
        Kind::Fabricator => "Thermionic Fabricator",
        Kind::Rainmaker => "Rainmaker",
    }
}

fn height(kind: Kind) -> f32 {
    match kind {
        Kind::Carpenter => 218.0,
        Kind::Fabricator => 211.0,
        _ => 166.0,
    }
}

fn texture(kind: Kind) -> &'static str {
    match kind {
        Kind::Bottler => "forestry:gui/bottler",
        Kind::Carpenter => "forestry:gui/carpenter",
        Kind::Centrifuge => "forestry:gui/centrifuge",
        Kind::Fermenter => "forestry:gui/fermenter",
        Kind::Moistener => "forestry:gui/moistener",
        Kind::Squeezer => "forestry:gui/squeezer",
        Kind::Still => "forestry:gui/still",
        Kind::Raintank => "forestry:gui/raintank",
        Kind::Fabricator | Kind::Rainmaker => "forestry:gui/fabricator",
    }
}

/// `count` places `across` a row from the top left one.
fn rows(at: [f32; 2], across: usize, count: usize) -> impl Iterator<Item = Option<[f32; 2]>> {
    (0..count).map(move |i| {
        Some([
            at[0] + (i % across) as f32 * 18.0,
            at[1] + (i / across) as f32 * 18.0,
        ])
    })
}

/// The block's own slots in the Java's slot order; none for one the screen does not show.
fn slots(kind: Kind) -> Vec<Option<[f32; 2]>> {
    let at = |places: &[[f32; 2]]| places.iter().copied().map(Some).collect::<Vec<_>>();
    match kind {
        Kind::Bottler => at(&[[116.0, 19.0], [116.0, 55.0], [26.0, 38.0]]),
        Kind::Carpenter => {
            let mut all = vec![None; 9];
            all.extend(at(&[[83.0, 20.0], [120.0, 56.0], [120.0, 20.0]]));
            all.extend(rows([8.0, 90.0], 9, 18));
            all
        }
        Kind::Centrifuge => {
            let mut all = at(&[[30.0, 37.0]]);
            all.extend(rows([98.0, 19.0], 3, 9));
            all
        }
        Kind::Fermenter => at(&[
            [85.0, 23.0],
            [75.0, 57.0],
            [150.0, 58.0],
            [150.0, 22.0],
            [10.0, 40.0],
        ]),
        Kind::Moistener => {
            let mut all: Vec<_> = rows([39.0, 16.0], 3, 6).collect();
            all.extend(rows([39.0, 58.0], 3, 3));
            all.extend(at(&[[105.0, 37.0], [143.0, 55.0], [143.0, 19.0]]));
            all
        }
        Kind::Squeezer => {
            let mut all: Vec<_> = rows([17.0, 21.0], 3, 9).collect();
            all.extend(at(&[[97.0, 60.0], [147.0, 24.0], [147.0, 60.0]]));
            all
        }
        Kind::Still => at(&[[150.0, 54.0], [150.0, 18.0], [10.0, 36.0]]),
        Kind::Raintank => at(&[[116.0, 19.0], [116.0, 55.0]]),
        Kind::Fabricator => {
            let mut all = at(&[[26.0, 21.0], [139.0, 17.0], [139.0, 53.0]]);
            all.extend(vec![None; 9]);
            all.extend(rows([8.0, 84.0], 9, 18));
            all
        }
        Kind::Rainmaker => vec![],
    }
}

/// Where the ghost grid's first cell is.
fn grid_at(kind: Kind) -> Option<[f32; 2]> {
    match kind {
        Kind::Carpenter => Some([10.0, 20.0]),
        Kind::Fabricator => Some([67.0, 17.0]),
        _ => None,
    }
}

fn cell(kind: Kind, index: usize) -> Option<[f32; 2]> {
    let [x, y] = grid_at(kind)?;
    Some([x + (index % 3) as f32 * 18.0, y + (index / 3) as f32 * 18.0])
}

/// The ghost cell under a click.
pub fn cell_under(kind: Kind, [x, y]: [f32; 2]) -> Option<i32> {
    (0..9)
        .find(|&i| {
            cell(kind, i).is_some_and(|[left, top]| {
                (left..left + 16.0).contains(&x) && (top..top + 16.0).contains(&y)
            })
        })
        .map(|i| i as i32)
}

pub fn screen(kind: Kind) -> Option<Screen> {
    if kind == Kind::Rainmaker {
        return None;
    }
    Some(Screen {
        width: WIDTH,
        height: height(kind),
        slots: slots(kind),
        inventory_x: 8.0,
        inventory_y: height(kind) - 82.0,
        own_labels: true,
        ..Screen::default()
    })
}

/// The tank gauges' places, in tank order.
fn tanks(kind: Kind) -> &'static [[f32; 2]] {
    match kind {
        Kind::Bottler | Kind::Raintank => &[[53.0, 17.0]],
        Kind::Carpenter => &[[150.0, 17.0]],
        Kind::Fermenter => &[[35.0, 19.0], [125.0, 19.0]],
        Kind::Moistener => &[[16.0, 16.0]],
        Kind::Squeezer => &[[122.0, 18.0]],
        Kind::Still => &[[35.0, 15.0], [125.0, 15.0]],
        Kind::Fabricator => &[[26.0, 48.0]],
        Kind::Centrifuge | Kind::Rainmaker => &[],
    }
}

/// The numbers the open screen gets: a fluid's code and height for each of two tanks, then the machine's own.
pub fn data(kind: Kind, machine: &Machine, world: &dyn World) -> Vec<i32> {
    let mut data = vec![0; 4];
    for (i, tank) in machine.tanks.iter().enumerate().take(2) {
        // The fabricator's glass stands in a slot, 16 high.
        let full = if kind == Kind::Fabricator {
            16
        } else {
            TANK_PX as i32
        };
        data[i * 2] = code(tank);
        data[i * 2 + 1] = part(tank.amount_mb() as i32, tank.capacity_mb as i32, full);
    }
    match kind {
        Kind::Bottler => data.push(machine.progress(24)),
        Kind::Carpenter | Kind::Centrifuge => data.push(machine.progress(16)),
        Kind::Squeezer => data.push(machine.progress(43)),
        Kind::Still => data.extend([machine.progress(16), machine.work]),
        Kind::Fermenter => data.extend([
            part(machine.fuel, machine.fuel_total, 16),
            part(machine.ferment, machine.ferment_total, 16),
        ]),
        Kind::Moistener => data.extend([
            part(machine.make, machine.make_total, 16),
            machine.make.min(1),
            part(machine.burn, machine.burn_total, 54),
            machine.burn.min(1),
        ]),
        Kind::Raintank => data.extend([part(machine.filling, 12, 24), machine.filling]),
        Kind::Fabricator => data.extend([
            part(machine.heat, MAX_HEAT, 52),
            part(machine.melting_point(world), MAX_HEAT, 52),
        ]),
        Kind::Rainmaker => {}
    }
    data.resize(LEDGER, 0);
    data.extend([machine.energy & 0x7FFF, machine.energy >> 15]);
    data.extend(Board::codes(machine.board.as_ref()));
    data
}

/// Where the stored RF is in the data, 15 bits a number.
const LEDGER: usize = 8;
/// Where the numbers of the board in the socket start.
const BOARD: usize = LEDGER + 2;

/// Where a machine's circuit socket is, if it has one.
pub fn socket(kind: Kind) -> Option<[f32; 2]> {
    match kind {
        Kind::Centrifuge => Some([71.0, 37.0]),
        Kind::Squeezer => Some([75.0, 20.0]),
        _ => None,
    }
}

pub fn on_socket(kind: Kind, [x, y]: [f32; 2]) -> bool {
    socket(kind).is_some_and(|[left, top]| {
        (left..left + 16.0).contains(&x) && (top..top + 16.0).contains(&y)
    })
}

pub fn board(data: &[i32]) -> Option<Board> {
    Board::of_codes(data.get(BOARD..BOARD + 6)?)
}

/// `PowerLedger`, for a machine that takes power.
pub fn ledger(kind: Kind, data: &[i32]) -> Option<Ledger> {
    let &[low, high] = data.get(LEDGER..LEDGER + 2)? else {
        return None;
    };
    let stored = format!("{} RF", low | high << 15);
    (kind.capacity() > 0).then(|| Ledger {
        x: 12.0,
        lines: [
            ("Stored:", stored.clone()),
            ("Maximum Energy:", format!("{} RF", kind.capacity())),
            ("Maximum Input:", format!("{} RF", kind.max_in())),
        ],
        tooltip: stored,
    })
}

/// Whether the energy tab is open: one choice for every screen (`SessionVars`).
static OPEN: AtomicBool = AtomicBool::new(false);

/// The energy tab at the right of a screen: closed an icon, open three numbers.
pub struct Ledger {
    /// Where its numbers start.
    pub x: f32,
    pub lines: [(&'static str, String); 3],
    pub tooltip: String,
}

impl Ledger {
    const TOP: f32 = 8.0;

    fn size() -> [f32; 2] {
        if OPEN.load(Ordering::Relaxed) {
            [124.0, 94.0]
        } else {
            [24.0, 24.0]
        }
    }

    fn covers([x, y]: [f32; 2]) -> bool {
        let [w, h] = Self::size();
        (WIDTH..=WIDTH + w).contains(&x) && (Self::TOP..=Self::TOP + h).contains(&y)
    }

    pub fn tooltip(self, at: [f32; 2]) -> Option<String> {
        Self::covers(at).then_some(self.tooltip)
    }

    /// Opens or closes on a left click. The button is none of the server's; it takes the press.
    pub fn click(&self, at: [f32; 2], right: bool) -> Option<i32> {
        if right || !Self::covers(at) {
            return None;
        }
        OPEN.fetch_xor(true, Ordering::Relaxed);
        Some(100)
    }

    // shortcut: it opens at once, where the original slides open
    pub fn draw(&self, page: &mut Page) {
        let (x, y) = (WIDTH, Self::TOP);
        tab(page, [x, y], Self::size(), 0xD4_6C1F);
        let icon = [0.0, 0.0, 16.0, 16.0];
        page.sprite(
            "forestry:item/ledger_energy",
            icon,
            [x + 3.0, y + 4.0],
            None,
        );
        if !OPEN.load(Ordering::Relaxed) {
            return;
        }
        let mut shadowed = |text: &str, [x, y]: [f32; 2], rgb: u32| {
            page.text(text, [x + 1.0, y + 1.0], (rgb & 0xFC_FCFC) >> 2);
            page.text(text, [x, y], rgb);
        };
        shadowed("Energy", [x + 22.0, y + 8.0], 0xE1_C92F);
        for (i, (label, _)) in self.lines.iter().enumerate() {
            shadowed(label, [x + self.x, y + 20.0 + i as f32 * 24.0], 0xAA_AFB8);
        }
        for (i, (_, value)) in self.lines.iter().enumerate() {
            page.text(value, [x + self.x, y + 32.0 + i as f32 * 24.0], 0);
        }
    }
}

/// The coloured ground of a tab beside a screen (`Ledger.drawBackground`).
pub fn tab(page: &mut Page, [x, y]: [f32; 2], [w, h]: [f32; 2], rgb: u32) {
    let mut part = |at, from: [f32; 2], size: [f32; 2]| {
        let of = [from[0], from[1], size[0], size[1]];
        page.sprite("forestry:gui/ledger", of, at, Some(rgb));
    };
    part([x, y + 4.0], [0.0, 260.0 - h], [4.0, h - 4.0]);
    part([x + 4.0, y], [260.0 - w, 0.0], [w - 4.0, 4.0]);
    part([x, y], [0.0, 0.0], [4.0, 4.0]);
    part(
        [x + 4.0, y + 4.0],
        [260.0 - w, 260.0 - h],
        [w - 4.0, h - 4.0],
    );
}

/// A fluid as a number for the screen: its place in the list, from 1.
fn code(tank: &FluidTank) -> i32 {
    let known = |id: &str| SHOWN.iter().position(|fluid| *fluid == id);
    tank.fluid_id()
        .and_then(known)
        .map_or(0, |at| at as i32 + 1)
}

const SHOWN: [&str; 13] = [
    "minecraft:water",
    "minecraft:lava",
    "forestry:fluid_ethanol",
    "forestry:fluid_biomass",
    "forestry:fluid_glass",
    "forestry:fluid_honey",
    "forestry:fluid_ice",
    "forestry:fluid_juice",
    "forestry:fluid_milk",
    "forestry:fluid_seed_oil",
    "forestry:fluid_short_mead",
    "forestry:fluid_mead",
    "minecraft:milk",
];

/// What the clients draw of a machine with a ghost grid: its cells and the product.
pub type Ghosts = (Vec<String>, Option<(String, u32)>);

pub fn draw(
    kind: Kind,
    host: &dyn ClientHost,
    event: &mut ScreenDrawV2Event<'_>,
    ghosts: Option<Ghosts>,
) {
    let value = |i: usize| event.data.get(i).copied().unwrap_or(0) as f32;
    let numbers: Vec<f32> = (0..8).map(value).collect();
    let mut page = Page::new(
        event.draw,
        event.origin,
        texture(kind),
        [WIDTH, height(kind)],
    );
    for (i, [x, y]) in tanks(kind).iter().copied().enumerate() {
        let full = if kind == Kind::Fabricator {
            16.0
        } else {
            TANK_PX
        };
        let fluid = usize::try_from(numbers[i * 2] as i32 - 1)
            .ok()
            .and_then(|at| SHOWN.get(at));
        if let Some(fluid) = fluid {
            page.fluid(fluid, [x, y + full], numbers[i * 2 + 1]);
        }
        if kind != Kind::Fabricator {
            page.part([x, y], [176.0, 0.0], [16.0, 60.0]);
        }
    }
    let (first, second) = (numbers[4], numbers[5]);
    // A bar that grows up from its foot: where it is, where its picture is, how wide.
    let mut up = |[x, foot]: [f32; 2], [u, v]: [f32; 2], w: f32, px: f32| {
        page.part([x, foot - px], [u, v - px], [w, px]);
    };
    match kind {
        Kind::Bottler => page.part([80.0, 39.0], [176.0, 74.0], [first, 16.0]),
        Kind::Carpenter => up([98.0, 67.0], [176.0, 76.0], 4.0, first),
        Kind::Centrifuge => up([58.0, 53.0], [176.0, 17.0], 4.0, first),
        Kind::Fermenter => {
            up([98.0, 63.0], [176.0, 95.0], 4.0, first);
            up([74.0, 49.0], [176.0, 77.0], 4.0, second);
        }
        Kind::Squeezer => page.part([75.0, 41.0], [176.0, 60.0], [first, 18.0]),
        Kind::Still => {
            page.part([81.0, 57.0], [176.0, 60.0], [14.0, 14.0]);
            if second > 0.0 {
                page.part(
                    [84.0, 17.0 + first],
                    [176.0, 74.0 + first],
                    [4.0, 17.0 - first],
                );
            }
        }
        Kind::Moistener => {
            if second > 0.0 {
                page.part([124.0, 36.0], [176.0, 74.0], [16.0 - first, 16.0]);
            }
            let (burn, burning) = (numbers[6], numbers[7]);
            if burning > 0.0 {
                page.part(
                    [93.0, 18.0 + burn],
                    [176.0, 92.0 + burn],
                    [29.0, 54.0 - burn],
                );
            }
        }
        Kind::Raintank => {
            if second > 0.0 {
                page.part([80.0, 39.0], [176.0, 74.0], [24.0 - first, 16.0]);
            }
        }
        Kind::Fabricator => {
            up([55.0, 69.0], [192.0, 52.0], 4.0, first);
            if second > 0.0 {
                page.part([52.0, 67.0 - second], [196.0, 0.0], [10.0, 5.0]);
            }
        }
        Kind::Rainmaker => {}
    }
    if let Some(ledger) = ledger(kind, event.data) {
        ledger.draw(&mut page);
    }
    page.title(title(kind), WIDTH, 6.0);
    if let Some((at, board)) = socket(kind).zip(board(event.data)) {
        circuits::draw(host, event.draw, event.origin, &board, at);
    }
    let Some((grid, product)) = ghosts else {
        return;
    };
    for (i, id) in grid.iter().enumerate().filter(|(_, id)| !id.is_empty()) {
        if let Some(at) = cell(kind, i) {
            icon(host, event.draw, event.origin, id, 1, at);
        }
    }
    // The fabricator shows no product before it is made.
    if let (Kind::Carpenter, Some((id, count))) = (kind, product) {
        icon(host, event.draw, event.origin, &id, count, [80.0, 51.0]);
    }
}

fn icon(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    origin: [f32; 2],
    id: &str,
    count: u32,
    at: [f32; 2],
) {
    let stack = Stack {
        item: id.to_string(),
        count,
        damage: 0,
        extra: None,
    };
    let key = Identifier::parse(id).ok().and_then(|id| host.item_key(&id));
    if let Some(shown) = key.and_then(|key| game::build(key, &stack)) {
        draw.item_stack(&shown, [origin[0] + at[0], origin[1] + at[1]], 16.0);
    }
}
