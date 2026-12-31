use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};

const SIZE: [f32; 2] = [176.0, 166.0];
const TEXTURE: &str = "charging_rustbench:gui/charging_bench";
const BOLT: [f32; 2] = [24.0, 23.0];

pub fn screen() -> Screen {
    let work = [19.0, 37.0, 55.0]
        .into_iter()
        .flat_map(|y| [61.0, 79.0, 97.0, 115.0].map(|x| [x, y]));
    let upgrades = [8.0, 26.0, 44.0, 62.0].map(|y| [152.0, y]);
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: work
            .chain([[24.0, 40.0]])
            .chain(upgrades)
            .map(Some)
            .collect(),
        inventory_x: 8.0,
        inventory_y: 84.0,
        own_labels: true,
        ..Screen::default()
    }
}

pub fn draw(event: &mut ScreenDrawV2Event<'_>) {
    let lit = event.data.first().copied().unwrap_or(0).clamp(0, 14) as f32;
    let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
    let unlit = 14.0 - lit;
    page.part([BOLT[0], BOLT[1] + unlit], [176.0, unlit], [14.0, lit]);
    page.text("Charging RustBench", [54.0, 6.0], LABEL);
    page.text("Inventory", [8.0, 72.0], LABEL);
}
