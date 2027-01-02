use crate::projector_screen;
use crate::reactor_field;
use mod_api::*;
use mrfs::reactor::{self as rules, CHANNELS};
use rekkit_hooks::machine;
use rekkit_hooks::page::{LABEL, Page};

const COOLER_GUI: &str = "mrfs:gui/reactor_cooler";
const MONITOR_GUI: &str = "mrfs:gui/reactor_monitor";
const FIELD_GUI: &str = "mrfs:gui/reactor_field";
pub const NO_REACTOR_MAX: i64 = 10_000;
pub const TARGET_UP: i32 = 1;
pub const TARGET_DOWN: i32 = 2;
pub const MODE_BASE: i32 = 3;
pub const COOLER_MODE_RECTS: [[f32; 4]; 4] = [
    [8.0, 36.0, 34.0, 14.0],
    [46.0, 36.0, 34.0, 14.0],
    [84.0, 36.0, 34.0, 14.0],
    [122.0, 36.0, 34.0, 14.0],
];
pub const COOLER_TARGET_UP: [f32; 4] = [8.0, 64.0, 80.0, 14.0];
pub const COOLER_TARGET_DOWN: [f32; 4] = [92.0, 64.0, 76.0, 14.0];
pub const MONITOR_ROW_Y: [f32; 5] = [33.0, 48.0, 63.0, 78.0, 93.0];
pub const MONITOR_UP_X: f32 = 118.0;
pub const MONITOR_DOWN_X: f32 = 68.0;
const MODE_NAMES: [&str; 4] = ["off", "cool", "heat", "balance"];

#[derive(Clone, Copy)]
pub enum Kind {
    Cooler,
    Monitor,
    Client,
    Field,
}

pub fn draw(kind: Kind, event: &mut ScreenDrawV2Event<'_>) {
    let values: Vec<i64> = event.data.iter().map(|value| i64::from(*value)).collect();
    let at = |index: usize| values.get(index).copied().unwrap_or(0);
    match kind {
        Kind::Cooler => cooler(event, &at),
        Kind::Monitor => monitor(event, &at),
        Kind::Client => client(event, &at),
        Kind::Field => field(event, &at),
    }
}

fn field(event: &mut ScreenDrawV2Event<'_>, at: &dyn Fn(usize) -> i64) {
    let state = usize::try_from(at(2))
        .unwrap_or(0)
        .min(projector_screen::STATES.len() - 1);
    let link = if at(4) == 1 {
        "linked: card"
    } else {
        "linked: none"
    };
    let mode = if at(3) == 1 {
        "water cool: on"
    } else {
        "water cool: off"
    };
    let mut page = Page::new(event.draw, event.origin, FIELD_GUI, [176.0, 223.0]);
    page.title("Reactor Field", 176.0, 6.0);
    page.text(
        &format!("FE: {} / {}", at(0), at(1).max(1)),
        [8.0, 22.0],
        LABEL,
    );
    page.text(
        &format!("state: {}", projector_screen::STATES[state]),
        [8.0, 34.0],
        LABEL,
    );
    page.text(link, [8.0, 46.0], LABEL);
    page.button(
        [
            projector_screen::SWITCH_AT[0],
            projector_screen::SWITCH_AT[1],
            110.0,
            projector_screen::SWITCH_SIZE[1],
        ],
        mode,
    );
}

fn client(event: &mut ScreenDrawV2Event<'_>, at: &dyn Fn(usize) -> i64) {
    let mut page = Page::new(event.draw, event.origin, MONITOR_GUI, [176.0, 223.0]);
    page.title("Reactor Monitor Client", 176.0, 6.0);
    let card = if at(1) == 1 { "linked" } else { "no link card" };
    let monitor = if at(2) == 1 {
        format!("Monitor@{}", at(4))
    } else {
        "none".into()
    };
    let output = if at(3) == 1 { "on" } else { "off" };
    page.text(&format!("card: {card}"), [8.0, 20.0], LABEL);
    page.text(&format!("monitor: {monitor}"), [8.0, 30.0], LABEL);
    page.text(&format!("output: {output}"), [8.0, 40.0], LABEL);
    let chosen = usize::try_from(at(0)).unwrap_or(0).min(CHANNELS - 1);
    page.text(
        &format!("from: {}", CLIENT_NAMES[chosen]),
        [8.0, 50.0],
        LABEL,
    );
    let lit: Vec<String> = (0..CHANNELS)
        .filter(|&channel| (at(5) >> channel) & 1 == 1)
        .map(|channel| channel.to_string())
        .collect();
    let lit = if lit.is_empty() {
        "none".to_string()
    } else {
        lit.join(" ")
    };
    page.text(&format!("channels on: {lit}"), [8.0, 60.0], LABEL);
    for index in 0..CHANNELS {
        page.button(client_rect(index), &format!("Channel {index}"));
    }
}

