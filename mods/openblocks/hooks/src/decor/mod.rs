//! Group `decor` (OpenBlocks groups.md, Wave 1 row `decor`).

pub mod donation_station;
pub mod donation_station_screen;
pub mod flag;
pub mod sky;
pub mod sky_draw;
pub mod trophy;
pub mod trophy_behaviour_creeper_skeleton;
pub mod trophy_behaviour_drop;
pub mod trophy_behaviour_enderman;
pub mod trophy_behaviour_fire_potions;
pub mod trophy_behaviour_world_placement;
pub mod trophy_draw;
pub mod trophy_drop;

use mod_api::{PlayerRef, SoundSource, Tag};
use rekkit_hooks::game::Game;

/// A place or a speed, as an entity keeps it.
fn doubles(values: [f64; 3]) -> Tag {
    Tag::List(values.map(|v| Tag::Double(v.to_bits())).into())
}

/// A sound at `player` that they do not hear themselves: 1.7.10's `EntityPlayer#playSound` leaves
/// it to their own client, which the trophies never tell.
fn play_to_others(game: &mut Game, player: PlayerRef, sound: &str, at: [f64; 3], pitch: f32) {
    let source = SoundSource::Players;
    let level = game.level;
    level.play_sound_except(game.host, sound, at, source, 1.0, pitch, Some(player));
}
