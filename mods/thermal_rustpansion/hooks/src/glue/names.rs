//! The named channels of the tesseracts and the teleport plates: their screens' text boxes and list (the
//! original's `GuiTesseract` and `GuiPlateTeleport`), the messages both sides send for them, and the tesseracts'
//! names, kept with the save. A plate keeps its own name (`plates.rs`).

use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, OnceLock};

use mod_api::*;
use rekkit_hooks::page::fluid_sprite;
use thermal::tesseract::MAX_FREQUENCY;

use super::screens::inside;

const FILE: &str = "channel_names.json";
/// How far a player may stand from the block whose screen they use, squared.
const REACH: f64 = 64.0;
const ROW: f32 = 10.0;
/// The text colours of the original's text boxes and list, and of its chosen line.
const TYPED: u32 = 0xFFE0_E0E0;
const LINE: u32 = 0xFF96_9696;
const CHOSEN: u32 = 0xFFFF_FFFF;
const NAME_MAX: usize = 30;

/// A channel and its name.
pub type Named = (u16, String);

/// What a screen's button asks of the server.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Did {
    /// The check: the block's own channel is set.
    Set,
    /// The cross: the block's own channel is cleared.
    Clear,
    /// The plus: the tesseract's list takes the name, or the plate its destination.
    Add,
    /// The minus: the tesseract's list loses the name, or the plate its destination.
    Remove,
}

const DID: [Did; 4] = [Did::Set, Did::Clear, Did::Add, Did::Remove];

/// The channels the viewer's screen lists. `opened` starts the screen anew on the block's own `channel` (-1 for
/// none) and `name`.
#[derive(PayloadCodec)]
struct Names {
    opened: bool,
    channel: i32,
    name: String,
    numbers: Vec<i32>,
    names: Vec<String>,
}

#[derive(PayloadCodec)]
struct Act {
    x: i32,
    y: i32,
    z: i32,
    did: u8,
    channel: i32,
    name: String,
}

struct Senders {
    names: ToClient<Names>,
    act: ToServer<Act>,
}

static SENDERS: OnceLock<Senders> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let names = view.play_to_client_typed::<Names>(
        PayloadId("thermal_rustpansion:names".into()),
        |value, _| {
            told(&value);
            Ok(())
        },
    );
    let act = view.play_to_server_typed::<Act>(
        PayloadId("thermal_rustpansion:channel".into()),
        |value, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?;
            let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
            let pos = [value.x, value.y, value.z];
            let at = player.entity().position(&*host).ok_or("no position")?;
            let far: f64 = (0..3)
                .map(|i| (at[i] - f64::from(pos[i]) - 0.5).powi(2))
                .sum();
            let level = player.level(&*host).ok_or("no level")?;
            let did = DID.get(usize::from(value.did)).ok_or("no such button")?;
            if far > REACH {
                return Err("too far from the block".into());
            }
            let channel = u16::try_from(value.channel)
                .ok()
                .filter(|&channel| channel <= MAX_FREQUENCY);
            let name: String = value.name.chars().filter(|c| !c.is_control()).collect();
            let name: String = name.trim().chars().take(NAME_MAX).collect();
            let uuid = player.uuid();
            super::tesseracts::act(host, level, pos, uuid, *did, channel, &name);
            super::plates::act(host, level, pos, uuid, *did, channel, &name);
            Ok(())
        },
    );
    let _ = SENDERS.set(Senders { names, act });
}

/// The tesseracts' names, by the owner their channels are found under.
type Kept = BTreeMap<String, BTreeMap<u16, String>>;

static KEPT: Mutex<Option<Kept>> = Mutex::new(None);
/// The players with one of these screens open, and the list each sees.
static VIEWERS: Mutex<Option<HashMap<u128, String>>> = Mutex::new(None);

