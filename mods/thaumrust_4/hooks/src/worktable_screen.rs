use crate::worktable::PRIMALS;
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};

const SIZE: [f32; 2] = [190.0, 234.0];
const TEXTURE: &str = "thaumrust_4:gui/arcane_worktable";
const SHORT: u32 = 0xFF_5555;
const TAGS: [[f32; 2]; 6] = [
    [72.0, 21.0],
    [24.0, 43.0],
    [24.0, 102.0],
    [72.0, 124.0],
    [120.0, 102.0],
    [120.0, 43.0],
];

pub fn screen() -> Screen {
    let grid = (0..3).flat_map(|row| {
        (0..3).map(move |col| [40.0 + col as f32 * 24.0, 40.0 + row as f32 * 24.0])
    });
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: [[160.0, 64.0], [160.0, 24.0]]
            .into_iter()
            .chain(grid)
            .map(Some)
            .collect(),
        inventory_x: 16.0,
        inventory_y: 151.0,
        own_labels: true,
        ..Screen::default()
    }
}

pub fn draw(event: &mut ScreenDrawV2Event<'_>) {
    let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
    page.part([0.0, 0.0], [0.0, 0.0], SIZE);
    let mut short = false;
    for (i, at) in TAGS.into_iter().enumerate() {
        let need = event.data.get(i).copied().unwrap_or(0);
        if need <= 0 {
            continue;
        }
        let have = event.data.get(6 + i).copied().unwrap_or(0);
        let lacking = have < need;
        short |= lacking;
        let colour = if lacking {
            SHORT
        } else {
            tc::aspect::find(PRIMALS[i]).map_or(LABEL, |aspect| aspect.colour)
        };
        page.text(&need.to_string(), [at[0] - 8.0, at[1] - 8.0], colour);
    }
    if short {
        page.text("Insufficient vis", [120.0, 46.0], 15625838);
    }
}
