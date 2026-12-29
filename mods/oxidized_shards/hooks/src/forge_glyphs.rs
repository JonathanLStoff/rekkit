//! The glyphs around a soul forge: they fly to it from the soul crystals two blocks away, as an
//! enchanting table's do from its bookshelves (`BlockSoulForge.randomDisplayTick`).

use mod_api::*;
use std::sync::OnceLock;

/// How far the ring of columns is from the forge.
const RING: i32 = 2;
/// A column is looked at one time in this many.
const CHANCE: i32 = 10;

struct Keys {
    forge: BlockKey,
    crystal: BlockKey,
    glyph: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

/// Attaches this module's parts.
pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(Keys {
        forge: r.block_key("oxidized_shards:soul_forge"),
        crystal: r.block_key("oxidized_shards:soul_crystal"),
        glyph: r.particle_key("minecraft:enchant"),
    });
}

/// The client picked a block for a random display tick.
pub fn block_animate_tick(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let Some(keys) = KEYS.get() else {
        return;
    };
    if !is(host, event.state, keys.forge) {
        return;
    }
    let Some(level) = host.client_session().client_level() else {
        return;
    };
    let [x, y, z] = event.pos;
    let speeds = {
        let host = &*host;
        let cell = |[dx, dy, dz]: [i32; 3]| {
            let Some(state) = level.block_state(host, [x + dx, y + dy, z + dz]) else {
                return Cell::Other;
            };
            if is(host, state, keys.crystal) {
                Cell::Crystal
            } else if host.block_states().is_air(state) == Some(true) {
                Cell::Air
            } else {
                Cell::Other
            }
        };
        glyphs(event.random, cell)
    };
    let at = [f64::from(x) + 0.5, f64::from(y) + 2.0, f64::from(z) + 0.5];
    let options = ParticleOptions::simple(keys.glyph);
    for speed in speeds {
        host.add_particle(&options, at, speed);
    }
}

/// Whether `state` is one of `block`'s.
fn is(host: &dyn ClientHost, state: BlockState, block: BlockKey) -> bool {
    matches!(
        host.block_states().matches(state, block, &[]),
        Some(Ok(true))
    )
}

/// What the glyphs need to know of a block.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell {
    Crystal,
    Air,
    Other,
}

/// The draws the glyphs make.
trait Dice {
    /// A whole number from 0 up to, not including, `bound`.
    fn below(&mut self, bound: i32) -> i32;
    /// A number from 0 up to, not including, 1.
    fn unit(&mut self) -> f32;
}

impl Dice for LegacyRandom {
    fn below(&mut self, bound: i32) -> i32 {
        // Only a bound under 1 is refused; `bound` itself then reads as a miss.
        self.next_int_bound(bound).unwrap_or(bound)
    }

    fn unit(&mut self) -> f32 {
        self.next_float()
    }
}

/// The columns of the ring, as (dx, dz) from the forge.
fn columns() -> impl Iterator<Item = (i32, i32)> {
    (-RING..=RING)
        .flat_map(|dx| (-RING..=RING).map(move |dz| (dx, dz)))
        .filter(|(dx, dz)| dx.abs() == RING || dz.abs() == RING)
}

/// The block between the forge and a crystal at `offset`, on the crystal's own height.
fn midpoint([dx, dy, dz]: [i32; 3]) -> [i32; 3] {
    [dx / 2, dy, dz / 2]
}

