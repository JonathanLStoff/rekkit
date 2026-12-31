//! The paint mixer's screen. The chosen colour is the screen's alone until the button sends it.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::client::widgets::{EditKey, TextEdit};
use mod_api::*;
use ox::paint::buttons::Button;
use ox::paint::mixer::{Ink, Mixer};
use ox::paint::mixer_screen::{
    ARROW, ARROW_EMPTY, ARROW_FULL, Choice, FIELD, INVENTORY, LEVEL_EMPTY, MIX, PICKER,
    PICKER_SHEET, PREVIEW, Press, SIZE, SLIDER, SLOTS, arrow_width, clicked, ink, level_height,
    scrolled, seen, swatch, swatches,
};
use ox::redstone::bigbutton_screen::slot_frame;

use super::buttons::Buttons;
use super::mixer::{MIXER, read};
use crate::base::panel::Panel;

const SHEET: &str = "openblocks:gui/components";
/// As long as the original's text field lets a text be.
const LONGEST: usize = 32;
/// `GuiTextField`: its frame, its text and its cursor.
const FRAME: u32 = 0xFFA0_A0A0;
const TEXT: u32 = 0xFFE0_E0E0;
const CONTROL: u32 = 2;
const SHIFT: u32 = 1;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(MIXER);
    r.block_entity_part_on_block(block, MixerScreen);
}

/// The screen that is open here.
struct Open {
    menu: MenuRef,
    choice: Choice,
    field: TextEdit,
    /// So many letters of a text too long for the field are left of it.
    hidden: usize,
    /// Once the field was clicked every key is its own, also after a click elsewhere.
    typing: bool,
    /// The mixer's colour it last followed, and how often that had been set.
    followed: (u32, i32),
}

impl Open {
    fn new(menu: MenuRef, mixer: &Mixer) -> Self {
        let mut open = Self {
            menu,
            choice: Choice::of(mixer.colour),
            field: TextEdit::new(LONGEST),
            hidden: 0,
            typing: false,
            followed: (mixer.colour, mixer.told),
        };
        open.write_number();
        open
    }

    fn write_number(&mut self) {
        self.field.set_value(&self.choice.text());
    }

    /// The screen shows a colour the mixer was given.
    fn follow(&mut self, mixer: &Mixer) {
        let now = (mixer.colour, mixer.told);
        if self.followed != now {
            self.followed = now;
            self.choice = Choice::of(mixer.colour);
            self.write_number();
        }
    }
}

static OPEN: Mutex<Option<Open>> = Mutex::new(None);

fn open() -> MutexGuard<'static, Option<Open>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Does something with the open mixer screen; None if there is none.
fn with_open<R>(host: &dyn ClientHost, act: impl FnOnce(&mut Open) -> R) -> Option<R> {
    let menu = host.screen_menu()?;
    let mut open = open();
    open.as_mut().filter(|open| open.menu == menu).map(act)
}

/// The mixer as this client knows it.
fn mixer_at(host: &dyn ClientHost, pos: Option<[i32; 3]>) -> Option<Mixer> {
    let level = host.client_session().client_level()?;
    let data = host.block_entity(level, pos?)?.data(host)?;
    Some(read(&data))
}

fn width(host: &dyn ClientHost, text: &str) -> f32 {
    host.text_width(&Text::literal(text)).unwrap_or(0) as f32
}

struct MixerScreen;

