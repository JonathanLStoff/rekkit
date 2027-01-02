use mod_api::*;

const SIZE: [f32; 2] = [176.0, 166.0];
const AT: [[f32; 2]; 7] = [
    [8.0, 18.0],
    [26.0, 18.0],
    [44.0, 18.0],
    [62.0, 18.0],
    [80.0, 18.0],
    [98.0, 18.0],
    [116.0, 18.0],
];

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
