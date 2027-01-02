//! Where each screen has its slots and buttons; the server and the client read the same table.

/// What a slot of a menu stands for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    /// A slot of the block.
    Real(u32),
    /// An item the block is set to; `true`: with a count.
    Ghost(usize, bool),
    /// An item of the network's list.
    Net(usize),
    /// What the grid of the crafting terminal makes.
    Result,
    /// Only a picture.
    Show(usize),
}

pub struct Layout {
    pub texture: &'static str,
    pub size: [f32; 2],
    /// Where the player's own slots begin; None: they are not shown.
    pub inventory: Option<f32>,
    pub slots: Vec<(Role, [f32; 2])>,
}

/// A button: its box, the number it sends, and its label or its cell of `states.png`.
pub type Button = ([f32; 4], i32, Face);

#[derive(Clone, Copy, PartialEq)]
pub enum Face {
    Label(&'static str),
    Icon(&'static str),
}

pub const MENUS: [&str; 18] = [
    "terminal",
    "crafting_terminal",
    "chest",
    "drive",
    "controller",
    "patterns",
    "chamber",
    "interface",
    "crafting",
    "monitor",
    "encoder",
    "preformatter",
    "bus",
    "storage_bus",
    "io_port",
    "emitter",
    "wireless",
    "grinder",
];
pub const PRIORITY: &str = "priority";

/// Numbers of the buttons. A typed character sends its own number and `TYPED`.
pub const ADD: i32 = 1;
pub const BEGIN: i32 = 7;
pub const REDSTONE: i32 = 8;
pub const MODE: i32 = 9;
pub const FULL: i32 = 10;
pub const SORT: i32 = 11;
pub const ORDER: i32 = 12;
pub const VIEW: i32 = 13;
pub const NEXT: i32 = 14;
pub const PREVIOUS: i32 = 15;
pub const SCROLL: i32 = 1000;
pub const TYPED: i32 = 100_000;
pub const BACKSPACE: char = '\u{8}';
/// What the six number buttons add.
pub const STEPS: [i64; 6] = [1, 10, 64, -1, -10, -64];

const CHEST: &str = "minecraft:textures/gui/container/generic_54.png";

type Make = fn(usize) -> Role;

fn grid(
    slots: &mut Vec<(Role, [f32; 2])>,
    [columns, rows]: [usize; 2],
    [x, y]: [f32; 2],
    role: Make,
) {
    for i in 0..columns * rows {
        let (column, row) = ((i % columns) as f32, (i / columns) as f32);
        slots.push((role(i), [x + column * 18.0, y + row * 18.0]));
    }
}

/// How many rows of the network a menu shows.
pub fn rows(menu: &str) -> usize {
    match menu {
        "terminal" => 5,
        "crafting_terminal" => 3,
        "chest" => 7,
        _ => 0,
    }
}

pub fn layout(menu: &str) -> Layout {
    let mut slots = Vec::new();
    let all = &mut slots;
    let real: Make = |i| Role::Real(i as u32);
    let ghost: Make = |i| Role::Ghost(i, false);
    let net: Make = Role::Net;
    let (texture, size, inventory) = match menu {
        "terminal" => {
            grid(all, [9, 5], [9.0, 18.0], net);
            (
                "applied_energistics:gui/me_term",
                [194.0, 204.0],
                Some(122.0),
            )
        }
        "crafting_terminal" => {
            grid(all, [9, 3], [9.0, 18.0], net);
            all.push((Role::Result, [125.0, 99.0]));
            grid(all, [3, 3], [31.0, 81.0], real);
            (
                "applied_energistics:gui/me_craftingterm",
                [194.0, 231.0],
                Some(149.0),
            )
        }
        "chest" => {
            all.push((Role::Real(0), [152.0, 8.0]));
            grid(all, [9, 7], [8.0, 26.0], net);
            (
                "applied_energistics:gui/me_chest",
                [176.0, 246.0],
                Some(166.0),
            )
        }
        "drive" => {
            grid(all, [2, 5], [71.0, 14.0], real);
            (
                "applied_energistics:gui/me_drive",
                [176.0, 199.0],
                Some(117.0),
            )
        }
        "controller" => {
            all.push((Role::Real(0), [192.0, 10.0]));
            all.push((Role::Real(1), [192.0, 68.0]));
            (
                "applied_energistics:gui/me_controller",
                [222.0, 196.0],
                Some(115.0),
            )
        }
        "patterns" => {
            grid(all, [9, 6], [8.0, 18.0], real);
            (CHEST, [176.0, 222.0], Some(140.0))
        }
        "chamber" => {
            grid(all, [9, 6], [8.0, 18.0], real);
            (
                "applied_energistics:gui/mcontainer",
                [223.0, 222.0],
                Some(140.0),
            )
        }
        "interface" => {
            grid(all, [4, 2], [98.0, 35.0], real);
            grid(all, [9, 1], [8.0, 84.0], |i| Role::Real(i as u32 + 8));
            grid(all, [4, 2], [8.0, 35.0], |i| Role::Ghost(i, true));
            (
                "applied_energistics:gui/me_interface",
                [176.0, 196.0],
                Some(115.0),
            )
        }
        "crafting" => {
            all.push((Role::Show(0), [79.0, 53.0]));
            ("applied_energistics:gui/crafting", [176.0, 107.0], None)
        }
        "monitor" => {
            all.push((Role::Show(0), [152.0, 8.0]));
            grid(all, [9, 3], [8.0, 32.0], |i| Role::Show(i + 1));
            grid(all, [9, 3], [8.0, 100.0], |i| Role::Show(i + 28));
            (
                "applied_energistics:gui/me_craftingmon",
                [176.0, 210.0],
                None,
            )
        }
        "encoder" => {
            all.push((Role::Real(0), [151.0, 35.0]));
            all.push((Role::Show(0), [124.0, 35.0]));
            grid(all, [3, 3], [30.0, 17.0], ghost);
            (
                "applied_energistics:gui/me_pattern_encoder",
                [176.0, 166.0],
                Some(84.0),
            )
        }
        "preformatter" => {
            all.push((Role::Real(0), [152.0, 8.0]));
            grid(all, [9, 6], [8.0, 44.0], ghost);
            (
                "applied_energistics:gui/me_preformatter",
                [176.0, 246.0],
                Some(166.0),
            )
        }
        "bus" => {
            grid(all, [4, 2], [53.0, 26.0], ghost);
            ("applied_energistics:gui/me_bus", [176.0, 166.0], Some(84.0))
        }
        "storage_bus" => {
            grid(all, [9, 6], [8.0, 18.0], ghost);
            (CHEST, [176.0, 222.0], Some(140.0))
        }
        "io_port" => {
            grid(all, [2, 3], [19.0, 17.0], real);
            grid(all, [2, 3], [122.0, 17.0], |i| Role::Real(i as u32 + 6));
            (
                "applied_energistics:gui/cellload",
                [176.0, 166.0],
                Some(84.0),
            )
        }
        "emitter" => {
            all.push((Role::Ghost(0, false), [80.0, 37.0]));
            (
                "applied_energistics:gui/me_emitter",
                [176.0, 166.0],
                Some(84.0),
            )
        }
        "wireless" => {
            all.push((Role::Real(0), [80.0, 37.0]));
            (
                "applied_energistics:gui/me_upgrade",
                [176.0, 166.0],
                Some(84.0),
            )
        }
        "grinder" => {
            grid(all, [3, 1], [12.0, 17.0], real);
            grid(all, [3, 1], [112.0, 53.0], |i| Role::Real(i as u32 + 3));
            all.push((Role::Real(6), [79.0, 35.0]));
            (
                "applied_energistics:gui/grinder",
                [176.0, 166.0],
                Some(84.0),
            )
        }
        _ => ("applied_energistics:gui/priority", [176.0, 107.0], None),
    };
    Layout {
        texture,
        size,
        inventory,
        slots,
    }
}

/// The six number buttons, their two rows at these heights.
fn steps(all: &mut Vec<Button>, up: f32, down: f32) {
    let labels = ["+1", "+10", "+64", "-1", "-10", "-64"];
    for (i, label) in labels.into_iter().enumerate() {
        let x = 19.0 + (i % 3) as f32 * 50.0;
        let y = if i < 3 { up } else { down };
        all.push(([x, y, 42.0, 20.0], ADD + i as i32, Face::Label(label)));
    }
}

pub fn buttons(menu: &str) -> Vec<Button> {
    let mut all = Vec::new();
    let icon = |x: f32, y: f32, id: i32, name| ([x, y, 16.0, 16.0], id, Face::Icon(name));
    let label = |x: f32, y: f32, id: i32, name| ([x, y, 42.0, 20.0], id, Face::Label(name));
    match menu {
        "terminal" | "crafting_terminal" => {
            all.push(icon(-18.0, 8.0, SORT, "sort"));
            all.push(icon(-18.0, 26.0, ORDER, "order"));
            all.push(icon(-18.0, 44.0, VIEW, "view"));
        }
        "crafting" => {
            steps(&mut all, 26.0, 76.0);
            all.push(label(120.0, 51.0, BEGIN, "Begin"));
        }
        PRIORITY => steps(&mut all, 26.0, 76.0),
        "emitter" => {
            steps(&mut all, 14.0, 56.0);
            all.push(icon(120.0, 36.0, REDSTONE, "emits"));
        }
        "bus" => {
            all.push(icon(126.0, 24.0, REDSTONE, "redstone"));
            all.push(icon(126.0, 46.0, MODE, "stack"));
        }
        "io_port" => {
            all.push(icon(80.0, 17.0, MODE, "direction"));
            all.push(icon(70.0, 53.0, FULL, "full"));
            all.push(icon(90.0, 53.0, REDSTONE, "redstone"));
        }
        "encoder" => all.push(label(110.0, 56.0, BEGIN, "Encode")),
        "preformatter" => all.push(label(104.0, 6.0, BEGIN, "Format")),
        "monitor" => {
            all.push(label(127.0, 155.0, NEXT, "Next"));
            all.push(label(9.0, 155.0, PREVIOUS, "Prev"));
        }
        "chamber" => {
            all.push(label(175.0, 6.0, NEXT, "Next"));
            all.push(label(175.0, 29.0, PREVIOUS, "Prev"));
        }
        _ => {}
    }
    all
}

/// Where text is typed, and how much; a number has only digits.
pub fn field(menu: &str) -> Option<([f32; 4], bool)> {
    Some(match menu {
        "terminal" | "crafting_terminal" => ([82.0, 6.0, 89.0, 10.0], false),
        "preformatter" => ([82.0, 30.0, 89.0, 10.0], false),
        "crafting" => ([12.0, 56.0, 59.0, 10.0], true),
        "emitter" => ([12.0, 41.0, 59.0, 10.0], true),
        PRIORITY => ([61.0, 56.0, 59.0, 10.0], true),
        _ => return None,
    })
}