#[mod_api::horizon_part]
impl BlockPart for MixerScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for MixerScreen {
    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: SLOTS.to_vec(),
            inventory_x: INVENTORY[0],
            inventory_y: INVENTORY[1],
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn screen_click(&self, host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let width = |text: &str| width(host, text);
        with_open(host, |open| {
            match open.choice.press(event.at) {
                Press::Mix => return Some(open.choice.colour() as i32),
                Press::Type => {
                    open.typing = true;
                    // Only the left button sets the cursor.
                    if !event.right {
                        let field = &mut open.field;
                        let to = clicked(&field.value, open.hidden, event.at, &width);
                        field.set_cursor(to, false);
                        open.hidden = scrolled(&field.value, open.hidden, to, &width);
                    }
                }
                Press::Picked => open.write_number(),
                Press::Nothing => {}
            }
            None
        })?
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        if let Some(colour) = swatch(event.at) {
            let key = format!("color.minecraft.{}", colour.name());
            event.lines.extend(host.translate(&key));
        }
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let origin = event.origin;
        let mixer = mixer_at(host, event.pos).unwrap_or_default();
        let draw = &mut *event.draw;
        let at = |[x, y, w, h]: [f32; 4]| [origin[0] + x, origin[1] + y, w, h];

        Panel {
            size: SIZE,
            title: "openblocks.gui.paintmixer",
            frames: &[],
            inventory: INVENTORY,
        }
        .draw(host, draw, origin);
        for one in Ink::ALL {
            let (colour, field, _) = ink(one);
            draw.fill(at(field), colour);
        }
        for piece in SLOTS.into_iter().flatten().map(slot_frame) {
            draw.sprite(SHEET, piece.from, at(piece.to), None);
        }
        for (one, level) in Ink::ALL.into_iter().zip(mixer.levels) {
            let (colour, _, [x, y, w, h]) = ink(one);
            let full = level_height(level);
            draw.fill(at([x, y, w, h]), LEVEL_EMPTY);
            draw.fill(at([x, y + h - full, w, full]), colour);
        }
        let [x, y, w, h] = ARROW;
        let full = arrow_width(mixer.progress);
        for (width, [u, v]) in [(w, ARROW_EMPTY), (full, ARROW_FULL)] {
            if width > 0.0 {
                draw.sprite(SHEET, [u, v, width, h], at([x, y, width, h]), None);
            }
        }
        // The original has the word in its code, in no language file.
        let mix: Button = MIX;
        Buttons { host, origin }.text(draw, mix, "Mix");

        let Some(menu) = host.screen_menu() else {
            return;
        };
        let mut open = open();
        let open = match &mut *open {
            Some(open) if open.menu == menu => open,
            other => other.insert(Open::new(menu, &mixer)),
        };
        open.follow(&mixer);
        // The cursor may have gone out of sight since the last picture.
        let cursor = open.field.cursor;
        let shown = seen(&open.field.value, open.hidden, &|text| width(host, text));
        let first = if open.hidden > 0 { open.hidden + 1 } else { 0 };
        if !(first..=open.hidden + shown.chars().count()).contains(&cursor) {
            open.hidden = scrolled(&open.field.value, open.hidden, cursor, &|text| {
                width(host, text)
            });
        }
        draw_choice(draw, &open.choice, at);
        let now = host.clock().map_or(0, |clock| clock.game_time);
        draw_field(draw, open, at(FIELD), now / 6 % 2 == 0);
    }
}

/// The picker, the slider, the field with the colour, and the palette.
fn draw_choice(draw: &mut dyn DrawContext, choice: &Choice, at: impl Fn([f32; 4]) -> [f32; 4]) {
    let [x, y, w, h] = PICKER;
    let [u, v] = PICKER_SHEET;
    draw.sprite(SHEET, [u, v, w, h], at(PICKER), None);
    draw.fill(at(PICKER), (choice.tone as u32) << 24 | 0x00FF_FFFF);
    draw.fill_gradient(at(PICKER), 0, 0xFF00_0000);
    let [across, down] = choice.point.map(|v| v as f32);
    draw.fill(
        at([x + across - 1.0, y + down - 1.0, 2.0, 2.0]),
        0xCCCC_0000,
    );

    let [x, y, w, h] = SLIDER;
    for (from, to) in [
        ([0.0, 70.0, 1.0, h], [x, y, 1.0, h]),
        ([1.0, 70.0, 1.0, h], [x + 1.0, y, w - 2.0, h]),
        ([2.0, 70.0, 1.0, h], [x + w - 1.0, y, 1.0, h]),
        (
            [3.0, 70.0, 9.0, 10.0],
            [choice.handle(), y + 1.0, 9.0, 10.0],
        ),
    ] {
        draw.sprite(SHEET, from, at(to), None);
    }

    draw.fill(at(PREVIEW), 0xFF00_0000 | choice.colour());
    for (colour, place) in swatches() {
        draw.fill(at(place), 0xFF00_0000 | colour.rgb());
    }
}

