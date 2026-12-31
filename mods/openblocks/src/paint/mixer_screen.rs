//! The paint mixer's screen (`GuiPaintMixer`, `ContainerPaintMixer`) and how a colour is picked in it
//! (`GuiComponentColorPicker`, `GuiComponentSlider`, `GuiComponentPalettePicker`).

use super::buttons::Button;
use super::colours::Colour;
use super::layers::WHITE;
use super::mixer::{Ink, MOST_INK, TICKS};

pub const SIZE: [f32; 2] = [176.0, 200.0];
/// By slot; the one that takes nothing is not shown.
pub const SLOTS: [Option<[f32; 2]>; 6] = [
    Some([133.0, 22.0]),
    None,
    Some([123.0, 76.0]),
    Some([143.0, 76.0]),
    Some([123.0, 96.0]),
    Some([143.0, 96.0]),
];
pub const INVENTORY: [f32; 2] = [8.0, 120.0];

pub const MIX: Button = Button([125.0, 57.0, 30.0, 13.0]);
/// The colours in all their brightness, 100 by 50 on the sheet and the screen.
pub const PICKER: [f32; 4] = [10.0, 20.0, 100.0, 50.0];
pub const PICKER_SHEET: [f32; 2] = [156.0, 206.0];
pub const SLIDER: [f32; 4] = [10.0, 75.0, 100.0, 12.0];
pub const PREVIEW: [f32; 4] = [10.0, 90.0, 45.0, 10.0];
pub const FIELD: [f32; 4] = [65.0, 90.0, 44.0, 10.0];
/// Two columns of eight, each colour 5 by 5.
pub const PALETTE: [f32; 4] = [112.0, 25.0, 10.0, 40.0];
const CELL: f32 = 5.0;

/// The arrow of the progress: where it is, empty and full on the sheet.
pub const ARROW: [f32; 4] = [125.0, 43.0, 29.0, 12.0];
pub const ARROW_EMPTY: [f32; 2] = [0.0, 38.0];
pub const ARROW_FULL: [f32; 2] = [0.0, 50.0];
pub const LEVEL_EMPTY: u32 = 0xFF88_8888;

/// The colour of an ink on the screen, its field and the gauge of its level.
pub fn ink(ink: Ink) -> (u32, [f32; 4], [f32; 4]) {
    let (colour, [x, y], gauge) = match ink {
        Ink::Cyan => (0xFF4B_9FC1, [121.0, 74.0], 118.0),
        Ink::Magenta => (0xFFDB_7AD5, [141.0, 74.0], 162.0),
        Ink::Yellow => (0xFFE7_E72A, [121.0, 94.0], 118.0),
        Ink::Black => (0xFF00_0000, [141.0, 94.0], 162.0),
    };
    (colour, [x, y, 20.0, 20.0], [gauge, y + 6.0, 2.0, 14.0])
}

/// How many of a gauge's pixels are full.
pub fn level_height(level: f32) -> f32 {
    (level.clamp(0.0, MOST_INK) / MOST_INK * 14.0).trunc()
}

/// How much of the arrow is full.
pub fn arrow_width(progress: i32) -> f32 {
    (progress.clamp(0, TICKS) as f32 * ARROW[2] / TICKS as f32 + 0.5).floor()
}

fn within([left, top, w, h]: [f32; 4], [x, y]: [f32; 2]) -> Option<[f32; 2]> {
    let inside = (left..left + w).contains(&x) && (top..top + h).contains(&y);
    inside.then_some([x - left, y - top])
}

/// The palette's colour at `at`.
pub fn swatch(at: [f32; 2]) -> Option<Colour> {
    let [x, y] = within(PALETTE, at)?;
    let index = (y / CELL) as usize * 2 + (x / CELL) as usize;
    Colour::all().nth(index)
}

/// Where the palette shows its colours.
pub fn swatches() -> impl Iterator<Item = (Colour, [f32; 4])> {
    Colour::all().zip(0u8..).map(|(colour, index)| {
        let x = PALETTE[0] + f32::from(index % 2) * CELL;
        let y = PALETTE[1] + f32::from(index / 2) * CELL;
        (colour, [x, y, CELL, CELL])
    })
}

/// How much of a text the field has room for, and where the text begins in it.
const ROOM: f32 = FIELD[2] - 8.0;
const TEXT_LEFT: f32 = 4.0;

/// How many of these letters fit into `room`.
fn fitting(letters: impl Iterator<Item = char>, room: f32, width: &dyn Fn(&str) -> f32) -> usize {
    let mut text = String::new();
    letters
        .take_while(|&letter| {
            text.push(letter);
            width(&text) <= room
        })
        .count()
}

