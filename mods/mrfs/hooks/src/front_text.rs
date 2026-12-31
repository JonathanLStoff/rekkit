use mod_api::*;

const COLOUR: u32 = 0xFFFF_FFFF;
const FULL_BRIGHT: u32 = 0xF0F0;
const LINE: f32 = 9.0;
const SIZE: f32 = 16.0;
const MARGIN: f32 = 1.0;
const LAYER: f32 = 0.01;
const X: [f32; 3] = [1.0, 0.0, 0.0];
const Y: [f32; 3] = [0.0, 1.0, 0.0];

pub fn draw(draw: &mut dyn BlockEntityDrawContext, state: &str, rows: &[String]) {
    let widest = rows
        .iter()
        .map(|row| draw.text_width(&Text::literal(row.as_str())).unwrap_or(0.0))
        .fold(0.0_f32, f32::max);
    if rows.is_empty() || widest <= 0.0 {
        return;
    }
    let room = SIZE - 2.0 * MARGIN;
    let fit = (room / (rows.len() as f32 * LINE)).min(room / widest);
    let scale = fit / SIZE;
    let (axis, degrees) = turn(state);
    draw.push();
    draw.rotate_about(axis, degrees, [0.5; 3]);
    draw.set_light(FULL_BRIGHT);
    draw.translate([MARGIN / SIZE, 1.0 - MARGIN / SIZE, 1.0 + LAYER]);
    draw.scale([scale, -scale, 1.0]);
    for (i, row) in rows.iter().enumerate() {
        let at = [0.0, i as f32 * LINE];
        let _ = draw.text(&Text::literal(row.as_str()), at, COLOUR, true, None);
    }
    draw.pop();
}

fn turn(state: &str) -> ([f32; 3], f32) {
    let facing = state
        .split_once("facing=")
        .and_then(|(_, rest)| rest.split([',', ']']).next())
        .unwrap_or("south");
    match facing {
        "north" => (Y, 180.0),
        "east" => (Y, 90.0),
        "west" => (Y, -90.0),
        "up" => (X, -90.0),
        "down" => (X, 90.0),
        _ => (Y, 0.0),
    }
}