fn kept<R>(host: &dyn ServerHost, f: impl FnOnce(&mut Kept) -> R) -> Option<R> {
    let mut guard = KEPT.lock().ok()?;
    Some(f(guard.get_or_insert_with(|| super::read_saved(host, FILE))))
}

/// Forgets the names and the viewers: the server has stopped.
pub fn stopped() {
    if let Ok(mut guard) = KEPT.lock() {
        *guard = None;
    }
    if let Ok(mut guard) = VIEWERS.lock() {
        *guard = None;
    }
}

/// The player closed the screen.
pub fn closed(player: u128) {
    if let Ok(mut guard) = VIEWERS.lock()
        && let Some(viewers) = guard.as_mut()
    {
        viewers.remove(&player);
    }
}

/// The names the tesseracts of `owner` have.
pub fn list(host: &dyn ServerHost, owner: &str) -> Vec<Named> {
    let list = kept(host, |all| {
        let list = all.get(owner)?;
        Some(list.iter().map(|(c, name)| (*c, name.clone())).collect())
    });
    list.flatten().unwrap_or_default()
}

/// Names a channel of `owner`'s tesseracts, or takes its name away.
pub fn rename(host: &dyn ServerHost, owner: &str, channel: u16, name: Option<&str>) {
    kept(host, |all| {
        let list = all.entry(owner.to_string()).or_default();
        match name {
            Some(name) => list.insert(channel, name.to_string()),
            None => list.remove(&channel),
        };
        super::write_saved(host, FILE, all);
    });
}

fn message(list: &[Named]) -> Names {
    Names {
        opened: false,
        channel: -1,
        name: String::new(),
        numbers: list.iter().map(|(c, _)| i32::from(*c)).collect(),
        names: list.iter().map(|(_, name)| name.clone()).collect(),
    }
}

fn tell(host: &mut dyn ServerHost, player: u128, message: &Names) {
    if let (Some(senders), Some(player)) = (SENDERS.get(), host.player(player)) {
        let _ = senders.names.send(host, player, message);
    }
}

/// Gives `player`'s screen the list named `key`. `opened` is the block's own channel when the screen just came up.
pub fn show(
    host: &mut dyn ServerHost,
    player: u128,
    key: String,
    list: &[Named],
    opened: Option<Option<u16>>,
) {
    if let Ok(mut guard) = VIEWERS.lock() {
        guard.get_or_insert_default().insert(player, key);
    }
    let mut message = message(list);
    if let Some(own) = opened {
        message.opened = true;
        message.channel = own.map_or(-1, i32::from);
        let own = list.iter().find(|(c, _)| Some(*c) == own);
        message.name = own.map(|(_, name)| name.clone()).unwrap_or_default();
    }
    tell(host, player, &message);
}

/// Gives the changed list named `key` to everyone who sees it.
pub fn changed(host: &mut dyn ServerHost, key: &str, list: &[Named]) {
    let viewers: Vec<u128> = match VIEWERS.lock() {
        Ok(guard) => {
            let all = guard.iter().flatten();
            all.filter(|(_, seen)| *seen == key)
                .map(|(p, _)| *p)
                .collect()
        }
        Err(_) => return,
    };
    let message = message(list);
    for player in viewers {
        tell(host, player, &message);
    }
}

/// Where a screen has its text boxes, buttons, list and slider, and where its sheet has the buttons' pictures.
pub struct Layout {
    texture: &'static str,
    /// The box of the channel's number; the teleport plate has none, its number is the first free one.
    number: Option<[f32; 4]>,
    name: [f32; 4],
    name_max: usize,
    /// In the order of `DID`.
    buttons: [[f32; 4]; 4],
    /// The pictures of the check and of the plus; the second of each pair lies right of the first.
    pictures: [[f32; 2]; 2],
    /// Where the plate writes its destination.
    destination: Option<[f32; 4]>,
    list: [f32; 4],
    slider: [f32; 4],
}

