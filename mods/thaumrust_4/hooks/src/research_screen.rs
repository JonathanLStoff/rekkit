use crate::knowledge;
use mod_api::*;
use rekkit_hooks::page::Page;
use std::sync::Mutex;
use tc::aspect::{ASPECTS, Aspect};
use tc::puzzle::DIRS;

const SIZE: [f32; 2] = [255.0, 255.0];
const TEXTURE: &str = "thaumrust_4:gui/research_table";
const CENTRE: [f32; 2] = [169.0, 83.0];
const HEX: f32 = 9.0;
const PER_PAGE: usize = 25;
const SHOWN_ROW: usize = 5;
const PLATE: [f32; 4] = [0.0, 158.0, 16.0, 16.0];
const FIXED: [f32; 4] = [16.0, 158.0, 16.0, 16.0];
const PLACED: [f32; 4] = [32.0, 158.0, 16.0, 16.0];
const LIST: [f32; 4] = [48.0, 158.0, 16.0, 16.0];
const ICON: [f32; 4] = [0.0, 0.0, 16.0, 16.0];
const LINK: u32 = 0xFF_00_99_CC;
const INK: u32 = 0x2B_1B_0E;
const FADED: u32 = 0x55_55_55;
const PICKED: u32 = 0x80_FF_D7_00;
const EMPTY: i32 = 0;
const FIXED_KIND: i32 = 1;

pub const OP_PLACE: i32 = 1;
pub const OP_REMOVE: i32 = 2;
pub const OP_COMBINE: i32 = 3;

static PAGE: Mutex<usize> = Mutex::new(0);
static PICK: Mutex<[Option<usize>; 2]> = Mutex::new([None, None]);

pub fn screen() -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: [[14.0, 10.0], [70.0, 10.0]].into_iter().map(Some).collect(),
        inventory_x: 48.0,
        inventory_y: 175.0,
        own_labels: true,
        ..Screen::default()
    }
}

pub fn pack(op: i32, a: usize, b: usize) -> i32 {
    (op << 16) | ((a as i32 & 0xff) << 8) | (b as i32 & 0xff)
}

fn code(hex: [i32; 2]) -> usize {
    ((hex[0] + 8) * 16 + (hex[1] + 8)) as usize
}

fn icon(tag: &str) -> String {
    format!("thaumrust_4:aspect/{tag}")
}

fn shown() -> Vec<usize> {
    let Some(know) = knowledge::mine() else {
        return Vec::new();
    };
    ASPECTS
        .iter()
        .enumerate()
        .filter(|(_, aspect)| know.discovered.contains(aspect.tag))
        .map(|(i, _)| i)
        .collect()
}

fn page_cells() -> Vec<usize> {
    let all = shown();
    let last = all.len().div_ceil(PER_PAGE).saturating_sub(1);
    let now = (*PAGE.lock().unwrap_or_else(|e| e.into_inner())).min(last);
    all.into_iter()
        .skip(now * PER_PAGE)
        .take(PER_PAGE)
        .collect()
}

fn cell_at(n: usize) -> [f32; 2] {
    [
        10.0 + 16.0 * (n / SHOWN_ROW) as f32,
        40.0 + 16.0 * (n % SHOWN_ROW) as f32,
    ]
}

fn hex_at(q: i32, r: i32) -> [f32; 2] {
    [
        CENTRE[0] + 1.5 * HEX * q as f32,
        CENTRE[1] + 3f32.sqrt() * HEX * (r as f32 + q as f32 / 2.0),
    ]
}

fn hex_under(x: f32, y: f32) -> Option<[i32; 2]> {
    let (dx, dy) = (x - CENTRE[0], y - CENTRE[1]);
    let qq = (2.0 / 3.0) * dx / HEX;
    let rr = ((1.0 / 3.0) * 3f32.sqrt() * -dy - (1.0 / 3.0) * dx) / HEX;
    let (x0, y0, z0) = (qq.round(), rr.round(), (-qq - rr).round());
    let (ex, ey, ez) = ((x0 - qq).abs(), (y0 - rr).abs(), (z0 - (-qq - rr)).abs());
    let (rx, rz) = if ex > ey && ex > ez {
        (-y0 - z0, z0)
    } else if ey > ez {
        (x0, z0)
    } else {
        (x0, -x0 - y0)
    };
    let hex = [rx as i32, rz as i32];
    (hex[0].abs() <= 4 && hex[1].abs() <= 4 && (hex[0] + hex[1]).abs() <= 4).then_some(hex)
}

fn inside(at: [f32; 2], [x, y, w, h]: [f32; 4]) -> bool {
    (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1])
}

