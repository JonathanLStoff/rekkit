//! `ExplosionIC2`: rays that lose power to every block on their way.

use std::collections::HashMap;

/// A ray stronger than this leaves nothing of a block to pick up.
const DROP_LIMIT: f64 = 8.0;
/// What a ray does at that power, to the living and to their motion.
const DAMAGE_AT_LIMIT: f64 = 32.0;
const PUSH_AT_LIMIT: f64 = 0.7;
const SECONDARY_RAYS: u32 = 5;
/// What air takes from a ray on each step.
const AIR: f64 = 0.5;

/// What the blast asks of the world. Each block is asked for once.
pub trait Ground {
    /// The blast resistance of the block (as in `Block#getExplosionResistance`), none for air.
    fn resistance(&mut self, pos: [i32; 3]) -> Option<f32>;
    /// The lowest place a ray reaches, and the first above the world.
    fn height(&self) -> (i32, i32);
    /// A random number from 0 to 1.
    fn random(&mut self) -> f64;
}

/// What the blast did to one of the bodies it was given.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Hit {
    pub damage: i32,
    pub push: [f64; 3],
}

#[derive(Debug, Default)]
pub struct Blast {
    /// The blocks that are gone, and whether they leave anything.
    pub broken: Vec<([i32; 3], bool)>,
    /// For each body, in the order they came in.
    pub hits: Vec<Hit>,
}

struct Rays<'a> {
    ground: &'a mut dyn Ground,
    height: (i32, i32),
    center: [f64; 3],
    bodies: &'a [[f64; 3]],
    /// The cube the rays stay in: its lowest corner and its side.
    corner: [i32; 3],
    side: usize,
    /// What each block of it takes from a ray over what air does; not a number until asked for.
    seen: Vec<f32>,
    broken: HashMap<[i32; 3], bool>,
    hits: Vec<Hit>,
}

/// How far a blast of this power can reach.
pub fn reach(power: f32) -> f64 {
    f64::from(power) / 0.4
}

/// `doExplosion`, as far as it works out what happens.
pub fn blast(center: [f64; 3], power: f32, bodies: &[[f64; 3]], ground: &mut dyn Ground) -> Blast {
    if power <= 0.0 {
        return Blast {
            hits: vec![Hit::default(); bodies.len()],
            ..Blast::default()
        };
    }
    let height = ground.height();
    let far = reach(power).ceil() as i32 + 1;
    let side = far as usize * 2 + 1;
    let mut rays = Rays {
        ground,
        height,
        center,
        bodies,
        corner: center.map(|c| c.floor() as i32 - far),
        side,
        seen: vec![f32::NAN; side * side * side],
        broken: HashMap::new(),
        hits: vec![Hit::default(); bodies.len()],
    };
    use std::f64::consts::PI;
    let steps = (PI / (1.0 / reach(power)).atan()).ceil() as u32;
    for i in 0..2 * steps {
        for j in 0..steps {
            let phi = 2.0 * PI / f64::from(steps) * f64::from(i);
            let theta = PI / f64::from(steps) * f64::from(j);
            let hurts = i % 8 == 0 && j % 8 == 0;
            rays.shoot(center, phi, theta, f64::from(power), hurts);
        }
    }
    let mut broken: Vec<_> = rays.broken.into_iter().collect();
    broken.sort_unstable();
    Blast {
        broken,
        hits: rays.hits,
    }
}

impl Rays<'_> {
    /// What the block takes from a ray, nothing for air; none outside of the cube.
    fn solid(&mut self, block: [i32; 3]) -> Option<f64> {
        let mut index = 0;
        for (at, low) in block.into_iter().zip(self.corner) {
            let along = usize::try_from(at - low).ok()?;
            if along >= self.side {
                return None;
            }
            index = index * self.side + along;
        }
        let seen = self.seen.get_mut(index)?;
        if seen.is_nan() {
            let resistance = self.ground.resistance(block);
            *seen = resistance.map_or(0.0, |resistance| (resistance + 4.0) * 0.3);
        }
        Some(f64::from(*seen))
    }

    /// `shootRay`.
    fn shoot(&mut self, from: [f64; 3], phi: f64, theta: f64, mut power: f64, hurts: bool) {
        let way = [
            theta.sin() * phi.cos(),
            theta.cos(),
            theta.sin() * phi.sin(),
        ];
        let mut at = from;
        for step in 0_u32.. {
            let block = at.map(|c| c.floor() as i32);
            if block[1] < self.height.0 || block[1] >= self.height.1 {
                return;
            }
            let Some(solid) = self.solid(block) else {
                return;
            };
            let mut absorbs = AIR + solid;
            // What nothing breaks is passed through.
            let whole = absorbs > 1000.0;
            if whole {
                absorbs = AIR;
            }
            if absorbs > power {
                return;
            }
            if solid > 0.0 && !whole {
                let drops = power <= DROP_LIMIT;
                let before = self.broken.entry(block).or_insert(drops);
                *before &= drops;
            }
            if hurts && (step + 4) % 8 == 0 && power >= 0.25 {
                self.hurt(at, power);
            }
            if absorbs > 10.0 {
                for _ in 0..SECONDARY_RAYS {
                    let phi = self.ground.random() * 2.0 * std::f64::consts::PI;
                    let theta = self.ground.random() * std::f64::consts::PI;
                    self.shoot(at, phi, theta, absorbs * 0.4, false);
                }
            }
            power -= absorbs;
            at = [at[0] + way[0], at[1] + way[1], at[2] + way[2]];
        }
    }

    /// Those within five blocks of a ray. Of all the blows of one moment the hardest counts, as
    /// what is just hurt takes only what goes beyond that; every one of them pushes.
    fn hurt(&mut self, at: [f64; 3], power: f64) {
        let part = power / DROP_LIMIT;
        for (body, hit) in self.bodies.iter().zip(&mut self.hits) {
            let near: f64 = (0..3).map(|i| (body[i] - at[i]).powi(2)).sum();
            if near > 25.0 {
                continue;
            }
            hit.damage = hit.damage.max((DAMAGE_AT_LIMIT * part) as i32);
            let away: [f64; 3] = std::array::from_fn(|i| body[i] - self.center[i]);
            let length = away.iter().map(|c| c * c).sum::<f64>().sqrt();
            if length > 0.0 {
                for (push, along) in hit.push.iter_mut().zip(away) {
                    *push += along / length * PUSH_AT_LIMIT * part;
                }
            }
        }
    }
}
