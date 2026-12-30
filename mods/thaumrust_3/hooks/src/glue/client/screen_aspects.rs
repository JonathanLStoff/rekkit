//! Glue for the aspects of the item under the cursor, over every container screen.

use mod_api::*;
use tc::client::screen_aspects::{Shown, row, shows, unit};

use super::aspect_icon::AspectIcon;
use crate::glue::config;
use crate::glue::derived_aspects::{Bonus, on_client};

const SHIFT: [&str; 2] = ["key.keyboard.left.shift", "key.keyboard.right.shift"];

/// For `screen_render_post`. Items of every mod and of the game count; only container
/// screens have a stack under the cursor.
pub fn draw(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let shift = SHIFT.iter().any(|key| host.is_key_down(key));
    if !shows(shift, config::current(host.config_files()).display_aspects) {
        return;
    }
    let Some(stack) = host.screen_hovered_stack() else {
        return;
    };
    let aspects = on_client(host, &stack, Bonus::With);
    let unit = unit(host.gui_options().gui_scale);
    paint(event.draw, &row(&aspects, event.screen.mouse, unit), unit);
}

fn paint(draw: &mut dyn DrawContext, icons: &[Shown], unit: i32) {
    let mut draw = Enlarged(draw, unit as f32);
    for icon in icons {
        let picture = AspectIcon {
            amount: icon.amount,
            backing: true,
            ..AspectIcon::new(icon.aspect)
        };
        picture.draw(&mut draw, icon.at.map(|v| v as f32));
    }
}

/// Draws an icon's calls so many times as large, from the window's top left.
struct Enlarged<'a>(&'a mut dyn DrawContext, f32);

impl DrawContext for Enlarged<'_> {
    fn fill(&mut self, rect: [f32; 4], argb: u32) {
        self.0.fill(rect.map(|v| v * self.1), argb);
    }

    fn sprite(&mut self, name: &str, src: [f32; 4], dst: [f32; 4], tint: Option<u32>) -> bool {
        self.0.sprite(name, src, dst.map(|v| v * self.1), tint)
    }

    fn text_scaled(&mut self, text: &str, at: [f32; 2], argb: u32, shadow: bool, scale: f32) {
        let at = at.map(|v| v * self.1);
        self.0.text_scaled(text, at, argb, shadow, scale * self.1);
    }

    fn text_width(&self, text: &str) -> f32 {
        self.0.text_width(text)
    }
}

#[cfg(test)]
mod tests {
    use tc::aspects::aspect::Aspect;

    use super::*;

    #[derive(Default)]
    struct Paper {
        fills: Vec<[f32; 4]>,
        sprites: Vec<[f32; 4]>,
        texts: Vec<(String, [f32; 2], f32)>,
    }

    impl DrawContext for Paper {
        fn fill(&mut self, rect: [f32; 4], _: u32) {
            self.fills.push(rect);
        }
        fn sprite(&mut self, _: &str, _: [f32; 4], dst: [f32; 4], _: Option<u32>) -> bool {
            self.sprites.push(dst);
            true
        }
        fn text_scaled(&mut self, text: &str, at: [f32; 2], _: u32, _: bool, scale: f32) {
            self.texts.push((text.into(), at, scale));
        }
        fn text_width(&self, text: &str) -> f32 {
            text.len() as f32 * 6.0
        }
    }

    fn painted(unit: i32) -> Paper {
        let icon = |aspect, amount, x| Shown {
            aspect,
            amount,
            at: [x, 37],
        };
        let icons = [icon(Aspect::Crystal, 8, 158), icon(Aspect::Weapon, 1, 176)];
        let mut paper = Paper::default();
        paint(&mut paper, &icons, unit);
        paper
    }

    #[test]
    fn each_icon_has_its_dark_square_and_an_amount_above_1() {
        let paper = painted(1);
        let squares = [[157.0, 36.0, 18.0, 18.0], [175.0, 36.0, 18.0, 18.0]];
        assert_eq!(paper.fills, squares);
        let icons = [[158.0, 37.0, 16.0, 16.0], [176.0, 37.0, 16.0, 16.0]];
        assert_eq!(paper.sprites, icons);
        // The number and its four edges, of the first only.
        assert_eq!(paper.texts.len(), 5);
        assert_eq!(paper.texts[4], ("8".into(), [171.5, 49.0], 0.5));
    }

    #[test]
    fn at_gui_scale_1_everything_is_twice_as_large() {
        let paper = painted(2);
        assert_eq!(paper.fills[0], [314.0, 72.0, 36.0, 36.0]);
        assert_eq!(paper.sprites[1], [352.0, 74.0, 32.0, 32.0]);
        assert_eq!(paper.texts[4], ("8".into(), [343.0, 98.0], 1.0));
    }
}
