//! The three machines' screens: slots, texts and gauges as the originals place them.

use advanced_machines::Machine;
use advanced_machines::machine::{MAX_PROGRESS, State};
use mod_api::*;
use rekkit_core::eu::Buffer;
use rekkit_hooks::page::{LABEL, Page};

const SIZE: [f32; 2] = [176.0, 166.0];

/// `part` of `whole` on a gauge `size` long.
fn scaled(part: i32, whole: i32, size: i32) -> i32 {
    let length = i64::from(part) * i64::from(size) / i64::from(whole.max(1));
    length.clamp(0, i64::from(size)) as i32
}

/// What the server sends the screen: bolt height, arrow length and speed.
pub fn data(state: &State, buffer: &Buffer) -> Vec<i32> {
    vec![
        scaled(buffer.energy, buffer.capacity, 14),
        scaled(state.progress, MAX_PROGRESS, 24),
        state.speed,
    ]
}

/// The screen's size and where its slots sit.
pub fn screen(machine: Machine) -> Screen {
    let own: &[[f32; 2]] = match machine {
        Machine::RotaryMacerator => &[
            [56.0, 17.0],
            [56.0, 53.0],
            [115.0, 25.0],
            [115.0, 46.0],
            [152.0, 6.0],
            [152.0, 24.0],
            [152.0, 42.0],
            [152.0, 60.0],
            [75.0, 17.0],
        ],
        Machine::SingularityCompressor => &[
            [56.0, 17.0],
            [56.0, 53.0],
            [115.0, 35.0],
            [152.0, 6.0],
            [152.0, 24.0],
            [152.0, 42.0],
            [152.0, 60.0],
        ],
        Machine::CentrifugeExtractor => &[
            [56.0, 17.0],
            [56.0, 53.0],
            [115.0, 17.0],
            [115.0, 35.0],
            [115.0, 53.0],
            [152.0, 6.0],
            [152.0, 24.0],
            [152.0, 42.0],
            [152.0, 60.0],
        ],
    };
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: own.iter().copied().map(Some).collect(),
        inventory_x: 8.0,
        inventory_y: 84.0,
        own_labels: true,
        ..Screen::default()
    }
}

/// Draws the background, the gauges and the texts.
pub fn draw(machine: Machine, event: &mut ScreenDrawV2Event<'_>) {
    let at = |i: usize| event.data.get(i).copied().unwrap_or(0);
    let (bolt, arrow, speed) = (at(0), at(1), at(2));
    let (texture, title, title_x, arrow_x, label, label_x, value) = match machine {
        Machine::RotaryMacerator => (
            "advanced_machines:gui/rotary_macerator",
            "Rotary Macerator",
            49.0,
            75.0,
            "Speed:",
            10.0,
            format!("{speed:5} RPM"),
        ),
        Machine::SingularityCompressor => (
            "advanced_machines:gui/singularity_compressor",
            "Singularity Compressor",
            32.0,
            79.0,
            "Pressure:",
            6.0,
            format!("{:6} PSI", speed.saturating_mul(10)),
        ),
        Machine::CentrifugeExtractor => (
            "advanced_machines:gui/centrifuge_extractor",
            "Centrifuge Extractor",
            49.0,
            79.0,
            "Speed:",
            10.0,
            format!("{speed:5} M/S"),
        ),
    };
    let mut page = Page::new(event.draw, event.origin, texture, SIZE);
    // The bolt fills from its foot.
    let height = bolt as f32;
    if height > 0.0 {
        let from = 14.0 - height;
        page.part([56.0, 36.0 + from], [176.0, from], [14.0, height]);
    }
    // The original draws the arrow one pixel long even with no progress.
    page.part([arrow_x, 34.0], [176.0, 14.0], [arrow as f32 + 1.0, 16.0]);
    page.text(title, [title_x, 6.0], LABEL);
    page.text(label, [label_x, 36.0], LABEL);
    page.text(&value, [10.0, 44.0], LABEL);
    page.text("Inventory", [8.0, 72.0], LABEL);
}
