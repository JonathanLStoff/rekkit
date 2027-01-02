use mod_api::*;
use rekkit_hooks::page::Page;

const SIZE: [f32; 2] = [176.0, 166.0];
const TEXTURE: &str = "thaumrust_4:gui/baubles";
const AT: [[f32; 2]; 4] = [[60.0, 24.0], [78.0, 24.0], [96.0, 24.0], [114.0, 24.0]];

pub fn screen() -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: AT.into_iter().map(Some).collect(),
        inventory_x: 8.0,
        inventory_y: 84.0,
        own_labels: true,
        ..Screen::default()
    }
}

pub fn draw(event: &mut MenuScreenDrawEvent<'_>) {
    let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
    page.part([0.0, 0.0], [0.0, 0.0], SIZE);
}