pub static TESSERACT: Layout = Layout {
    texture: "thermal_rustpansion:gui/tesseract",
    number: Some([102.0, 27.0, 26.0, 11.0]),
    name: [8.0, 43.0, 128.0, 11.0],
    name_max: NAME_MAX,
    buttons: [
        [131.0, 18.0, 20.0, 20.0],
        [151.0, 18.0, 20.0, 20.0],
        [139.0, 40.0, 16.0, 16.0],
        [155.0, 40.0, 16.0, 16.0],
    ],
    pictures: [[208.0, 192.0], [208.0, 128.0]],
    destination: None,
    list: [7.0, 58.0, 130.0, 104.0],
    slider: [140.0, 58.0, 14.0, 102.0],
};

pub static PLATE: Layout = Layout {
    texture: "thermal_rustpansion:gui/plate_teleport",
    number: None,
    name: [28.0, 27.0, 100.0, 11.0],
    name_max: 20,
    buttons: [
        [131.0, 22.0, 20.0, 20.0],
        [151.0, 22.0, 20.0, 20.0],
        [139.0, 54.0, 16.0, 16.0],
        [155.0, 54.0, 16.0, 16.0],
    ],
    pictures: [[176.0, 0.0], [176.0, 60.0]],
    destination: Some([28.0, 57.0, 108.0, 11.0]),
    list: [7.0, 73.0, 130.0, 87.0],
    slider: [140.0, 73.0, 14.0, 87.0],
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Number,
    Name,
}

/// This client's screen: the list, what is typed, and what goes to the server with the next tick.
#[derive(Default)]
struct View {
    list: Vec<(i32, String)>,
    number: String,
    name: String,
    name_max: usize,
    focus: Option<Field>,
    /// The block whose screen has the typed keys.
    at: Option<[i32; 3]>,
    picked: Option<i32>,
    scroll: usize,
    acts: Vec<Act>,
}

static VIEW: Mutex<Option<View>> = Mutex::new(None);

fn view<R>(f: impl FnOnce(&mut View) -> R) -> Option<R> {
    let mut guard = VIEW.lock().ok()?;
    Some(f(guard.get_or_insert_default()))
}

fn told(names: &Names) {
    view(|view| {
        if names.opened {
            *view = View {
                name: names.name.clone(),
                number: match names.channel {
                    -1 => String::new(),
                    channel => channel.to_string(),
                },
                ..View::default()
            };
        }
        let list = names.numbers.iter().copied();
        view.list = list.zip(names.names.iter().cloned()).collect();
    });
}

impl View {
    fn named(&self, channel: Option<i32>) -> Option<&str> {
        let mut list = self.list.iter();
        let found = list.find(|(c, _)| Some(*c) == channel);
        found.map(|(_, name)| name.as_str())
    }

    /// The list without the block's own channel, which a plate cannot go to.
    fn lines(&self, layout: &Layout, own: Option<i32>) -> Vec<&(i32, String)> {
        let list = self.list.iter();
        list.filter(|(c, _)| layout.number.is_some() || Some(*c) != own)
            .collect()
    }

    /// Whether the button can be pressed, as `updateElementInformation` has it.
    fn enabled(&self, layout: &Layout, did: Did, own: Option<i32>, to: Option<i32>) -> bool {
        let number = self.number.parse().ok();
        match (layout.number.is_some(), did) {
            (true, Did::Set) => number.is_some() && number != own,
            (false, Did::Set) => !self.name.trim().is_empty() && own.is_none(),
            (_, Did::Clear) => own.is_some(),
            (true, Did::Add) => {
                let name = self.name.trim();
                number.is_some() && !name.is_empty() && self.named(number) != Some(name)
            }
            (true, Did::Remove) => number.is_some() && self.named(number) == Some(self.name.trim()),
            (false, Did::Add) => to.is_none() && self.named(self.picked).is_some(),
            (false, Did::Remove) => to.is_some(),
        }
    }
}

