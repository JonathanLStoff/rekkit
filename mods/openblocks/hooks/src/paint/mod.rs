//! Group `paint` (OpenBlocks groups.md, Wave 1 row `paint`).

pub mod buttons;
pub mod canvas;
pub mod canvas_draw;
pub mod drawing_table_screen;
pub mod mixer;
pub mod mixer_screen;
pub mod paint_brush;
pub mod paintcan;
pub mod squeegee;
pub mod stencil;

use rekkit_hooks::game::Game;

/// `playSoundAtEntity` on the player of the click.
fn heard(game: &mut Game, sound: &str, volume: f32, pitch: f32) {
    if let Some(feet) = game.feet() {
        game.play_sound(sound, feet, volume, pitch);
    }
}