pub fn client_rect(index: usize) -> [f32; 4] {
    [
        3.0 + 55.0 * (index % 3) as f32,
        73.0 + 25.0 * (index / 3) as f32,
        55.0,
        20.0,
    ]
}

const CLIENT_NAMES: [&str; CHANNELS] = [
    "channel 0 active",
    "channel 1 above 1",
    "channel 2 above 2",
    "channel 3 above 3",
    "channel 4 above 4",
    "channel 5 above 5",
];

fn cooler(event: &mut ScreenDrawV2Event<'_>, at: &dyn Fn(usize) -> i64) {
    let (mode, target, heat, max, found) = (at(0), at(1), at(2), at(3), at(4));
    let mut page = Page::new(event.draw, event.origin, COOLER_GUI, [176.0, 223.0]);
    page.title("Reactor Cooler", 176.0, 6.0);
    let name = MODE_NAMES[usize::try_from(mode).unwrap_or(0).min(MODE_NAMES.len() - 1)];
    page.text(&format!("mode: {name}"), [8.0, 22.0], LABEL);
    if found == 1 {
        page.text(&format!("heat: {heat} / {max}"), [8.0, 88.0], LABEL);
        page.text(&format!("target: {target}"), [8.0, 52.0], LABEL);
    } else {
        page.text("no reactor in range", [8.0, 88.0], LABEL);
    }
    for (index, rect) in COOLER_MODE_RECTS.iter().enumerate() {
        page.button(*rect, MODE_NAMES[index]);
    }
    page.button(COOLER_TARGET_UP, "target +100");
    page.button(COOLER_TARGET_DOWN, "target -100");
}

fn monitor(event: &mut ScreenDrawV2Event<'_>, at: &dyn Fn(usize) -> i64) {
    let mut page = Page::new(event.draw, event.origin, MONITOR_GUI, [176.0, 223.0]);
    page.title("Reactor Monitor", 176.0, 6.0);
    let state = |channel: usize| if at(channel) == 1 { "on" } else { "off" };
    page.text(
        &format!("channel 0 active: {}", state(0)),
        [8.0, 20.0],
        LABEL,
    );
    for (index, y) in MONITOR_ROW_Y.iter().enumerate() {
        page.text(
            &format!("ch {}: {}", index + 1, state(index + 1)),
            [8.0, y + 2.0],
            LABEL,
        );
        page.text(&at(CHANNELS + index).to_string(), [80.0, y + 2.0], LABEL);
        page.button([MONITOR_UP_X, *y, 10.0, 10.0], "+");
        page.button([MONITOR_DOWN_X, *y, 10.0, 10.0], "-");
    }
}

pub fn press_server(kind: Kind, id: i32, nbt: &mut Compound) {
    match kind {
        Kind::Cooler => cooler_press(id, nbt),
        Kind::Monitor => monitor_press(id, nbt),
        Kind::Client => {
            if (0..CHANNELS as i32).contains(&id) {
                machine::put(nbt, "mrfs:rmc_channel", &i64::from(id));
            }
        }
        Kind::Field => {
            if id == projector_screen::SWITCH_BUTTON {
                let on = reactor_field::water_on(nbt);
                machine::put(nbt, reactor_field::WATER_COOL, &!on);
            }
        }
    }
}

fn cooler_press(id: i32, nbt: &mut Compound) {
    let target = machine::get::<i64>(nbt, "mrfs:rc_target").unwrap_or(0);
    let max = machine::get::<i64>(nbt, "mrfs:rc_max").unwrap_or(NO_REACTOR_MAX);
    match id {
        TARGET_UP => machine::put(
            nbt,
            "mrfs:rc_target",
            &rules::step_target(target, true, max),
        ),
        TARGET_DOWN => machine::put(
            nbt,
            "mrfs:rc_target",
            &rules::step_target(target, false, max),
        ),
        MODE_BASE..=6 => machine::put(nbt, "mrfs:rc_mode", &i64::from(id - MODE_BASE)),
        _ => false,
    };
}

fn monitor_press(id: i32, nbt: &mut Compound) {
    if !(0..=9).contains(&id) {
        return;
    }
    let index = usize::try_from(id / 2).unwrap_or(0);
    let max = machine::get::<i64>(nbt, "mrfs:rm_max").unwrap_or(NO_REACTOR_MAX);
    let mut thresholds = machine::get::<[i64; 5]>(nbt, "mrfs:rm_thresholds")
        .unwrap_or([1000, 2000, 3000, 4000, 5000]);
    let up = id % 2 == 0;
    thresholds[index] = rules::step_target(thresholds[index], up, max);
    machine::put(nbt, "mrfs:rm_thresholds", &thresholds);
}
