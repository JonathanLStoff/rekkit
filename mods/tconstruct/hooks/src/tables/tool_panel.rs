use super::tool_station::{FORGE_BLOCK, STATION_BLOCK};
use crate::tool_data;
use mod_api::{ClientHost, ScreenDrawV2Event};

const RESULT: usize = 0;
const AT: [f32; 2] = [146.0, 16.0];
const LINE: f32 = 9.0;
const INK: u32 = 0x40_4040;
const MODIFIERS: usize = 4;

pub fn draw(host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
    let Some(menu) = host.screen_menu() else {
        return;
    };
    let Some(Some(kind)) = menu.kind(host) else {
        return;
    };
    let block: &str = &kind;
    if block != STATION_BLOCK && block != FORGE_BLOCK {
        return;
    }
    let Some(Some(stack)) = menu.slot(host, RESULT) else {
        return;
    };
    let Some(tool) = tool_data::read(&stack) else {
        return;
    };
    let mut lines = vec![
        format!("Dur {}", tool.durability()),
        format!("Spd {}", tool.speed()),
        format!("Atk {}", tool.attack()),
        format!("Lvl {}", tool.harvest_level()),
    ];
    lines.extend(
        tool.modifiers
            .iter()
            .take(MODIFIERS)
            .map(|(id, level)| format!("{id} {level}")),
    );
    let origin = event.origin;
    for (row, line) in lines.iter().enumerate() {
        let at = [origin[0] + AT[0], origin[1] + AT[1] + LINE * row as f32];
        event.draw.text(line, at, 0xFF00_0000 | INK, false);
    }
}