/// The part of the field's text that is seen when its first `hidden` letters are not.
pub fn seen(text: &str, hidden: usize, width: &dyn Fn(&str) -> f32) -> String {
    let letters = || text.chars().skip(hidden);
    let count = fitting(letters(), ROOM, width);
    letters().take(count).collect()
}

/// Before which letter a click at `at` puts the cursor (`GuiTextField#mouseClicked`).
pub fn clicked(text: &str, hidden: usize, at: [f32; 2], width: &dyn Fn(&str) -> f32) -> usize {
    let room = at[0].floor() - FIELD[0] - TEXT_LEFT;
    hidden + fitting(seen(text, hidden, width).chars(), room, width)
}

/// How many letters are hidden once the cursor is at `cursor` (`GuiTextField#setSelectionPos`).
pub fn scrolled(text: &str, hidden: usize, cursor: usize, width: &dyn Fn(&str) -> f32) -> usize {
    let long = text.chars().count();
    let mut hidden = hidden.min(long);
    let last = hidden + seen(text, hidden, width).chars().count();
    if cursor == hidden {
        let letters: Vec<_> = text.chars().rev().collect();
        hidden = hidden.saturating_sub(fitting(letters.into_iter(), ROOM, width));
    }
    if cursor > last {
        hidden += cursor - last;
    }
    hidden.min(cursor)
}

/// What a press does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Mix,
    /// The hex field has the keyboard from now on.
    Type,
    /// A colour was picked: the number in the hex field is another.
    Picked,
    Nothing,
}

/// The chosen colour, as every part of the screen shows it and the button sends it: in the original
/// the slider changes only what is shown, not what is sent.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    /// The colour that was picked, typed or given, and the tone it had: the slider back there gives
    /// it again, which the rounded point would not.
    first: (u32, i32),
    /// The point in the picker: hue to the right, darkness down.
    pub point: [i32; 2],
    /// How pale the colour is, 0 to 255. The slider stands there too.
    pub tone: i32,
}

impl Choice {
    pub fn of(colour: u32) -> Self {
        let colour = colour & WHITE;
        // `setFromColor`.
        let [hue, pure, bright] = hsb(colour);
        let tone = 255 - (pure * 255.0) as i32;
        Self {
            first: (colour, tone),
            point: [(hue * 100.0) as i32, ((1.0 - bright) * 50.0) as i32],
            tone,
        }
    }

    /// The colour the screen shows and the button sends.
    pub fn colour(&self) -> u32 {
        let (first, tone) = self.first;
        if self.tone == tone {
            first
        } else {
            self.at_point()
        }
    }

    /// The number in the hex field after anything but typing.
    pub fn text(&self) -> String {
        format!("{:06X}", self.colour())
    }

    /// The hex field holds this now. What is no number changes nothing.
    pub fn typed(&mut self, text: &str) {
        if let Ok(colour) = i32::from_str_radix(text, 16) {
            *self = Self::of(colour as u32);
        }
    }

    pub fn press(&mut self, at: [f32; 2]) -> Press {
        if MIX.holds(at) {
            Press::Mix
        } else if within(FIELD, at).is_some() {
            Press::Type
        } else if let Some(colour) = swatch(at) {
            *self = Self::of(colour.rgb());
            Press::Picked
        } else if self.pick(at) {
            Press::Picked
        } else {
            Press::Nothing
        }
    }

    /// The mouse moved to `at` with a button down; `left` for the left one. True if a colour was
    /// picked.
    pub fn drag(&mut self, at: [f32; 2], left: bool) -> bool {
        let Some([x, _]) = within(SLIDER, at) else {
            return self.pick(at);
        };
        let off = x.floor() - 4.0;
        if !left || off < 0.0 {
            return false;
        }
        let to = (off / step()).floor().min(255.0) as i32;
        // Several tones share a pixel of the slider; on the first one's pixel it is the first.
        let first = self.first.1;
        let to = if handle(to) == handle(first) {
            first
        } else {
            to
        };
        if to == self.tone {
            return false;
        }
        self.tone = to;
        true
    }

    fn pick(&mut self, at: [f32; 2]) -> bool {
        let [left, top, w, h] = PICKER;
        // Its last row is the one below the colours.
        let Some([x, y]) = within([left, top, w, h + 1.0], at) else {
            return false;
        };
        self.point = [x as i32, y as i32];
        self.first = (self.at_point(), self.tone);
        true
    }