/// The hex field; `blink` while the cursor is to be seen.
fn draw_field(draw: &mut dyn DrawContext, open: &Open, [x, y, w, h]: [f32; 4], blink: bool) {
    draw.fill([x - 1.0, y - 1.0, w + 2.0, h + 2.0], FRAME);
    draw.fill([x, y, w, h], 0xFF00_0000);
    let field = &open.field;
    let shown = seen(&field.value, open.hidden, &|text| draw.text_width(text));
    let [left, top] = [x + 4.0, y + (h - 8.0) / 2.0];
    draw.text(&shown, [left, top], TEXT, true);
    if !(open.typing && blink) {
        return;
    }
    let before: String = shown
        .chars()
        .take(field.cursor.saturating_sub(open.hidden))
        .collect();
    let cursor = left + draw.text_width(&before);
    let full = field.value.chars().count() >= LONGEST;
    if field.cursor >= field.value.chars().count() && !full {
        // A text with a shadow ends a pixel later.
        let after = if shown.is_empty() { 0.0 } else { 1.0 };
        draw.text("_", [cursor + after, top], TEXT, true);
    } else {
        draw.fill([cursor, top - 1.0, 1.0, 10.0], 0xFFD0_D0D0);
    }
}

/// The mouse was moved with a button down.
pub fn screen_mouse_dragged_pre(host: &dyn ClientHost, event: &ScreenMouseDraggedPreEvent<'_>) {
    let [x, y, ..] = event.screen.rect;
    let [mouse_x, mouse_y] = event.screen.mouse;
    with_open(host, |open| {
        if open
            .choice
            .drag([mouse_x - x, mouse_y - y], event.button == 0)
        {
            open.write_number();
        }
    });
}

pub fn screen_char_typed_pre(host: &dyn ClientHost, event: &ScreenCharTypedPreEvent<'_>) -> Flow {
    let typed = with_open(host, |open| {
        if open.typing {
            open.field.insert_text(&event.c.to_string());
            open.choice.typed(&open.field.value);
        }
        open.typing
    });
    flow(typed)
}

/// The keys that edit go to the field alone. Every other one is the game's too, as in the original:
/// an E closes the screen though something is typed.
pub fn screen_key_pressed_pre(host: &dyn ClientHost, event: &ScreenKeyPressedPreEvent<'_>) -> Flow {
    let key = event.key.trim_start_matches("key.keyboard.");
    let (ctrl, shift) = (event.modifiers & CONTROL != 0, event.modifiers & SHIFT != 0);
    let typed = with_open(host, |open| {
        if !open.typing {
            return false;
        }
        let field = &mut open.field;
        let edit = match key {
            "backspace" => Some(EditKey::Backspace),
            "delete" => Some(EditKey::Delete),
            "left" => Some(EditKey::Left),
            "right" => Some(EditKey::Right),
            "home" => Some(EditKey::Home),
            "end" => Some(EditKey::End),
            "a" if ctrl => Some(EditKey::SelectAll),
            _ => None,
        };
        match key {
            _ if edit.is_some() => {
                edit.map(|edit| field.key(edit, ctrl, shift));
            }
            "c" if ctrl => {
                host.set_clipboard_text(&field.selected_text());
            }
            "x" if ctrl => {
                host.set_clipboard_text(&field.selected_text());
                field.insert_text("");
            }
            "v" if ctrl => field.insert_text(&host.clipboard_text().unwrap_or_default()),
            _ => return false,
        }
        open.choice.typed(&open.field.value);
        true
    });
    flow(typed)
}

fn flow(taken: Option<bool>) -> Flow {
    if taken == Some(true) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}
