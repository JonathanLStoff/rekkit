use crate::freq::{colour_rgb, MAX_FREQ};

pub const COLUMNS: u16 = 40;
pub const ROWS: u16 = 25;
pub const PAGES: u8 = 5;
pub const PAGE_SIZE: u16 = COLUMNS * ROWS;
pub const GRID_X: u16 = 8;
pub const GRID_Y: u16 = 24;
pub const PITCH: u16 = 6;
pub const BRIGHT_MAX: u8 = 64;
pub const BIT_BYTES: usize = 625;

pub const FILL_OFF: u32 = 0xFF70_0000;
pub const FILL_ON: u32 = 0xFFFF_0000;
pub const BORDER_OFF: u32 = 0xFF50_0000;
pub const BORDER_ON: u32 = 0xFFEE_0000;
pub const JAM_FILL: u32 = 0xFF70_7070;
pub const JAM_BORDER: u32 = 0xFF50_5050;
pub const PRIVATE_FILL_OFF: u32 = 0xFF40_A000;
pub const PRIVATE_FILL_ON: u32 = 0xFF40_F000;
pub const PRIVATE_BORDER_OFF: u32 = 0xFF20_9000;
pub const PRIVATE_BORDER_ON: u32 = 0xFF20_E000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Nobody,
    You,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub freq: u16,
    pub brightness: u8,
    pub blocked: bool,
    pub colour: Option<u8>,
    pub owner: Owner,
    pub public: bool,
    pub shared: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Next,
    Prev,
}

pub fn cell_at(x: u16, y: u16) -> Option<(u16, u16)> {
    let dx = x.checked_sub(GRID_X)?;
    let dy = y.checked_sub(GRID_Y)?;
    let column = dx / PITCH;
    let row = dy / PITCH;
    (column < COLUMNS && row < ROWS).then_some((row, column))
}

pub fn freq_at(page: u8, x: u16, y: u16) -> Option<u16> {
    if page >= PAGES {
        return None;
    }
    let (row, column) = cell_at(x, y)?;
    let base = u16::from(page) * 1000;
    Some(base + row * COLUMNS + column + 1).filter(|freq| *freq <= MAX_FREQ)
}

pub fn page_range(page: u8) -> (u16, u16) {
    let start = u16::from(page) * 1000 + 1;
    (start, (start + PAGE_SIZE - 1).min(MAX_FREQ))
}

pub fn range_label(page: u8) -> String {
    let (start, end) = page_range(page);
    format!("{start} - {end}")
}

pub fn turn(page: u8, button: Button) -> u8 {
    match button {
        Button::Next => (page + 1) % PAGES,
        Button::Prev => (page + PAGES - 1) % PAGES,
    }
}

pub fn button_at(x: u16, y: u16) -> Option<Button> {
    let inside = |bx: u16, by: u16| x >= bx && x < bx + 50 && y >= by && y < by + 20;
    if inside(38, 175) {
        Some(Button::Prev)
    } else if inside(168, 175) {
        Some(Button::Next)
    } else {
        None
    }
}

pub fn step_brightness(brightness: u8, on: bool) -> u8 {
    if on {
        BRIGHT_MAX
    } else {
        u8::try_from(u16::from(brightness) * 9 / 10).unwrap_or(0)
    }
}

fn mix(from: u32, to: u32, num: i32, den: i32) -> u32 {
    let mut out = 0u32;
    for shift in [24u32, 16, 8, 0] {
        let a = ((from >> shift) & 0xFF) as i32;
        let b = ((to >> shift) & 0xFF) as i32;
        let value = (a + (b - a) * num / den).clamp(0, 255);
        out |= (value as u32) << shift;
    }
    out
}

fn base(cell: &Cell) -> (u32, u32) {
    if cell.blocked {
        return (JAM_FILL, JAM_BORDER);
    }
    let brightness = i32::from(cell.brightness);
    let fill = mix(FILL_OFF, FILL_ON, brightness, 64);
    let border = match cell.colour.and_then(colour_rgb) {
        Some(rgb) => 0xFF00_0000 | rgb,
        None => mix(BORDER_OFF, BORDER_ON, brightness, 64),
    };
    (fill, border)
}

pub fn public_colours(cell: &Cell) -> (u32, u32) {
    base(cell)
}

pub fn private_colours(cell: &Cell) -> (u32, u32) {
    let brightness = i32::from(cell.brightness);
    let (fill, border) = if cell.owner == Owner::You && !cell.blocked {
        (
            mix(PRIVATE_FILL_OFF, PRIVATE_FILL_ON, brightness, 64),
            mix(PRIVATE_BORDER_OFF, PRIVATE_BORDER_ON, brightness, 64),
        )
    } else {
        base(cell)
    };
    if cell.public {
        (
            mix(fill, JAM_FILL, 50, 100),
            mix(border, JAM_BORDER, 70, 100),
        )
    } else {
        (fill, border)
    }
}

pub fn public_tooltip(freq: u16, name: Option<&str>) -> String {
    match name {
        Some(name) => format!("{freq} {name}"),
        None => freq.to_string(),
    }
}

pub fn private_tooltip(cell: &Cell) -> String {
    let freq = cell.freq;
    if cell.blocked {
        format!("Jammed {freq}")
    } else if cell.owner == Owner::You {
        format!("Owned {freq}")
    } else if cell.owner == Owner::Other {
        format!("Private {freq}")
    } else if cell.public {
        format!("Public {freq}")
    } else if cell.shared {
        format!("Shared {freq}")
    } else {
        freq.to_string()
    }
}

pub fn private_click(cell: &Cell, may_use: bool, player: &str) -> Option<String> {
    if !may_use || cell.public || !cell.shared {
        return None;
    }
    if cell.owner == Owner::Nobody {
        Some(player.to_string())
    } else {
        Some(String::new())
    }
}

pub fn pack(on: &[bool]) -> Vec<u8> {
    let mut out = vec![0u8; BIT_BYTES];
    for (index, bit) in on.iter().take(usize::from(MAX_FREQ)).enumerate() {
        if *bit {
            if let Some(byte) = out.get_mut(index / 8) {
                *byte |= 1u8 << (index % 8);
            }
        }
    }
    out
}

pub fn unpack(bytes: &[u8]) -> Vec<bool> {
    (0..usize::from(MAX_FREQ))
        .map(|index| {
            bytes
                .get(index / 8)
                .is_some_and(|byte| (byte >> (index % 8)) & 1 == 1)
        })
        .collect()
}
