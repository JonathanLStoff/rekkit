use mod_api::client::widgets::{Button, Outcome, WidgetId, Widgets};
use mod_api::*;
use sensors::MOD_ID;
use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use crate::{network, settings};

const KEY: &str = "sensornet";
const INVENTORY_KEY: &str = "key.inventory";

const TITLE: [f32; 2] = [-100.0, -100.0];
const FULL: [f32; 2] = [100.0, -100.0];
const HEADER: [f32; 2] = [-200.0, -80.0];
const FIRST_ROW: f32 = -60.0;
const ROW: f32 = 16.0;
const ROWS: usize = 6;
const COLUMN_GAP: f32 = 20.0;
const REFRESH: [f32; 2] = [-100.0, 74.0];
const OK: [f32; 2] = [0.0, 74.0];
const BUTTON_SIZE: [f32; 2] = [80.0, 20.0];

const HEADER_TEXT: &str = "Channel - Ctrl - Snsr  ";
const TITLE_COLOUR: u32 = 0xFF20_FFFF;
const WHITE: u32 = 0xFFFF_FFFF;

const DARK: [u32; 2] = [0xC010_1010, 0xD010_1010];

#[derive(PayloadCodec)]
struct Asked {
    refresh: bool,
}

#[derive(PayloadCodec)]
struct Told {
    full: bool,

    channels: Vec<Status>,
}

#[derive(PayloadCodec)]
enum Status {
    Vacant,
    NotUsed,
    Used { controllers: u16, sensors: u16 },
}

static TO_SERVER: OnceLock<ToServer<Asked>> = OnceLock::new();
static TO_CLIENT: OnceLock<ToClient<Told>> = OnceLock::new();

static KNOWN: Mutex<BTreeSet<u8>> = Mutex::new(BTreeSet::new());

struct View {
    told: Option<Told>,
    widgets: Widgets,
    refresh: WidgetId,
    ok: WidgetId,

    asked: Option<Asked>,
    closing: bool,
}

static OPEN: Mutex<Option<View>> = Mutex::new(None);

fn known() -> MutexGuard<'static, BTreeSet<u8>> {
    KNOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

fn open() -> MutexGuard<'static, Option<View>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar) {
    r.register_key_mapping(
        KeyRegistration::new(KEY, "key.keyboard.semicolon")
            .label("Open SensorNet")
            .context(KeyConflictContext::InGame),
    );

    let mut payloads = r.payload_handlers();
    let mut version = payloads.registrar("1");
    let id = |name: &str| PayloadId(format!("{MOD_ID}:{name}"));
    let to_server = version.play_to_server_typed::<Asked>(id("sensornet_ask"), |asked, context| {
        let player = context.player().map_err(|error| format!("{error:?}"))?;
        let host = context
            .server_host()
            .map_err(|error| format!("{error:?}"))?;
        if let (Some(to_client), Some(player)) = (TO_CLIENT.get(), host.player(player.uuid())) {
            let _ = to_client.send(host, player, &answer(asked.refresh));
        }
        Ok(())
    });
    let _ = TO_SERVER.set(to_server);
    let to_client = version.play_to_client_typed::<Told>(id("sensornet_tell"), |told, _| {
        if let Some(view) = open().as_mut() {
            view.told = Some(told);
        }
        Ok(())
    });
    let _ = TO_CLIENT.set(to_client);
}

pub fn server_tick() {
    let used = network::network().used();
    known().extend(used.iter().map(|usage| usage.channel));
}

pub fn server_stopped() {
    known().clear();
}

fn answer(refresh: bool) -> Told {
    let limit = settings::max_channels();
    let (used, full) = {
        let network = network::network();
        (network.used(), network.free(limit).is_none())
    };
    let mut known = known();
    if refresh {
        known.clear();
    }
    known.extend(used.iter().map(|usage| usage.channel));

    let last = used.last().map_or(limit, |usage| usage.channel.max(limit));
    let count = |members: usize| u16::try_from(members).unwrap_or(u16::MAX);
    let status = |channel: u8| match used.iter().find(|usage| usage.channel == channel) {
        Some(usage) => Status::Used {
            controllers: count(usage.controllers),
            sensors: count(usage.sensors),
        },
        None if known.contains(&channel) => Status::NotUsed,
        None => Status::Vacant,
    };
    Told {
        full,
        channels: (0..=last).map(status).collect(),
    }
}

