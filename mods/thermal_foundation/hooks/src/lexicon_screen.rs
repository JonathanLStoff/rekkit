use mod_api::*;
use rekkit_hooks::page::Page;
use tf::lexicon::Screen as Kind;

pub const LIST_ROWS: usize = 8;
const SIZE: [f32; 2] = [206.0, 204.0];
const TITLE_RGB: u32 = 14_531_357;
const WHITE: u32 = 0xFF_FFFF;
const GREY: u32 = 0x80_8080;
const DISPLAY: [f32; 2] = [95.0, 33.0];
const LIST: [f32; 4] = [22.0, 104.0, 162.0, 84.0];
const ROW_HEIGHT: f32 = 10.5;
const SLIDER: [f32; 4] = [184.0, 105.0, 8.0, 82.0];
const THUMB: f32 = 10.0;

const PREVIOUS: [f32; 4] = [57.0, 31.0, 20.0, 20.0];
const NEXT: [f32; 4] = [129.0, 31.0, 20.0, 20.0];
const SET: [f32; 4] = [78.0, 59.0, 20.0, 20.0];
const CLEAR: [f32; 4] = [108.0, 59.0, 20.0, 20.0];
const NAME_PREVIOUS: [f32; 4] = [20.0, 81.0, 20.0, 20.0];
const NAME_NEXT: [f32; 4] = [166.0, 81.0, 20.0, 20.0];
const TRANSMUTE: [f32; 4] = [83.0, 59.0, 40.0, 20.0];

#[derive(Default)]
pub struct View {
    pub cycle: bool,
    pub names: bool,
    pub preferred: bool,
    pub ready: bool,
    pub top: usize,
    pub total: usize,
    pub name: String,
    pub target: String,
    pub rows: Vec<String>,
}

impl View {
    pub fn to_bytes(&self) -> Vec<u8> {
        let flags = [self.cycle, self.names, self.preferred, self.ready].map(u8::from);
        let mut lines = vec![
            flags.map(|flag| flag.to_string()).concat(),
            self.top.to_string(),
            self.total.to_string(),
            self.name.clone(),
            self.target.clone(),
        ];
        lines.extend(self.rows.iter().cloned());
        lines.join("\n").into_bytes()
    }

    pub fn from_bytes(bytes: &[u8]) -> Self {
        let text = String::from_utf8_lossy(bytes);
        let mut lines = text.split('\n').map(str::to_owned);
        let mut line = || lines.next().unwrap_or_default();
        let flags = line();
        let flag = |at: usize| flags.as_bytes().get(at) == Some(&b'1');
        Self {
            cycle: flag(0),
            names: flag(1),
            preferred: flag(2),
            ready: flag(3),
            top: line().parse().unwrap_or(0),
            total: line().parse().unwrap_or(0),
            name: line(),
            target: line(),
            rows: lines.collect(),
        }
    }
}

pub fn layout(kind: Kind) -> Screen {
    let (slots, inventory) = match kind {
        Kind::Study => (vec![None], [-2000.0, -2000.0]),
        Kind::Transmute => (vec![Some([59.0, 61.0]), Some([131.0, 61.0])], [23.0, 114.0]),
    };
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots,
        inventory_x: inventory[0],
        inventory_y: inventory[1],
        own_labels: true,
        own_background: true,
        ..Screen::default()
    }
}

pub fn button(kind: Kind, [x, y]: [f32; 2]) -> Option<i32> {
    let hit =
        |[left, top, w, h]: [f32; 4]| (left..left + w).contains(&x) && (top..top + h).contains(&y);
    let buttons: &[[f32; 4]] = match kind {
        Kind::Study => &[PREVIOUS, NEXT, SET, CLEAR],
        Kind::Transmute => &[PREVIOUS, NEXT, NAME_PREVIOUS, NAME_NEXT, TRANSMUTE],
    };
    if let Some(at) = buttons.iter().position(|button| hit(*button)) {
        return i32::try_from(at).ok();
    }
    if kind == Kind::Transmute {
        return None;
    }
    if hit(LIST) {
        return Some(4 + ((y - LIST[1]) / ROW_HEIGHT) as i32);
    }
    hit(SLIDER).then(|| 100 + ((y - SLIDER[1]) / (SLIDER[3] - 1.0) * 100.0) as i32)
}

fn shown(name: &str) -> String {
    let name = name.strip_prefix("c:").unwrap_or(name);
    let (folder, material) = name.split_once('/').unwrap_or(("", name));
    let folder = match folder {
        "storage_blocks" => "Block",
        "ores" => "Ore",
        "dusts" => "Dust",
        "ingots" => "Ingot",
        "nuggets" => "Nugget",
        other => other,
    };
    let words = material.split('_').map(|word| {
        let mut letters = word.chars();
        letters.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(letters).collect()
        })
    });
    format!("{} {folder}", words.collect::<Vec<String>>().join(" "))
}

pub fn draw(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    origin: [f32; 2],
    kind: Kind,
    view: &View,
) {
    let (texture, title) = match kind {
        Kind::Study => ("thermal_foundation:gui/lexicon_study", "Study"),
        Kind::Transmute => ("thermal_foundation:gui/lexicon_transmute", "Transmute"),
    };
    let centred =
        |draw: &mut dyn DrawContext, text: &str| ((SIZE[0] - draw.text_width(text)) / 2.0).floor();
    let title_x = centred(draw, title);
    let name = shown(&view.name);
    let name_x = centred(draw, &name);
    let mut page = Page::new(draw, origin, texture, SIZE);
    page.text(title, [title_x, 16.0], TITLE_RGB);
    if view.cycle {
        page.button(PREVIOUS, "<");
        page.button(NEXT, ">");
    }
    match kind {
        Kind::Study => {
            page.button(SET, "+");
            if view.preferred {
                page.button(CLEAR, "-");
            }
            page.text(&name, [name_x, 88.0], WHITE);
            for (row, listed) in view.rows.iter().enumerate() {
                let rgb = if *listed == view.name { WHITE } else { GREY };
                let at = [LIST[0] + 4.0, LIST[1] + 1.0 + row as f32 * ROW_HEIGHT];
                page.text(&shown(listed), at, rgb);
            }
            let last = view.total.saturating_sub(LIST_ROWS).max(1);
            let along = view.top.min(last) as f32 / last as f32;
            let y = SLIDER[1] + along * (SLIDER[3] - THUMB);
            page.fill([SLIDER[0], y, SLIDER[2], THUMB], 0xFFC0_C0C0);
        }
        Kind::Transmute => {
            if view.names {
                page.button(NAME_PREVIOUS, "<");
                page.button(NAME_NEXT, ">");
            }
            if view.ready {
                page.button(TRANSMUTE, "Turn");
            }
            if !view.name.is_empty() {
                page.text(&name, [name_x, 88.0], WHITE);
            }
        }
    }
    let key = Identifier::parse(&view.target).ok();
    let stack = key
        .and_then(|key| host.item_key(&key))
        .and_then(|key| ItemStack::new(key, 1));
    if let Some(stack) = stack {
        let at = [origin[0] + DISPLAY[0], origin[1] + DISPLAY[1]];
        draw.item_stack(&stack, at, 16.0);
    }
}
