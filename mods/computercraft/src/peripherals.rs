//! What stands next to computers: the printer's page and the modem's channels.

use crate::computer::{Answer, Data};
use crate::terminal::Terminal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const PAGE_WIDTH: i32 = 25;
pub const PAGE_HEIGHT: i32 = 21;
pub const MAX_PAGES: usize = 16;

pub const MONITOR: [&str; 15] = [
    "write",
    "scroll",
    "setCursorPos",
    "setCursorBlink",
    "getCursorPos",
    "getSize",
    "clear",
    "clearLine",
    "setTextScale",
    "setTextColour",
    "setTextColor",
    "setBackgroundColour",
    "setBackgroundColor",
    "isColour",
    "isColor",
];
pub const DRIVE: [&str; 11] = [
    "isDiskPresent",
    "getDiskLabel",
    "setDiskLabel",
    "hasData",
    "getMountPath",
    "hasAudio",
    "getAudioTitle",
    "playAudio",
    "stopAudio",
    "ejectDisk",
    "getDiskID",
];
pub const PRINTER: [&str; 9] = [
    "write",
    "setCursorPos",
    "getCursorPos",
    "getPageSize",
    "newPage",
    "endPage",
    "getInkLevel",
    "setPageTitle",
    "getPaperLevel",
];
pub const MODEM: [&str; 5] = ["open", "isOpen", "close", "closeAll", "transmit"];
pub const COMPUTER: [&str; 5] = ["turnOn", "shutdown", "reboot", "getID", "isOn"];

/// The text scale (in halves) `setTextScale` asks for.
pub fn text_scale(args: &[Data]) -> Result<i32, String> {
    let n = args.first().and_then(Data::num).ok_or("Expected number")?;
    let halves = (n * 2.0) as i32;
    if (1..=10).contains(&halves) {
        Ok(halves)
    } else {
        Err("Expected number in range 0.5-5".into())
    }
}

/// A printed page: its lines in their colours.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub title: String,
    pub text: Terminal,
}

impl Page {
    /// An empty page written on in the ink's colour. Printing always starts on white.
    pub fn new(ink: u8) -> Self {
        let mut text = Terminal::new(PAGE_WIDTH, PAGE_HEIGHT);
        (text.text, text.back) = (ink, crate::terminal::WHITE);
        text.clear();
        Self {
            title: String::new(),
            text,
        }
    }

    /// The printer's functions that only touch the page in it. None: another function.
    pub fn call(page: Option<&mut Self>, name: &str, args: &[Data]) -> Option<Answer> {
        if ![
            "write",
            "setCursorPos",
            "getCursorPos",
            "getPageSize",
            "setPageTitle",
        ]
        .contains(&name)
        {
            return None;
        }
        let number = |at: usize| args.get(at).and_then(Data::num);
        let place = (number(0), number(1));
        if name == "setCursorPos" && (place.0.is_none() || place.1.is_none()) {
            return Some(Err("Expected number, number".into()));
        }
        let title = args.first().map(|d| d.text().ok_or(d));
        if name == "setPageTitle" && matches!(title, Some(Err(_))) {
            return Some(Err("Expected string".into()));
        }
        let Some(page) = page else {
            return Some(Err("Page not started".into()));
        };
        let text = &mut page.text;
        Some(Ok(match name {
            "write" => {
                let bytes = args.first().map(Data::shown).unwrap_or_default();
                text.write(&bytes);
                text.x = text.x.saturating_add(bytes.len() as i32);
                Vec::new()
            }
            "setCursorPos" => {
                if let (Some(x), Some(y)) = place {
                    (text.x, text.y) = ((x as i32).saturating_sub(1), (y as i32).saturating_sub(1));
                }
                Vec::new()
            }
            "getCursorPos" => vec![
                (f64::from(text.x) + 1.0).into(),
                (f64::from(text.y) + 1.0).into(),
            ],
            "getPageSize" => vec![f64::from(PAGE_WIDTH).into(), f64::from(PAGE_HEIGHT).into()],
            _ => {
                page.title = title.and_then(Result::ok).unwrap_or_default();
                Vec::new()
            }
        }))
    }
}

/// The channels a modem listens to.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Modem {
    pub open: BTreeSet<u16>,
}

/// A message a modem sends.
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub channel: u16,
    pub reply: u16,
    pub payload: Data,
}

fn channel(args: &[Data], at: usize) -> Result<u16, String> {
    let n = args.get(at).and_then(Data::num).ok_or("Expected number")?;
    u16::try_from(n as i64).map_err(|_| "Expected number in range 0-65535".into())
}

impl Modem {
    /// Runs one of the modem's functions: its answer, and what it sends.
    pub fn call(
        &mut self,
        name: &str,
        args: &[Data],
    ) -> Result<(Vec<Data>, Option<Message>), String> {
        let mut answer = Vec::new();
        match name {
            "open" => {
                let channel = channel(args, 0)?;
                if !self.open.contains(&channel) && self.open.len() >= 128 {
                    return Err("Too many open channels".into());
                }
                self.open.insert(channel);
            }
            "isOpen" => answer.push(self.open.contains(&channel(args, 0)?).into()),
            "close" => {
                self.open.remove(&channel(args, 0)?);
            }
            "closeAll" => self.open.clear(),
            _ => {
                let message = Message {
                    channel: channel(args, 0)?,
                    reply: channel(args, 1)?,
                    payload: args.get(2).cloned().unwrap_or_default(),
                };
                return Ok((answer, Some(message)));
            }
        }
        Ok((answer, None))
    }
}

/// How far a modem at height `y` reaches, in blocks (`getTransmitRange`).
pub fn modem_range(y: f64, top: f64, storm: bool) -> f64 {
    let (low, high) = if storm { (16.0, 64.0) } else { (64.0, 384.0) };
    if y > 96.0 && top > 97.0 {
        low + (y - 96.0) * ((high - low) / (top - 1.0 - 96.0))
    } else {
        low
    }
}