fn rows(layout: &Layout) -> usize {
    (layout.list[3] / ROW) as usize
}

/// A click on the screen of a block whose own channel is `own` and whose destination is `to`. True if it hit one of
/// this module's parts.
pub fn click(
    host: &dyn ClientHost,
    layout: &Layout,
    at: [f32; 2],
    own: Option<i32>,
    to: Option<i32>,
) -> bool {
    let Some(pos) = host.screen_pos() else {
        return false;
    };
    view(|view| {
        view.at = Some(pos);
        view.name_max = layout.name_max;
        view.focus = if inside(layout.name, at) {
            Some(Field::Name)
        } else if layout.number.is_some_and(|rect| inside(rect, at)) {
            Some(Field::Number)
        } else {
            None
        };
        if view.focus.is_some() {
            return true;
        }
        if let Some(i) = layout.buttons.iter().position(|rect| inside(*rect, at)) {
            if view.enabled(layout, DID[i], own, to) {
                let channel = match layout.number {
                    Some(_) => view.number.parse().ok(),
                    None => view.picked,
                };
                view.acts.push(Act {
                    x: pos[0],
                    y: pos[1],
                    z: pos[2],
                    did: i as u8,
                    channel: channel.unwrap_or(-1),
                    name: view.name.clone(),
                });
            }
            return true;
        }
        let lines = view.lines(layout, own);
        let last = lines.len().saturating_sub(rows(layout));
        if inside(layout.list, at) {
            let row = view.scroll.min(last) + ((at[1] - layout.list[1]) / ROW) as usize;
            if let Some((channel, name)) = lines.get(row).map(|line| (*line).clone()) {
                view.picked = Some(channel);
                if layout.number.is_some() {
                    view.number = channel.to_string();
                    view.name = name;
                }
            }
            return true;
        }
        if inside(layout.slider, at) {
            let part = (at[1] - layout.slider[1]) / layout.slider[3];
            view.scroll = (part * (last + 1) as f32) as usize;
            return true;
        }
        false
    }) == Some(true)
}

/// Runs `f` for the typed key if a text box of the open screen has the focus.
fn typing(host: &dyn ClientHost, f: impl FnOnce(&mut View, Field)) -> bool {
    view(|view| match view.focus {
        Some(focus) if view.at.is_some() && view.at == host.screen_pos() => {
            f(view, focus);
            true
        }
        _ => false,
    }) == Some(true)
}

/// A key: a focused text box takes all but escape, so the inventory key types its letter.
pub fn key(host: &dyn ClientHost, key: &str) -> bool {
    key != "key.keyboard.escape"
        && typing(host, |view, focus| {
            if key == "key.keyboard.backspace" {
                match focus {
                    Field::Number => view.number.pop(),
                    Field::Name => view.name.pop(),
                };
            }
        })
}

/// A character typed into the focused text box: a number takes three digits.
pub fn typed(host: &dyn ClientHost, c: char) -> bool {
    typing(host, |view, focus| match focus {
        Field::Number if c.is_ascii_digit() && view.number.len() < 3 => view.number.push(c),
        Field::Name if !c.is_control() && view.name.chars().count() < view.name_max => {
            view.name.push(c);
        }
        _ => {}
    })
}

/// The wheel over the open screen moves the list a line.
pub fn scrolled(host: &dyn ClientHost, lines: f64) -> bool {
    let ours = view(|view| view.at.is_some() && view.at == host.screen_pos()) == Some(true);
    ours && view(|view| {
        view.scroll = if lines > 0.0 {
            view.scroll.saturating_sub(1)
        } else {
            (view.scroll + 1).min(view.list.len())
        };
    })
    .is_some()
}

/// Sends the presses since the last tick.
pub fn send(host: &mut dyn ClientHost) {
    let acts = view(|view| std::mem::take(&mut view.acts)).unwrap_or_default();
    for act in acts {
        if let Some(senders) = SENDERS.get() {
            let _ = senders.act.send(host, &act);
        }
    }
}