/// The speed of each glyph of one display tick. `cell` tells the block at an offset from the forge.
fn glyphs(dice: &mut impl Dice, cell: impl Fn([i32; 3]) -> Cell) -> Vec<[f64; 3]> {
    let mut speeds = Vec::new();
    for (dx, dz) in columns() {
        if dice.below(CHANCE) != 0 {
            continue;
        }
        for dy in 0..=1 {
            let offset = [dx, dy, dz];
            if cell(offset) != Cell::Crystal {
                continue;
            }
            if cell(midpoint(offset)) != Cell::Air {
                break;
            }
            speeds.push([
                f64::from(dx) + f64::from(dice.unit()) - 0.5,
                f64::from(dy) - f64::from(dice.unit()) - 1.0,
                f64::from(dz) + f64::from(dice.unit()) - 0.5,
            ]);
        }
    }
    speeds
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Looks at the columns whose number is in `looked`, and draws `unit` for every speed.
    struct Fixed {
        looked: Vec<usize>,
        asked: usize,
        unit: f32,
    }

    impl Dice for Fixed {
        fn below(&mut self, bound: i32) -> i32 {
            assert_eq!(bound, 10);
            self.asked += 1;
            i32::from(!self.looked.contains(&(self.asked - 1)))
        }

        fn unit(&mut self) -> f32 {
            self.unit
        }
    }

    fn all(unit: f32) -> Fixed {
        Fixed {
            looked: (0..16).collect(),
            asked: 0,
            unit,
        }
    }

    /// Crystals on the whole ring up to `height`, air within it.
    fn ringed([dx, dy, dz]: [i32; 3], height: i32) -> Cell {
        if dx.abs().max(dz.abs()) == 2 && dy < height {
            Cell::Crystal
        } else {
            Cell::Air
        }
    }

    #[test]
    fn the_ring_has_16_columns_each_rolled_once() {
        let ring: Vec<_> = columns().collect();
        assert_eq!(ring.len(), 16);
        assert!(ring.iter().all(|(x, z)| x.abs().max(z.abs()) == 2));
        let mut dice = all(0.5);
        assert_eq!(glyphs(&mut dice, |at| ringed(at, 1)).len(), 16);
        assert_eq!(dice.asked, 16);
    }

    #[test]
    fn no_midpoint_is_the_forge() {
        for (dx, dz) in columns() {
            for dy in 0..=1 {
                let [x, y, z] = midpoint([dx, dy, dz]);
                assert_eq!(x.abs().max(z.abs()), 1, "{dx} {dz}");
                assert_eq!(y, dy);
            }
        }
        assert_eq!(midpoint([-2, 0, -1]), [-1, 0, 0]);
        assert_eq!(midpoint([1, 1, 2]), [0, 1, 1]);
    }

    #[test]
    fn a_column_not_rolled_gives_nothing() {
        let mut dice = all(0.5);
        dice.looked = vec![0];
        let speeds = glyphs(&mut dice, |at| ringed(at, 2));
        assert_eq!(speeds, [[-2.0, -1.5, -2.0], [-2.0, -0.5, -2.0]]);
    }

    #[test]
    fn a_blocked_lower_cell_ends_the_column() {
        let blocked = |low: Cell, high: Cell| {
            let mut dice = all(0.5);
            dice.looked = vec![0];
            glyphs(&mut dice, |at| match at {
                [-1, 0, -1] => low,
                [-1, 1, -1] => high,
                _ => ringed(at, 2),
            })
        };
        assert!(blocked(Cell::Other, Cell::Air).is_empty());
        assert!(blocked(Cell::Crystal, Cell::Air).is_empty());
        assert_eq!(blocked(Cell::Air, Cell::Other), [[-2.0, -1.5, -2.0]]);
    }

    #[test]
    fn a_crystal_only_above_gives_its_glyph() {
        let mut dice = all(0.5);
        dice.looked = vec![0];
        let speeds = glyphs(&mut dice, |at| match at {
            [-2, 1, -2] => Cell::Crystal,
            // Beside no crystal, a lower block in the way does not matter.
            [-1, 0, -1] => Cell::Other,
            _ => Cell::Air,
        });
        assert_eq!(speeds, [[-2.0, -0.5, -2.0]]);
    }

    #[test]
    fn the_speed_moves_with_the_draws() {
        let mut dice = all(0.0);
        dice.looked = vec![15];
        assert_eq!(glyphs(&mut dice, |at| ringed(at, 1)), [[1.5, -1.0, 1.5]]);
        let mut dice = all(0.75);
        dice.looked = vec![15];
        assert_eq!(glyphs(&mut dice, |at| ringed(at, 1)), [[2.25, -1.75, 2.25]]);
    }

    #[test]
    fn no_crystal_gives_nothing() {
        assert!(glyphs(&mut all(0.5), |_| Cell::Air).is_empty());
    }
}
