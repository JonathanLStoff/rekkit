//! An aspect's icon, as every screen, HUD and tooltip shows it (`UtilsFX#drawTag`).

use std::sync::atomic::{AtomicU32, Ordering};

use mod_api::*;
use tc::aspects::aspect::Aspect;

const SHEET: &str = "thaumrust_3:gui/hud_particles";
const BACKING: u32 = 0xAA00_0000;
const WHITE: u32 = 0xFFFF_FFFF;
const BLACK: u32 = 0xFF00_0000;
/// The grey form is never more opaque than this.
const GREY_OPACITY: f32 = 0.8;
/// The original draws the icon and its numbers at double size in a half-size frame.
const HALF: f32 = 0.5;

/// Game ticks seen by this client, for the sparkle under a bonus.
static TICKS: AtomicU32 = AtomicU32::new(0);

/// What to show. `AspectIcon::new(aspect)` is the plain coloured icon; set the rest as needed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AspectIcon {
    pub aspect: Aspect,
    /// Written at the bottom right when above 1.
    pub amount: i32,
    /// Written at the top left, over a sparkle, when above 0.
    pub bonus: i32,
    /// A dark square behind it, one pixel wider on each side.
    pub backing: bool,
    /// The grey form, for an aspect that is missing or not reached yet.
    pub grey: bool,
    /// 0 to 1, of the icon alone: the backing and the numbers do not fade.
    pub opacity: f32,
}

impl AspectIcon {
    pub const fn new(aspect: Aspect) -> Self {
        Self {
            aspect,
            amount: 0,
            bonus: 0,
            backing: false,
            grey: false,
            opacity: 1.0,
        }
    }

    /// Draws it 16 GUI pixels square with its top left at `at`.
    pub fn draw(&self, draw: &mut dyn DrawContext, at: [f32; 2]) {
        self.draw_at_tick(draw, at, TICKS.load(Ordering::Relaxed));
    }

    fn draw_at_tick(&self, draw: &mut dyn DrawContext, [x, y]: [f32; 2], tick: u32) {
        if self.backing {
            draw.fill([x - 1.0, y - 1.0, 18.0, 18.0], BACKING);
        }
        draw.sprite(
            &self.sprite(),
            [0.0, 0.0, 32.0, 32.0],
            [x, y, 16.0, 16.0],
            Some(self.tint()),
        );
        if self.amount > 1 {
            let text = self.amount.to_string();
            let left = 33.0 - draw.text_width(&text);
            outlined(draw, &text, [x + left * HALF, y + 12.0]);
        }
        if self.bonus > 0 {
            draw.sprite(
                SHEET,
                sparkle_cell(tick),
                [x - 4.0, y - 4.0, 16.0, 16.0],
                None,
            );
            let text = self.bonus.to_string();
            // The original halves the width in whole pixels.
            let left = 8.0 - (draw.text_width(&text) * HALF).floor();
            outlined(draw, &text, [x + left * HALF, y + 3.0]);
        }
    }

    fn sprite(&self) -> String {
        let folder = if self.grey { "aspects/bare" } else { "aspects" };
        format!("thaumrust_3:gui/{folder}/{}", self.aspect.key())
    }

    fn tint(&self) -> u32 {
        let most = if self.grey { GREY_OPACITY } else { 1.0 };
        let alpha = (self.opacity.clamp(0.0, most) * 255.0).round() as u32;
        alpha << 24 | self.aspect.color()
    }
}

/// The sparkle's cell in the sheet, one a tick. The original counts 16 cells to a row on a sheet
/// of 8, whose texture repeats: each of its two rows plays twice.
fn sparkle_cell(tick: u32) -> [f32; 4] {
    let column = tick % 8;
    let row = 3 + tick % 32 / 16;
    [column as f32 * 32.0, row as f32 * 32.0, 32.0, 32.0]
}

/// White half-size text with a black edge on its four sides.
fn outlined(draw: &mut dyn DrawContext, text: &str, [x, y]: [f32; 2]) {
    for [dx, dy] in [[-HALF, 0.0], [0.0, -HALF], [0.0, HALF], [HALF, 0.0]] {
        draw.text_scaled(text, [x + dx, y + dy], BLACK, false, HALF);
    }
    draw.text_scaled(text, [x, y], WHITE, false, HALF);
}

