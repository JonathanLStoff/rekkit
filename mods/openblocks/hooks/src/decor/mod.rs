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

use mod_api::Tag;
use rekkit_hooks::model_box::{ModelBox, Quad};

/// A place or a speed, as an entity keeps it.
fn doubles(values: [f64; 3]) -> Tag {
    Tag::List(values.map(|v| Tag::Double(v.to_bits())).into())
}

/// The sides of a box of a model part with `mirror`: its texture is laid on from the other side in x.
pub fn mirrored(shape: ModelBox) -> [Quad; 6] {
    let [x, y, z] = shape.at;
    let other = ModelBox {
        at: [-x - shape.size[0], y, z],
        ..shape
    };
    other
        .quads()
        .map(|([a, b, c, d], [left, top, right, bottom])| {
            let corners = [d, c, b, a].map(|[x, y, z]| [-x, y, z]);
            (corners, [right, top, left, bottom])
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mirrored_box_stands_where_the_plain_one_does() {
        let shape = ModelBox::new([1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [0.0; 2]);
        let ends = |quads: [Quad; 6]| {
            let mut all: Vec<_> = quads.iter().flat_map(|(corners, _)| *corners).collect();
            all.sort_by(|a, b| a.partial_cmp(b).unwrap());
            all
        };
        assert_eq!(ends(mirrored(shape)), ends(shape.quads()));
    }
}
