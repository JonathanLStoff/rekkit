//! The cannon: loading, firing, damage, drops and falling.

use crate::flight::{beside, Kind, Shot};
use crate::{add_scaled, look, unit, Sound, V3};
use rekkit_core::util::XorShift64;

/// Ticks it loads; it is loaded on the tick after them.
pub const LOAD_TICKS: u32 = 100;
/// The damage sum above which it breaks.
pub const BREAKS_ABOVE: u32 = 100;
/// Damage to the cannon of its own shot.
pub const SHOT_DAMAGE: u32 = 2;
/// Damage of a lightning bolt, before [`Cannon::powered`] is set.
pub const LIGHTNING_DAMAGE: u32 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Load {
    #[default]
    Empty,
    /// Ticks left.
    Loading(u32),
    Loaded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drop {
    Cannon,
    IronIngot,
    Flint,
    Log,
    CannonBall,
    Gunpowder,
}

/// To save: `load` and `powered`.
#[derive(Debug, Clone, PartialEq)]
pub struct Cannon {
    pub load: Load,
    /// Shoots the powered ball.
    pub powered: bool,
    pub damage_sum: u32,
    /// Ticks left of the 10 it rocks after a hit, to `rock_side` (1 or -1).
    pub rock_ticks: u32,
    pub rock_side: i32,
    pub fall: Fall,
}

impl Default for Cannon {
    fn default() -> Self {
        Self {
            load: Load::Empty,
            powered: false,
            damage_sum: 0,
            rock_ticks: 0,
            rock_side: 1,
            fall: Fall::default(),
        }
    }
}

impl Cannon {
    /// Starts to load; false when it is not empty, and then nothing may be taken for it.
    pub fn start_loading(&mut self) -> bool {
        let empty = self.load == Load::Empty;
        if empty {
            self.load = Load::Loading(LOAD_TICKS);
        }
        empty
    }

    /// One tick of loading, rocking and mending.
    pub fn tick(&mut self, rng: &mut XorShift64) -> Option<Sound> {
        self.rock_ticks = self.rock_ticks.saturating_sub(1);
        if self.damage_sum > 0 {
            self.damage_sum -= (rng.next_u64() % 2) as u32;
        }
        let Load::Loading(left) = self.load else {
            return None;
        };
        self.load = match left {
            0 => Load::Loaded,
            _ => Load::Loading(left - 1),
        };
        match left {
            80 | 70 | 60 => Some(Sound {
                event: "minecraft:block.piston.contract",
                volume: 0.5,
                pitch: 1.2 / (unit(rng) * 0.8 + 0.6),
            }),
            40 => Some(Sound {
                event: "minecraft:entity.player.breath",
                volume: 0.7,
                pitch: 1.2 / (unit(rng) * 0.2 + 10.0),
            }),
            _ => None,
        }
    }

    /// Shoots for a rider who looks along `yaw` and `pitch`; None when it is not loaded. `foot` is
    /// the bottom of the cannon. The hooks then [`hit`](Self::hit) it with [`SHOT_DAMAGE`].
    pub fn shoot(
        &mut self,
        foot: V3,
        (yaw, pitch): (f64, f64),
        by_player: bool,
        rng: &mut XorShift64,
    ) -> Option<Shot> {
        if self.load != Load::Loaded {
            return None;
        }
        self.load = Load::Empty;
        let ahead = look(yaw, pitch);
        let start = beside([foot[0], foot[1] + 1.4, foot[2]], yaw);
        let throw = if self.powered {
            (4.0, 0.1)
        } else {
            Kind::CannonBall.thrown(1.0)
        };
        let mut ball = Shot::launch(
            Kind::CannonBall,
            by_player,
            add_scaled(start, ahead, 1.2),
            ahead,
            throw,
            rng,
        );
        ball.critical = self.powered;
        Some(ball)
    }

    /// A hit; the drops when it breaks, and then the rider gets off. `riders_shot`: a projectile
    /// shot by its rider, which does nothing; one nobody shot is not.
    pub fn hit(
        &mut self,
        amount: u32,
        fire: bool,
        riders_shot: bool,
        rng: &mut XorShift64,
    ) -> Option<Vec<Drop>> {
        if riders_shot {
            return None;
        }
        self.rock_side = -self.rock_side;
        self.rock_ticks = 10;
        self.damage_sum = self.damage_sum.saturating_add(amount.saturating_mul(5));
        if self.damage_sum <= BREAKS_ABOVE {
            return None;
        }
        let mut drops = if amount < 3 && !fire {
            vec![Drop::Cannon]
        } else {
            let mut parts = vec![Drop::IronIngot; 6];
            parts.extend([Drop::Flint, Drop::Log]);
            parts
        };
        if self.load != Load::Empty {
            drops.extend([Drop::CannonBall, Drop::Gunpowder]);
        }
        // Each is certain up to 10 damage, then 10 in `amount`.
        drops.retain(|_| rng.next_u64() % u64::from(amount.max(1)) < 10);
        Some(drops)
    }

    /// The motion for this tick; `on_ground` is how the last move ended.
    pub fn motion(&mut self, vel: V3, on_ground: bool) -> V3 {
        if on_ground {
            return [vel[0] * 0.1, 0.0, vel[2] * 0.1];
        }
        let down = vel[1] - 0.1;
        self.fall.distance -= down;
        [vel[0] * 0.9, down, vel[2] * 0.9]
    }

    /// Whether a fall at this motion throws the rider off.
    pub fn throws_rider(vel: V3) -> bool {
        vel[1] < -0.1
    }

    /// Damage of a landing on so many whole blocks from [`Fall::moved`].
    pub fn fall_damage(blocks: u32) -> u32 {
        blocks * 2
    }
}

/// The fall distance of the cannon and the dummy. It counts nearly twice, as in the original:
/// their own motion adds each tick's fall and then the move adds it again.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Fall {
    pub distance: f64,
}

impl Fall {
    /// After the move: `dy` is how far it really went. The whole blocks fallen when it landed.
    pub fn moved(&mut self, dy: f64, on_ground: bool) -> Option<u32> {
        if on_ground {
            let blocks = std::mem::take(&mut self.distance).max(0.0) as u32;
            return (blocks > 0).then_some(blocks);
        }
        self.distance -= dy.min(0.0);
        None
    }
}

/// The blocks at the four corners of a cannon or dummy, where it clears a snow layer each tick.
pub fn snow_cells(foot: V3) -> [[i32; 3]; 4] {
    [(-0.4, -0.4), (0.4, -0.4), (-0.4, 0.4), (0.4, 0.4)].map(|(x, z)| {
        // 0.4 up, so that the block it stands in is found from a hair below its floor.
        [foot[0] + x, foot[1] + 0.4, foot[2] + z].map(|axis| axis.floor() as i32)
    })
}
