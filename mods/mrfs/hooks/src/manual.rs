use mod_api::*;
use mrfs::ID;
use rekkit_hooks::page::Page;
use std::sync::{Mutex, MutexGuard, PoisonError};

const ITEM: &str = "manual";
const TEXTURE: &str = "mrfs:gui/manual";
const SIZE: [f32; 2] = [256.0, 216.0];
const LABEL: u32 = 0x40_4040;
const NEXT: [f32; 4] = [218.0, 188.0, 22.0, 16.0];
const PREVIOUS: [f32; 4] = [18.0, 188.0, 22.0, 16.0];
const PAGES: [(&str, &[&str]); 6] = [
    (
        "Overview",
        &[
            "MFFS is a force field system for",
            "protecting and sealing an area.",
            "",
            "Projector: builds the field.",
            "Capacitor: stores Force Energy (FE).",
            "Extractor: makes FE from forcicium",
            "or MJ. Converter: FE to EU, MJ, UE.",
            "Control system: reads a remote",
            "machine. Defence station: guards.",
        ],
    ),
    (
        "Forcicium and energy",
        &[
            "Forcicium is the fuel of the mod.",
            "An extractor turns forcicium or MJ",
            "into FE. A forcicium cell holds up",
            "to 1000 units of forcicium.",
            "FE is stored in capacitors and drawn",
            "by the projector while it runs.",
            "Energy bars show what is left.",
            "The multitool holds FE for tools.",
        ],
    ),
    (
        "Projector and modules",
        &[
            "The projector builds its field from",
            "the shape modules in its slots: wall,",
            "cube, sphere, tube and more. Distance",
            "and strength modulators set the reach",
            "and the power per block. Focus",
            "matrices shape the field edge. A",
            "camouflage block gives a texture.",
            "Turn it off to take the field down.",
        ],
    ),
    (
        "Options",
        &[
            "Options go in the projector's option",
            "slots: camouflage, cutter, zapper,",
            "field fusion, jammer, dome, sub-water,",
            "moob ex and defence station.",
            "",
            "Options change how the field works.",
            "The cutter breaks only ordinary blocks",
            "and never loses their drops.",
            "Options change only while it is off.",
        ],
    ),
    (
        "Security",
        &[
            "A security station holds the owner",
            "and the rights of each player.",
            "Personal ID cards and access cards",
            "give a player rights. A card copy",
            "can be made at the station.",
            "The projector and the field only",
            "let in players with the right.",
            "Secure storage sits behind security.",
        ],
    ),
    (
        "Defence",
        &[
            "An area defence station warns, expels,",
            "confiscates or kills, by its mode.",
            "Modes: inform, expel, search, kill any,",
            "kill hostile, kill friendly.",
            "Kills cost 10000 FE; a seized stack",
            "costs 1000 FE. Tamed animals and",
            "spectators are never struck.",
            "Settings change only while it is off.",
        ],
    ),
];

static PAGE: Mutex<usize> = Mutex::new(0);

fn page() -> MutexGuard<'static, usize> {
    PAGE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn origin(rect: [f32; 4]) -> [f32; 2] {
    [
        rect[0] + (rect[2] - SIZE[0]) / 2.0,
        rect[1] + (rect[3] - SIZE[1]) / 2.0,
    ]
}

fn over([left, top, width, height]: [f32; 4], [x, y]: [f32; 2]) -> bool {
    (left..left + width).contains(&x) && (top..top + height).contains(&y)
}

struct Use;

#[mod_api::horizon_part]
impl ItemPart for Use {
    fn use_item(&self, host: HostSide, _: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Client(host) = host else {
            return None;
        };
        *page() = 0;
        host.mod_screen_open(ID)
            .then_some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(&format!("{ID}:{ITEM}"));
    r.item_part(item, Use);
}

pub fn press(host: &dyn ClientHost, at: [f32; 2], rect: [f32; 4], button: i32) -> bool {
    if button != 0 || host.mod_screen() != Some(ID) {
        return false;
    }
    let [x, y] = origin(rect);
    let local = [at[0] - x, at[1] - y];
    let mut current = page();
    if over(NEXT, local) {
        *current = (*current + 1) % PAGES.len();
    } else if over(PREVIOUS, local) {
        *current = (*current + PAGES.len() - 1) % PAGES.len();
    } else {
        return false;
    }
    true
}

pub fn draw(host: &dyn ClientHost, draw: &mut dyn DrawContext, rect: [f32; 4]) {
    if host.mod_screen() != Some(ID) {
        return;
    }
    let at = *page();
    let (title, lines) = PAGES[at];
    let mut sheet = Page::new(draw, origin(rect), TEXTURE, SIZE);
    sheet.title(title, SIZE[0], 8.0);
    for (row, line) in lines.iter().enumerate() {
        sheet.text(line, [12.0, 38.0 + 12.0 * row as f32], LABEL);
    }
    sheet.text(
        &format!("{} / {}", at + 1, PAGES.len()),
        [112.0, 192.0],
        LABEL,
    );
    sheet.button(NEXT, "Next");
    sheet.button(PREVIOUS, "Back");
}