pub fn click(event: &mut ScreenClickEvent<'_>) -> Option<i32> {
    let at = event.at;
    if inside(at, [27.0, 121.0, 24.0, 8.0]) || inside(at, [51.0, 121.0, 24.0, 8.0]) {
        let mut page = PAGE.lock().unwrap_or_else(|e| e.into_inner());
        if inside(at, [27.0, 121.0, 24.0, 8.0]) {
            *page = page.saturating_sub(1);
        } else {
            *page += 1;
        }
        return Some(0);
    }
    if inside(at, [10.0, 40.0, 80.0, 80.0]) {
        let n = ((at[0] - 10.0) / 16.0) as usize * SHOWN_ROW + ((at[1] - 40.0) / 16.0) as usize;
        let Some(&index) = page_cells().get(n) else {
            return Some(0);
        };
        let mut pick = PICK.lock().unwrap_or_else(|e| e.into_inner());
        *pick = match *pick {
            [None, _] => [Some(index), None],
            [Some(a), None] if a != index => [Some(a), Some(index)],
            _ => [Some(index), None],
        };
        return Some(0);
    }
    if inside(at, [35.0, 139.0, 32.0, 16.0]) {
        let mut pick = PICK.lock().unwrap_or_else(|e| e.into_inner());
        return Some(match *pick {
            [Some(a), Some(b)] => {
                *pick = [None, None];
                pack(OP_COMBINE, a, b)
            }
            _ => 0,
        });
    }
    if inside(at, [94.0, 8.0, 150.0, 150.0]) {
        let hex = hex_under(at[0], at[1])?;
        let code = code(hex);
        if event.right {
            return Some(pack(OP_REMOVE, 0, code));
        }
        let mut pick = PICK.lock().unwrap_or_else(|e| e.into_inner());
        return Some(match pick[0] {
            Some(a) => {
                pick[0] = pick[1].take();
                pack(OP_PLACE, a, code)
            }
            None => 0,
        });
    }
    None
}

pub fn draw(event: &mut ScreenDrawV2Event<'_>) {
    let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
    page.part([0.0, 0.0], [0.0, 0.0], SIZE);
    let data = &event.data;
    if data.first() == Some(&1) {
        grid(&mut page, data);
    }
    list(&mut page);
    page.text("<", [30.0, 120.0], INK);
    page.text(">", [54.0, 120.0], INK);
    page.text("Combine", [39.0, 143.0], INK);
    if data.get(2) == Some(&0) {
        page.text("No ink", [157.0, 84.0], 0x8B_1E_1E);
    }
}

fn grid(page: &mut Page, data: &[i32]) {
    let cells: Vec<(i32, i32, i32, Option<&'static Aspect>)> = data[3..]
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|c| **c != [0; 4])
        .map(|c| (c[0], c[1], c[2], ASPECTS.get(c[3] as usize)))
        .collect();
    let know = knowledge::mine();
    let discovered = know.as_ref().map(|k| &k.discovered);
    for (i, &(q, r, _, aspect)) in cells.iter().enumerate() {
        for (dq, dr) in DIRS {
            let Some(j) = cells
                .iter()
                .position(|&(oq, or, _, _)| oq == q + dq && or == r + dr)
            else {
                continue;
            };
            let (Some(a), Some(b)) = (aspect, cells[j].3) else {
                continue;
            };
            if j < i || !discovered.is_some_and(|d| tc::puzzle::linked(a.tag, b.tag, d)) {
                continue;
            }
            let (from, to) = (hex_at(q, r), hex_at(cells[j].0, cells[j].1));
            for step in 1..6 {
                let t = step as f32 / 6.0;
                let p = [
                    from[0] + (to[0] - from[0]) * t,
                    from[1] + (to[1] - from[1]) * t,
                ];
                page.fill([p[0] - 1.0, p[1] - 1.0, 2.0, 2.0], LINK);
            }
        }
    }
    for (q, r, kind, aspect) in cells {
        let at = hex_at(q, r);
        let origin = [at[0] - 8.0, at[1] - 8.0];
        match (kind, aspect) {
            (EMPTY, _) => page.sprite(TEXTURE, PLATE, origin, None),
            (kind, Some(aspect)) => {
                let part = if kind == FIXED_KIND { FIXED } else { PLACED };
                page.sprite(TEXTURE, part, origin, Some(aspect.colour));
                page.sprite(&icon(aspect.tag), ICON, origin, None);
            }
            _ => {}
        }
    }
}

fn list(page: &mut Page) {
    let know = knowledge::mine();
    let picked = *PICK.lock().unwrap_or_else(|e| e.into_inner());
    for (n, index) in page_cells().into_iter().enumerate() {
        let aspect = &ASPECTS[index];
        let at = cell_at(n);
        let amount = know
            .as_ref()
            .and_then(|k| k.pools.get(aspect.tag).copied())
            .unwrap_or(0);
        if picked.contains(&Some(index)) {
            page.fill([at[0] - 1.0, at[1] - 1.0, 18.0, 18.0], PICKED);
        }
        let colour = if amount > 0 { aspect.colour } else { FADED };
        page.sprite(TEXTURE, LIST, at, Some(colour));
        page.sprite(&icon(aspect.tag), ICON, at, (amount <= 0).then_some(FADED));
    }
}