impl View {
    fn new() -> Self {
        let mut widgets = Widgets::new();

        let mut button = |label: &str| {
            let rect = [0.0, 0.0, BUTTON_SIZE[0], BUTTON_SIZE[1]];
            widgets.add_button(Button::new(rect, Text::literal(label)))
        };
        let (refresh, ok) = (button("Refresh"), button("OK"));
        Self {
            told: None,
            widgets,
            refresh,
            ok,
            asked: Some(Asked { refresh: false }),
            closing: false,
        }
    }

    fn act(&mut self, outcome: Outcome) -> bool {
        match outcome {
            Outcome::Pressed(id) if id == self.ok => self.closing = true,
            Outcome::Pressed(id) if id == self.refresh => {
                self.asked = Some(Asked { refresh: true });
            }
            _ => {}
        }
        outcome.handled()
    }
}

fn with<R>(host: &dyn ClientHost, f: impl FnOnce(&mut View) -> R) -> Option<R> {
    if host.mod_screen() != Some(MOD_ID) {
        return None;
    }
    open().as_mut().map(f)
}

pub fn client_tick(host: &mut dyn ClientHost) {
    if host.consume_click(MOD_ID, KEY) && host.mod_screen_open(MOD_ID) {
        *open() = Some(View::new());
    }
    let Some((asked, closing)) = with(host, |view| (view.asked.take(), view.closing)) else {
        *open() = None;
        return;
    };
    if closing {
        host.mod_screen_close(MOD_ID);
        *open() = None;
    } else if let (Some(asked), Some(to_server)) = (asked, TO_SERVER.get()) {
        let _ = to_server.send(host, &asked);
    }
}

pub fn key(host: &dyn ClientHost, key: &str, modifiers: u32) -> bool {
    with(host, |view| {
        let inventory = host
            .all_keybinds()
            .iter()
            .any(|bind| bind.owner.is_empty() && bind.id == INVENTORY_KEY && bind.key == key);
        if inventory {
            view.closing = true;
            return true;
        }
        let outcome = view.widgets.key_pressed(host, key, modifiers);
        view.act(outcome)
    })
    .unwrap_or(false)
}

pub fn press(host: &dyn ClientHost, at: [f32; 2], button: i32, modifiers: u32) -> bool {
    with(host, |view| {
        let outcome = view.widgets.mouse_pressed(host, at, button, modifiers);
        view.act(outcome)
    })
    .unwrap_or(false)
}

pub fn draw(host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2]) {
    with(host, |view| paint(host, draw, view, mouse));
}

fn paint(host: &dyn ClientHost, draw: &mut dyn DrawContext, view: &mut View, mouse: [f32; 2]) {
    let [width, height] = draw.size();
    let middle = [width, height].map(|side| (side / 2.0).floor());
    let from_middle = |[x, y]: [f32; 2]| [middle[0] + x, middle[1] + y];

    draw.fill_gradient([0.0, 0.0, width, height], DARK[0], DARK[1]);
    centred(draw, "SensorNet", from_middle(TITLE), TITLE_COLOUR);
    if let Some(told) = &view.told {
        let full = format!("Network Full?:{}", told.full);
        centred(draw, &full, from_middle(FULL), WHITE);
        let column = draw.text_width(HEADER_TEXT) + COLUMN_GAP;
        for (nth, rows) in told.channels.chunks(ROWS).enumerate() {
            let x = HEADER[0] + column * nth as f32;
            draw.text(HEADER_TEXT, from_middle([x, HEADER[1]]), WHITE, true);
            for (row, status) in rows.iter().enumerate() {
                let line = line(nth * ROWS + row, status);
                let at = from_middle([x, FIRST_ROW + ROW * row as f32]);
                draw.text(&line, at, WHITE, true);
            }
        }
    }

    for (id, at) in [(view.refresh, REFRESH), (view.ok, OK)] {
        if let Some(button) = view.widgets.button_mut(id) {
            let [x, y] = from_middle(at);
            button.rect = [x, y, BUTTON_SIZE[0], BUTTON_SIZE[1]];
        }
    }

    let _ = view.widgets.draw(draw, host, mouse);
}

fn line(channel: usize, status: &Status) -> String {
    match status {
        Status::Vacant => format!("{channel}.0 - Vacant"),
        Status::NotUsed => format!("{channel}.0 - Not Used"),
        Status::Used {
            controllers,
            sensors,
        } => format!("{channel}.0 - {controllers} - {sensors}"),
    }
}

fn centred(draw: &mut dyn DrawContext, text: &str, [x, y]: [f32; 2], argb: u32) {
    let x = x - (draw.text_width(text) / 2.0).floor();
    draw.text(text, [x, y], argb, true);
}
