use mod_api::*;
use std::sync::{Mutex, PoisonError};

pub struct Row {
    pub menu: &'static str,
    pub rect: [f32; 4],
    pub button: i32,
}

pub static ROWS: &[Row] = &[
    Row {
        menu: "mrfs:defence_station",
        rect: [92.0, 50.0, 16.0, 16.0],
        button: 100,
    },
    Row {
        menu: "mrfs:defence_station",
        rect: [148.0, 50.0, 16.0, 16.0],
        button: 101,
    },
    Row {
        menu: "mrfs:security_station",
        rect: [40.0, 28.0, 64.0, 14.0],
        button: 8,
    },
    Row {
        menu: "mrfs:security_station",
        rect: crate::station::VALIDITY_RECT,
        button: 101,
    },
    Row {
        menu: "mrfs:security_station",
        rect: [112.0, 28.0, 56.0, 14.0],
        button: 9,
    },
    Row {
        menu: "mrfs:security_station",
        rect: [40.0, 60.0, 58.0, 14.0],
        button: 0,
    },
    Row {
        menu: "mrfs:security_station",
        rect: [102.0, 60.0, 58.0, 14.0],
        button: 1,
    },
    Row {
        menu: "mrfs:security_station",
        rect: [40.0, 76.0, 58.0, 14.0],
        button: 2,
    },
    Row {
        menu: "mrfs:security_station",
        rect: [102.0, 76.0, 58.0, 14.0],
        button: 3,
    },
    Row {
        menu: "mrfs:security_station",
        rect: [40.0, 92.0, 58.0, 14.0],
        button: 4,
    },
    Row {
        menu: "mrfs:security_station",
        rect: [102.0, 92.0, 58.0, 14.0],
        button: 5,
    },
    Row {
        menu: "mrfs:security_station",
        rect: [40.0, 108.0, 58.0, 14.0],
        button: 6,
    },
    Row {
        menu: "mrfs:security_station",
        rect: [102.0, 108.0, 58.0, 14.0],
        button: 7,
    },
    Row {
        menu: "mrfs:projector",
        rect: [8.0, 100.0, 80.0, 14.0],
        button: 1,
    },
    Row {
        menu: "mrfs:reactor_field",
        rect: [
            crate::projector_screen::SWITCH_AT[0],
            crate::projector_screen::SWITCH_AT[1],
            110.0,
            crate::projector_screen::SWITCH_SIZE[1],
        ],
        button: crate::projector_screen::SWITCH_BUTTON,
    },
    Row {
        menu: "mrfs:control_system",
        rect: crate::control::BUTTON_RECT,
        button: 100,
    },
    Row {
        menu: "mrfs:reactor_cooler",
        rect: [8.0, 36.0, 34.0, 14.0],
        button: 3,
    },
    Row {
        menu: "mrfs:reactor_cooler",
        rect: [46.0, 36.0, 34.0, 14.0],
        button: 4,
    },
    Row {
        menu: "mrfs:reactor_cooler",
        rect: [84.0, 36.0, 34.0, 14.0],
        button: 5,
    },
    Row {
        menu: "mrfs:reactor_cooler",
        rect: [122.0, 36.0, 34.0, 14.0],
        button: 6,
    },
    Row {
        menu: "mrfs:reactor_cooler",
        rect: [8.0, 64.0, 80.0, 14.0],
        button: 1,
    },
    Row {
        menu: "mrfs:reactor_cooler",
        rect: [92.0, 64.0, 76.0, 14.0],
        button: 2,
    },
    Row {
        menu: "mrfs:reactor_monitor",
        rect: [118.0, 33.0, 10.0, 10.0],
        button: 0,
    },
    Row {
        menu: "mrfs:reactor_monitor",
        rect: [68.0, 33.0, 10.0, 10.0],
        button: 1,
    },
    Row {
        menu: "mrfs:reactor_monitor",
        rect: [118.0, 48.0, 10.0, 10.0],
        button: 2,
    },
    Row {
        menu: "mrfs:reactor_monitor",
        rect: [68.0, 48.0, 10.0, 10.0],
        button: 3,
    },
    Row {
        menu: "mrfs:reactor_monitor",
        rect: [118.0, 63.0, 10.0, 10.0],
        button: 4,
    },
    Row {
        menu: "mrfs:reactor_monitor",
        rect: [68.0, 63.0, 10.0, 10.0],
        button: 5,
    },
    Row {
        menu: "mrfs:reactor_monitor",
        rect: [118.0, 78.0, 10.0, 10.0],
        button: 6,
    },
    Row {
        menu: "mrfs:reactor_monitor",
        rect: [68.0, 78.0, 10.0, 10.0],
        button: 7,
    },
    Row {
        menu: "mrfs:reactor_monitor",
        rect: [118.0, 93.0, 10.0, 10.0],
        button: 8,
    },
    Row {
        menu: "mrfs:reactor_monitor",
        rect: [68.0, 93.0, 10.0, 10.0],
        button: 9,
    },
    Row {
        menu: "mrfs:reactor_monitor_client",
        rect: [3.0, 73.0, 55.0, 20.0],
        button: 0,
    },
    Row {
        menu: "mrfs:reactor_monitor_client",
        rect: [58.0, 73.0, 55.0, 20.0],
        button: 1,
    },
    Row {
        menu: "mrfs:reactor_monitor_client",
        rect: [113.0, 73.0, 55.0, 20.0],
        button: 2,
    },
    Row {
        menu: "mrfs:reactor_monitor_client",
        rect: [3.0, 98.0, 55.0, 20.0],
        button: 3,
    },
    Row {
        menu: "mrfs:reactor_monitor_client",
        rect: [58.0, 98.0, 55.0, 20.0],
        button: 4,
    },
    Row {
        menu: "mrfs:reactor_monitor_client",
        rect: [113.0, 98.0, 55.0, 20.0],
        button: 5,
    },
    Row {
        menu: "mrfs:projector",
        rect: [92.0, 100.0, 84.0, 14.0],
        button: 2,
    },
];

static PENDING: Mutex<Option<i32>> = Mutex::new(None);

pub fn press(host: &dyn ClientHost, at: [f32; 2], button: i32) -> bool {
    if button != 0 {
        return false;
    }
    let Some(menu) = host.screen_menu() else {
        return false;
    };
    let kind = menu.kind(host).flatten();
    let Some(row) = ROWS
        .iter()
        .find(|row| kind.as_deref() == Some(row.menu) && over(row.rect, at))
    else {
        return false;
    };
    host.play_local_sound(&SoundPlay::ui("minecraft:ui.button.click"), 0);
    *PENDING.lock().unwrap_or_else(PoisonError::into_inner) = Some(row.button);
    true
}

pub fn client_tick(host: &mut dyn ClientHost) {
    let pressed = PENDING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    let Some(button) = pressed else {
        return;
    };
    if let Some(menu) = host.screen_menu() {
        menu.click_button(host, button);
    }
}

fn over([left, top, width, height]: [f32; 4], [x, y]: [f32; 2]) -> bool {
    (left..left + width).contains(&x) && (top..top + height).contains(&y)
}
