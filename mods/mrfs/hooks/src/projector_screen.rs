use crate::network;
use crate::security;
use mod_api::*;
use mrfs::access::{AccessType, Right};
use mrfs::power::percent;
use rekkit_hooks::Game;
use rekkit_hooks::machine;
use rekkit_hooks::page::{LABEL, Page};

pub const MANUAL: &str = "mrfs:manual";
pub const ACCESS: &str = "mrfs:access";
const TEXTURE: &str = "mrfs:gui/projector";
const SIZE: [f32; 2] = [176.0, 207.0];
pub const SWITCH_BUTTON: i32 = 1;
pub const SWITCH_AT: [f32; 2] = [8.0, 100.0];
pub const SWITCH_SIZE: [f32; 2] = [80.0, 14.0];
pub const ACCESS_BUTTON: i32 = 2;
const ACCESS_AT: [f32; 2] = [92.0, 100.0];
const ACCESS_SIZE: [f32; 2] = [84.0, 14.0];
const BAR_AT: [f32; 2] = [8.0, 118.0];
const BAR_WIDTH: i64 = 160;
const BAR_HEIGHT: f32 = 5.0;
const LINKS: [(&str, &str); 6] = [
    ("mrfs:capacitor", "capacitor"),
    ("mrfs:projector", "projector"),
    ("mrfs:extractor", "extractor"),
    ("mrfs:converter", "converter"),
    ("mrfs:security_station", "security station"),
    ("mrfs:defence_station", "defence station"),
];
pub const STATES: [&str; 3] = ["idle", "running", "no power source"];

pub fn linked_code(block: &str) -> i32 {
    LINKS
        .iter()
        .position(|(id, _)| *id == block)
        .map_or(0, |index| index as i32 + 1)
}

pub fn screen() -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: vec![
            Some([8.0, 22.0]),
            Some([26.0, 22.0]),
            Some([44.0, 22.0]),
            Some([62.0, 22.0]),
            Some([80.0, 22.0]),
            Some([8.0, 44.0]),
            Some([26.0, 44.0]),
            Some([44.0, 44.0]),
            Some([62.0, 44.0]),
            Some([80.0, 44.0]),
            Some([98.0, 44.0]),
            Some([116.0, 22.0]),
            Some([116.0, 44.0]),
        ],
        inventory_x: 8.0,
        inventory_y: 125.0,
        own_labels: true,
        ..Screen::default()
    }
}

pub fn button(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
    if !matches!(event.context.id, SWITCH_BUTTON | ACCESS_BUTTON) {
        return;
    }
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let id = machine::get::<i32>(&event.entity.nbt, network::ID).unwrap_or(0);
    if !security::may_at(
        &mut game,
        event.context.pos,
        id,
        event.context.player,
        Right::Eb,
    ) {
        return;
    }
    if event.context.id == ACCESS_BUTTON {
        let access = AccessType::from_index(
            u8::try_from(network::int(&event.entity.nbt, ACCESS)).unwrap_or(0),
        );
        machine::put(
            &mut event.entity.nbt,
            ACCESS,
            &i64::from(access.next().index()),
        );
        return;
    }
    let manual = machine::get::<bool>(&event.entity.nbt, MANUAL).unwrap_or(false);
    machine::put(&mut event.entity.nbt, MANUAL, &!manual);
}

fn access_label(access: AccessType) -> &'static str {
    match access {
        AccessType::Admin => "access: admin",
        AccessType::Everyone => "access: everyone",
        AccessType::Capacitor => "access: capacitor",
        AccessType::Projector => "access: projector",
    }
}

pub fn draw(event: &mut ScreenDrawV2Event<'_>) {
    let values: Vec<i64> = event.data.iter().map(|value| i64::from(*value)).collect();
    let at = |index: usize| values.get(index).copied().unwrap_or(0);
    let state = usize::try_from(at(2)).unwrap_or(0).min(STATES.len() - 1);
    let manual = at(3) != 0;
    let linked = usize::try_from(at(4)).unwrap_or(0);
    let device = match linked {
        0 => "none",
        index => LINKS.get(index - 1).map_or("device", |link| link.1),
    };
    let mode = if manual {
        "mode: manual"
    } else {
        "mode: redstone"
    };
    paint(
        event,
        TEXTURE,
        "Force Field Projector",
        [at(0), at(1).max(1)],
        state,
        &format!("linked: {device}"),
        mode,
    );
    let access = AccessType::from_index(u8::try_from(at(5)).unwrap_or(0));
    let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
    page.button(
        [ACCESS_AT[0], ACCESS_AT[1], ACCESS_SIZE[0], ACCESS_SIZE[1]],
        access_label(access),
    );
}

pub fn paint(
    event: &mut ScreenDrawV2Event<'_>,
    texture: &'static str,
    title: &str,
    energy: [i64; 2],
    state: usize,
    link: &str,
    mode: &str,
) {
    let [stored, capacity] = energy;
    let mut page = Page::new(event.draw, event.origin, texture, SIZE);
    page.title(title, SIZE[0], 6.0);
    page.text(&format!("FE: {stored} / {capacity}"), [8.0, 66.0], LABEL);
    page.text(
        &format!("state: {}", STATES.get(state).copied().unwrap_or("?")),
        [8.0, 78.0],
        LABEL,
    );
    page.text(link, [8.0, 90.0], LABEL);
    page.button(
        [SWITCH_AT[0], SWITCH_AT[1], SWITCH_SIZE[0], SWITCH_SIZE[1]],
        mode,
    );
    page.fill(
        [BAR_AT[0], BAR_AT[1], BAR_WIDTH as f32, BAR_HEIGHT],
        0xff30_3030,
    );
    let filled = BAR_WIDTH * percent(stored, capacity) / 100;
    if filled > 0 {
        page.fill(
            [BAR_AT[0], BAR_AT[1], filled as f32, BAR_HEIGHT],
            0xff3f_b950,
        );
    }
}