/// Moves the sparkle on; it stands still while the game is paused.
pub fn client_tick(host: &dyn ClientHost) {
    if !host.is_paused() {
        TICKS.fetch_add(1, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    enum Call {
        Fill([f32; 4], u32),
        Sprite(String, [f32; 4], [f32; 4], Option<u32>),
        Text(String, [f32; 2], u32, bool, f32),
    }

    /// Writes down what is drawn; a character is 6 wide, as the font's digits are.
    #[derive(Default)]
    struct Paper(Vec<Call>);

    impl DrawContext for Paper {
        fn fill(&mut self, rect: [f32; 4], argb: u32) {
            self.0.push(Call::Fill(rect, argb));
        }
        fn sprite(&mut self, name: &str, src: [f32; 4], dst: [f32; 4], tint: Option<u32>) -> bool {
            self.0.push(Call::Sprite(name.into(), src, dst, tint));
            true
        }
        fn text_scaled(&mut self, text: &str, at: [f32; 2], argb: u32, shadow: bool, scale: f32) {
            self.0
                .push(Call::Text(text.into(), at, argb, shadow, scale));
        }
        fn text_width(&self, text: &str) -> f32 {
            text.len() as f32 * 6.0
        }
    }

    fn drawn(icon: AspectIcon, tick: u32) -> Vec<Call> {
        let mut paper = Paper::default();
        icon.draw_at_tick(&mut paper, [100.0, 50.0], tick);
        paper.0
    }

    fn icon_call(name: &str, tint: u32) -> Call {
        Call::Sprite(
            format!("thaumrust_3:gui/{name}"),
            [0.0, 0.0, 32.0, 32.0],
            [100.0, 50.0, 16.0, 16.0],
            Some(tint),
        )
    }

    #[test]
    fn a_plain_icon_is_one_tinted_sprite() {
        let mut icon = AspectIcon::new(Aspect::Fire);
        icon.amount = 1;
        let tint = 0xFF00_0000 | Aspect::Fire.color();
        assert_eq!(drawn(icon, 0), [icon_call("aspects/fire", tint)]);
    }

    #[test]
    fn grey_uses_its_own_sheet_and_is_at_most_four_fifths_opaque() {
        let mut icon = AspectIcon::new(Aspect::Fire);
        icon.grey = true;
        let color = Aspect::Fire.color();
        assert_eq!(
            drawn(icon, 0),
            [icon_call("aspects/bare/fire", 204 << 24 | color)]
        );
        icon.opacity = 0.2;
        assert_eq!(
            drawn(icon, 0),
            [icon_call("aspects/bare/fire", 51 << 24 | color)]
        );
    }

    #[test]
    fn backing_amount_and_bonus_lie_where_the_original_has_them() {
        let icon = AspectIcon {
            amount: 12,
            bonus: 3,
            backing: true,
            ..AspectIcon::new(Aspect::Magic)
        };
        let calls = drawn(icon, 17);
        assert_eq!(calls.len(), 13);
        assert_eq!(calls[0], Call::Fill([99.0, 49.0, 18.0, 18.0], 0xAA00_0000));
        // (33 - 12) / 2 across, (33 - 9) / 2 down.
        let text = |text: &str, at, color| Call::Text(text.into(), at, color, false, 0.5);
        assert_eq!(calls[2], text("12", [110.0, 62.0], BLACK));
        assert_eq!(calls[6], text("12", [110.5, 62.0], WHITE));
        assert_eq!(
            calls[7],
            Call::Sprite(
                SHEET.into(),
                [32.0, 128.0, 32.0, 32.0],
                [96.0, 46.0, 16.0, 16.0],
                None
            )
        );
        // (8 - 3) / 2 across, (15 - 9) / 2 down.
        assert_eq!(calls[12], text("3", [102.5, 53.0], WHITE));
    }

    #[test]
    fn the_sparkle_stays_on_the_sheet_and_repeats_after_32_ticks() {
        for tick in 0..64 {
            let [x, y, w, h] = sparkle_cell(tick);
            assert!(x + w <= 256.0 && (96.0..=128.0).contains(&y) && h == 32.0);
            assert_eq!(sparkle_cell(tick), sparkle_cell(tick + 32));
        }
        assert_eq!(sparkle_cell(15), [224.0, 96.0, 32.0, 32.0]);
        assert_eq!(sparkle_cell(16), [0.0, 128.0, 32.0, 32.0]);
    }

    #[test]
    fn every_aspect_has_both_pictures() {
        let textures = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../content/assets/thaumrust_3/textures/gui"
        );
        for &aspect in Aspect::ALL {
            for grey in [false, true] {
                let mut icon = AspectIcon::new(aspect);
                icon.grey = grey;
                let sprite = icon.sprite();
                let path = sprite.trim_start_matches("thaumrust_3:gui/");
                let file = format!("{textures}/{path}.png");
                assert!(std::path::Path::new(&file).exists(), "{file}");
            }
        }
    }
}