    /// `GuiComponentColorPicker.getColor`.
    fn at_point(&self) -> u32 {
        let [x, y] = self.point.map(|v| v as f32);
        rgb(x * 0.01, 1.0 - self.tone as f32 / 255.0, 1.0 - y * 0.02)
    }

    /// Where the slider's handle stands.
    pub fn handle(&self) -> f32 {
        handle(self.tone)
    }
}

fn handle(tone: i32) -> f32 {
    (SLIDER[0] + 1.0 + step() * (tone + 1) as f32).floor()
}

/// How far the slider's handle moves for one of its 256 values.
fn step() -> f32 {
    (SLIDER[2] - 10.0) / 256.0
}

/// `Color.RGBtoHSB`.
fn hsb(colour: u32) -> [f32; 3] {
    let part = |shift: u32| ((colour >> shift) & 255) as f32;
    let [r, g, b] = [part(16), part(8), part(0)];
    let (most, least) = (r.max(g).max(b), r.min(g).min(b));
    let bright = most / 255.0;
    if most <= least {
        return [0.0, 0.0, bright];
    }
    let [far_r, far_g, far_b] = [r, g, b].map(|part| (most - part) / (most - least));
    let sixth = if r >= most {
        far_b - far_g
    } else if g >= most {
        2.0 + far_r - far_b
    } else {
        4.0 + far_g - far_r
    };
    let hue = sixth / 6.0;
    let hue = if hue < 0.0 { hue + 1.0 } else { hue };
    [hue, (most - least) / most, bright]
}