/// `text` cut to `width` pixels: its end while it is typed, else its start.
fn fit(draw: &dyn DrawContext, text: &str, width: f32, end: bool) -> String {
    let mut text = text.to_string();
    while !text.is_empty() && draw.text_width(&text) > width {
        if end {
            text.remove(0);
        } else {
            text.pop();
        }
    }
    text
}

/// Draws the text boxes, the buttons and the list over the screen's sheet.
pub fn draw(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    layout: &Layout,
    origin: [f32; 2],
    own: Option<i32>,
    to: Option<i32>,
) {
    view(|view| {
        if view.at != host.screen_pos() {
            view.focus = None;
            view.at = host.screen_pos();
        }
        let on =
            |rect: [f32; 4], x: f32, y: f32| [origin[0] + rect[0] + x, origin[1] + rect[1] + y];
        let text_box = |draw: &mut dyn DrawContext, rect: [f32; 4], text: &str, focus: bool| {
            let text = if focus {
                format!("{text}_")
            } else {
                text.to_string()
            };
            let text = fit(draw, &text, rect[2] - 4.0, focus);
            draw.text(&text, on(rect, 2.0, 2.0), TYPED, false);
        };
        if let Some(rect) = layout.number {
            text_box(draw, rect, &view.number, view.focus == Some(Field::Number));
        }
        text_box(
            draw,
            layout.name,
            &view.name,
            view.focus == Some(Field::Name),
        );
        if let Some(rect) = layout.destination {
            let shown = to.or(view.picked);
            let number = to.map(|to| to.to_string()).unwrap_or_default();
            text_box(draw, rect, view.named(shown).unwrap_or(&number), false);
        }
        for (i, rect) in layout.buttons.into_iter().enumerate() {
            let [x, y] = layout.pictures[i / 2];
            let [w, h] = [rect[2], rect[3]];
            // The third picture of a column is the button that cannot be pressed.
            let row = if view.enabled(layout, DID[i], own, to) {
                0.0
            } else {
                2.0
            };
            let part = [x + w * (i % 2) as f32, y + h * row, w, h];
            let [x, y] = on(rect, 0.0, 0.0);
            draw.sprite(layout.texture, part, [x, y, w, h], None);
        }
        let lines = view.lines(layout, own);
        let last = lines.len().saturating_sub(rows(layout));
        let scroll = view.scroll.min(last);
        let current = if layout.number.is_some() { own } else { to };
        for (row, (channel, name)) in lines.iter().skip(scroll).take(rows(layout)).enumerate() {
            let y = ROW * row as f32;
            let chosen = Some(*channel) == current;
            if chosen {
                // The original lays its line of the current channel on resonant ender.
                let (sprite, tint) = fluid_sprite("thermal_rustpansion:ender");
                let mut x = 0.0;
                while x < layout.list[2] {
                    let w = (layout.list[2] - x).min(16.0);
                    let [left, top] = on(layout.list, x, y);
                    let tint = tint.map(|rgb| 0xFF00_0000 | rgb);
                    draw.sprite(&sprite, [0.0, 0.0, w, ROW], [left, top, w, ROW], tint);
                    x += w;
                }
            }
            let bright = chosen || Some(*channel) == view.picked;
            let name = fit(draw, name, layout.list[2] - 4.0, false);
            let colour = if bright { CHOSEN } else { LINE };
            draw.text(&name, on(layout.list, 2.0, y + 1.0), colour, false);
        }
        if last > 0 {
            let [x, y] = on(layout.slider, 1.0, 0.0);
            let y = y + (layout.slider[3] - 12.0) * scroll as f32 / last as f32;
            draw.fill([x, y, layout.slider[2] - 2.0, 12.0], 0xFF8B_8B8B);
        }
        view.scroll = scroll;
    });
}
