//! Draws the research completed popup (`GuiResearchPopup`); its rules are in `tc::research_popup`. Client only.

use super::thaumonomicon_map::icon_item;
use crate::glue::smelting_bonus::metal_found;
use mod_api::*;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Instant;
use tc::research::book::lang_key;
use tc::research::entry::{Entry, Icon, Metal};
use tc::research::research_list;
use tc::research_popup::{self as popup, Popups};

/// The game's own box: the original cut the same one out of the game's `/achievement/bg.png`.
const BOX: &str = "minecraft:toast/advancement";
const ICONS: &str = "thaumrust_3:gui/ss_research";

static POPUPS: Mutex<Popups> = Mutex::new(Popups::new());
static START: LazyLock<Instant> = LazyLock::new(Instant::now);

pub fn register(_r: &mut dyn Registrar) {}

fn popups() -> MutexGuard<'static, Popups> {
    POPUPS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Milliseconds of real time: a popup also runs while the game is paused.
fn now_ms() -> u64 {
    START.elapsed().as_millis() as u64
}

/// The server says that this player finished a research. A key that the game does not have is ignored.
pub fn finished(host: &dyn ClientHost, key: &str) {
    let found: Vec<Metal> = Metal::ALL
        .into_iter()
        .filter(|&metal| metal_found(host, metal))
        .collect();
    if let Some(entry) = research_list(&found).get(key) {
        popups().queue(entry, now_ms());
    }
}

/// Column and row at which the Thaumonomicon opens, if a research was finished since the last call.
pub fn take_last_learnt() -> Option<[i32; 2]> {
    popups().take_last_learnt()
}

/// Over everything, open screens too, as in the original.
pub fn gui_render_post(host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
    if host.local_player().is_none() {
        return;
    }
    let frame = popups().frame(now_ms());
    if let Some((entry, y)) = frame {
        draw(host, &mut *event.batch, entry, y as f32);
    }
}

fn draw(host: &dyn ClientHost, draw: &mut dyn DrawContext, entry: &Entry, top: f32) {
    let at = |[x, y]: [f32; 2]| [x, top + y];
    let [width, height] = popup::SIZE;
    let whole = [0.0, 0.0, width, height];
    draw.sprite(BOX, whole, [0.0, top, width, height], None);
    draw.text(popup::TITLE, at(popup::TITLE_AT), popup::TITLE_COLOR, false);

    let name = host
        .translate(&lang_key(entry.key, "name"))
        .unwrap_or_else(|| entry.name().to_owned());
    let (place, scale) = popup::name_place(draw.text_width(&name));
    draw.text_scaled(&name, at(place), popup::NAME_COLOR, false, scale);

    let [x, y] = at(popup::ICON_AT);
    let size = popup::ICON_SIZE;
    match entry.icon {
        Icon::Item(_) => {
            if let Some(stack) = icon_item(host, entry) {
                draw.item_stack(&stack, [x, y], size);
            }
        }
        Icon::Index(index) => {
            draw.sprite(ICONS, popup::icon_part(index), [x, y, size, size], None);
        }
    }
}