/// `Color.HSBtoRGB`.
fn rgb(hue: f32, pure: f32, bright: f32) -> u32 {
    let part = |v: f32| (v * 255.0 + 0.5) as u32;
    let around = (hue - hue.floor()) * 6.0;
    let rest = around - around.floor();
    let low = bright * (1.0 - pure);
    let falling = bright * (1.0 - pure * rest);
    let rising = bright * (1.0 - pure * (1.0 - rest));
    let [r, g, b] = match around as u8 {
        0 => [bright, rising, low],
        1 => [falling, bright, low],
        2 => [low, bright, rising],
        3 => [low, falling, bright],
        4 => [rising, low, bright],
        _ => [bright, low, falling],
    };
    part(r) << 16 | part(g) << 8 | part(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_follows_a_colour_from_the_palette() {
        let mut choice = Choice::of(0xFF_0000);
        assert_eq!((choice.point, choice.tone), ([0, 0], 0));
        assert_eq!(choice.press([118.0, 26.0]), Press::Picked);
        assert_eq!(choice.colour(), 11_743_532);
        assert_eq!(choice.text(), "B3312C");
        assert_eq!(choice, Choice::of(11_743_532));
    }

    #[test]
    fn the_picker_gives_hue_and_darkness() {
        let mut choice = Choice::of(0xFF_0000);
        assert_eq!(choice.press([60.0, 20.0]), Press::Picked);
        assert_eq!(choice.colour(), 0x00_FFFF);
        assert!(choice.drag([60.0, 45.0], true));
        assert_eq!(choice.colour(), 0x00_8080);
        // The row under the colours is black.
        assert_eq!(choice.press([10.0, 70.0]), Press::Picked);
        assert_eq!(choice.colour(), 0);
        assert_eq!(choice.press([10.0, 71.0]), Press::Nothing);
    }

    /// What the button sends; it is what the number shows.
    fn sent(choice: &mut Choice) -> u32 {
        assert_eq!(choice.press([140.0, 63.0]), Press::Mix);
        assert_eq!(choice.text(), format!("{:06X}", choice.colour()));
        choice.colour()
    }

    #[test]
    fn the_button_sends_what_the_slider_shows() {
        let mut choice = Choice::of(0xFF_0000);
        assert!(!choice.drag([13.0, 80.0], true));
        assert!(!choice.drag([60.0, 80.0], false));
        assert_eq!(sent(&mut choice), 0xFF_0000);
        assert!(choice.drag([59.0, 80.0], true));
        assert_eq!((choice.tone, choice.text().as_str()), (128, "FF8080"));
        assert_eq!(sent(&mut choice), 0xFF_8080);
        assert!(choice.drag([109.0, 80.0], true));
        assert_eq!((choice.tone, sent(&mut choice)), (255, 0xFF_FFFF));
        assert_eq!(choice.press([60.0, 80.0]), Press::Nothing);
    }

    #[test]
    fn the_slider_pales_a_colour_from_the_picker() {
        let mut choice = Choice::of(0xFF_0000);
        assert_eq!(choice.press([60.0, 20.0]), Press::Picked);
        assert!(choice.drag([59.0, 80.0], true));
        assert_eq!(sent(&mut choice), 0x80_FFFF);
        // The picker keeps the slider's tone.
        assert_eq!(choice.press([10.0, 20.0]), Press::Picked);
        assert_eq!(sent(&mut choice), 0xFF_8080);
    }

    #[test]
    fn the_slider_changes_a_colour_from_the_palette() {
        let mut choice = Choice::of(0xFF_0000);
        assert_eq!(choice.press([118.0, 26.0]), Press::Picked);
        assert!(choice.drag([109.0, 80.0], true));
        assert_eq!(sent(&mut choice), 0xB8_B8B8);
    }

    #[test]
    fn a_number_typed_after_the_slider_wins() {
        let mut choice = Choice::of(0xFF_0000);
        assert!(choice.drag([59.0, 80.0], true));
        choice.typed("123456");
        assert_eq!(sent(&mut choice), 0x12_3456);
    }

    #[test]
    fn the_slider_back_at_its_first_place_gives_the_first_colour() {
        let palette = Colour::all().map(Colour::rgb);
        for colour in palette.chain([0x12_3456, 0xFF_0000, 0xFF_FFFF, 0, 0xFE_FDFC]) {
            let mut choice = Choice::of(colour);
            let first = choice.clone();
            // The mouse holds the handle by its middle.
            let back = [first.handle() + 3.0, 80.0];
            assert!(!choice.drag(back, true));
            for away in [20.0, 60.0, 109.0] {
                choice.drag([away, 80.0], true);
                choice.drag(back, true);
                assert_eq!(choice, first);
                assert_eq!(sent(&mut choice), colour);
            }
        }
    }

    #[test]
    fn typing_takes_hex_numbers_only() {
        let mut choice = Choice::of(0);
        choice.typed("00FF00");
        assert_eq!(choice.colour(), 0x00_FF00);
        for text in ["", "xyz", "FFFFFFFF"] {
            choice.typed(text);
            assert_eq!(choice.colour(), 0x00_FF00);
        }
    }

    #[test]
    fn the_button_and_the_field_are_no_colours() {
        let mut choice = Choice::of(5);
        assert_eq!(choice.press([140.0, 63.0]), Press::Mix);
        assert_eq!(choice.press([70.0, 95.0]), Press::Type);
        assert_eq!(choice.colour(), 5);
    }

    #[test]
    fn colours_come_back_from_their_hue() {
        for colour in [0xFF_0000, 0x00_FF00, 0x00_00FF, 0xFF_FFFF, 0, 0x12_3456] {
            let [hue, pure, bright] = hsb(colour);
            assert_eq!(rgb(hue, pure, bright), colour);
        }
    }

    #[test]
    fn gauges_are_empty_half_and_full() {
        assert_eq!([0.0, 1.0, 2.0].map(level_height), [0.0, 7.0, 14.0]);
        assert_eq!([0, 150, 300].map(arrow_width), [0.0, 15.0, 29.0]);
    }

    #[test]
    fn the_palette_has_two_columns() {
        let last = swatches().last().map(|(_, at)| at);
        assert_eq!(last, Some([117.0, 60.0, 5.0, 5.0]));
        assert_eq!(swatch([121.9, 64.9]).map(Colour::dye_number), Some(15));
        assert!(swatch([122.0, 30.0]).is_none());
    }

    /// Every letter 6 wide: six are seen.
    fn six(text: &str) -> f32 {
        text.chars().count() as f32 * 6.0
    }

    #[test]
    fn a_click_puts_the_cursor_before_the_letter_it_is_on() {
        let at = |x: f32| clicked("ABCDEF", 0, [x, 95.0], &six);
        assert_eq!(
            [65.0, 69.0, 74.9, 75.0, 86.0, 108.0].map(at),
            [0, 0, 0, 1, 2, 6]
        );
        assert_eq!(clicked("ABCDEFGH", 2, [75.0, 95.0], &six), 3);
        assert_eq!(clicked("AB", 0, [108.0, 95.0], &six), 2);
        assert_eq!(clicked("", 0, [80.0, 95.0], &six), 0);
    }

    #[test]
    fn a_long_text_goes_along_with_the_cursor() {
        let text = "0123456789";
        assert_eq!(seen(text, 4, &six), "456789");
        assert_eq!(scrolled(text, 0, 10, &six), 4);
        assert_eq!(scrolled(text, 4, 7, &six), 4);
        // At the first letter seen, the field shows the ones before it.
        assert_eq!(scrolled(text, 4, 4, &six), 0);
        assert_eq!(scrolled(text, 4, 0, &six), 0);
        assert_eq!(scrolled("01", 4, 2, &six), 0);
    }
}
