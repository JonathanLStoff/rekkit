//! The experience orb that does not fly to players (`EntityXPOrbNoFly`): how it moves, what ends
//! it, who takes it and how it looks.

/// Its width and height.
pub const SIZE: f64 = 0.5;

const GRAVITY: f64 = 0.03;
const DRAG: f64 = 0.98;
/// What lava gives it upwards, and at most to each side.
const LAVA_PUSH: f64 = 0.2;
const BOUNCE: f64 = -0.9;
/// `World.handleMaterialAcceleration`: a current's push.
const CURRENT: f64 = 0.014;

const LIFE: i16 = 6000;
const HEALTH: i16 = 5;
const LAVA_DAMAGE: i16 = 4;
/// It burns for 15 seconds after lava, for 8 after fire.
const LAVA_FIRE: i16 = 300;
const FIRE_FIRE: i16 = 160;

/// What is saved of an orb, under the original's names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Orb {
    /// The points it is worth.
    pub value: i16,
    pub age: i16,
    pub health: i16,
    /// The ticks it still burns.
    pub fire: i16,
}

impl Default for Orb {
    fn default() -> Self {
        Self::worth(0)
    }
}

/// What the orb's middle is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surrounding {
    Air,
    Water,
    Lava,
    Fire,
}

impl Surrounding {
    pub fn of(block: &str) -> Self {
        match block {
            "minecraft:water" | "minecraft:bubble_column" => Self::Water,
            "minecraft:lava" => Self::Lava,
            "minecraft:fire" | "minecraft:soul_fire" => Self::Fire,
            _ => Self::Air,
        }
    }
}

impl Orb {
    pub fn worth(value: i16) -> Self {
        Self {
            value,
            age: 0,
            health: HEALTH,
            fire: 0,
        }
    }

    /// One more tick of its life. False when it is over: burnt, or too old.
    pub fn lives_on(&mut self, inside: Surrounding) -> bool {
        match inside {
            Surrounding::Water => self.fire = 0,
            Surrounding::Lava => {
                self.health = self.health.saturating_sub(LAVA_DAMAGE);
                self.fire = LAVA_FIRE;
            }
            Surrounding::Fire => {
                self.health = self.health.saturating_sub(1);
                self.fire = self.fire.max(FIRE_FIRE);
            }
            Surrounding::Air if self.fire > 0 => {
                if self.fire % 20 == 0 {
                    self.health = self.health.saturating_sub(1);
                }
                self.fire -= 1;
            }
            Surrounding::Air => {}
        }
        self.age = self.age.saturating_add(1);
        self.health > 0 && self.age < LIFE
    }
}

/// The speed it moves with in this tick. `chance` are four random numbers from 0 to 1.
pub fn speed([x, y, z]: [f64; 3], in_lava: bool, chance: [f32; 4]) -> [f64; 3] {
    if in_lava {
        let [a, b, c, d] = chance.map(f64::from);
        [(a - b) * LAVA_PUSH, LAVA_PUSH, (c - d) * LAVA_PUSH]
    } else {
        [x, y - GRAVITY, z]
    }
}

/// `speed` with the push of the water it is in, which runs along `flow`.
pub fn carried(speed: [f64; 3], flow: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| speed[i] + flow[i] * CURRENT)
}

/// The speed left after a move that was to go `asked` and went `moved`. `slipperiness` is that of
/// the block under it.
pub fn after(asked: [f64; 3], moved: [f64; 3], slipperiness: f64) -> [f64; 3] {
    let stopped: [bool; 3] = std::array::from_fn(|i| (asked[i] - moved[i]).abs() > 1.0e-5);
    let on_ground = stopped[1] && asked[1] < 0.0;
    let [x, y, z]: [f64; 3] = std::array::from_fn(|i| if stopped[i] { 0.0 } else { asked[i] });
    let sideways = if on_ground { slipperiness * DRAG } else { DRAG };
    let up = if on_ground { DRAG * BOUNCE } else { DRAG };
    [x * sideways, y * up, z * sideways]
}

/// The cells next to a block an orb in it is pushed to, in the order they are looked at. The
/// original has the one below in mind and forgets it.
pub const WAYS: [[i32; 3]; 5] = [[-1, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1]];

/// `Entity.pushOutOfBlocks`: the speed that brings an orb out of the block its middle is in.
/// `middle` is its place within that cell, `open` which of `WAYS` are not full, `chance` 0 to 1.
pub fn pushed_out(speed: [f64; 3], middle: [f64; 3], open: [bool; 5], chance: f32) -> [f64; 3] {
    let mut way = WAYS[2];
    let mut nearest = f64::MAX;
    for (to, _) in WAYS.into_iter().zip(open).filter(|&(_, open)| open) {
        let distance: f64 = (0..3)
            .map(|i| match to[i] {
                -1 => middle[i],
                1 => 1.0 - middle[i],
                _ => 0.0,
            })
            .sum();
        if distance < nearest {
            (nearest, way) = (distance, to);
        }
    }
    let push = f64::from(chance) * 0.2 + 0.1;
    std::array::from_fn(|i| {
        if way[i] == 0 {
            speed[i]
        } else {
            f64::from(way[i]) * push
        }
    })
}

/// Whether a player with this box takes an orb with that one: a block around them is enough.
pub fn within_reach(player: [[f64; 3]; 2], orb: [[f64; 3]; 2]) -> bool {
    const REACH: [f64; 3] = [1.0, 0.5, 1.0];
    (0..3).all(|i| player[0][i] - REACH[i] < orb[1][i] && orb[0][i] < player[1][i] + REACH[i])
}

/// Whether a player who took an orb at `last` may take the next one `now`: one in two ticks.
pub fn may_take(last: Option<i64>, now: i64) -> bool {
    last.is_none_or(|last| !(0..2).contains(&(now - last)))
}

/// The picture of an orb worth `value`, 0 to 10, by rows of four on its sheet.
pub fn icon(value: i16) -> u8 {
    const FROM: [i16; 10] = [3, 7, 17, 37, 73, 149, 307, 617, 1237, 2477];
    FROM.iter().filter(|&&from| value >= from).count() as u8
}

/// Turns are sent to clients in 256 steps.
const STEP: f32 = 360.0 / 256.0;
/// In such steps: together a turn nothing else is likely to have, steeper than a display is hung.
const MARK_YAW: i32 = 91;
const MARK_PITCH: i32 = 37;

/// The turn (yaw, pitch) of what shows an orb with this picture. An orb has no front, and its
/// place and turn are all a client is told.
pub fn mark(icon: u8) -> [f32; 2] {
    [MARK_YAW, MARK_PITCH + i32::from(icon)].map(|steps| steps as f32 * STEP)
}

/// The picture a turn speaks of; None for one that is not `mark`'s.
pub fn icon_of([yaw, pitch]: [f32; 2]) -> Option<u8> {
    let yaw = (yaw.rem_euclid(360.0) / STEP).round() as i32;
    let icon = (pitch / STEP).round() as i32 - MARK_PITCH;
    (yaw == MARK_YAW && (0..=10).contains(&icon)).then_some(icon as u8)
}

/// The colour (0xRRGGBB) it pulses through.
pub fn colour(age: f32) -> u32 {
    let time = age / 2.0;
    let red = ((time.sin() + 1.0) * 0.5 * 255.0) as u32;
    let blue = (((time + 4.188_79).sin() + 1.0) * 0.1 * 255.0) as u32;
    red << 16 | 255 << 8 | blue
}

/// The corners of its picture (top left, bottom left, bottom right, top right), from its feet, for
/// a viewer who looks along `yaw` and `pitch` (degrees).
pub fn corners(yaw: f32, pitch: f32) -> [[f32; 3]; 4] {
    const SCALE: f32 = 0.3;
    const LIFT: f32 = 0.1;
    let (sin_yaw, cos_yaw) = yaw.to_radians().sin_cos();
    let (sin_pitch, cos_pitch) = pitch.to_radians().sin_cos();
    let right = [-cos_yaw, 0.0, -sin_yaw];
    let up = [-sin_yaw * sin_pitch, cos_pitch, cos_yaw * sin_pitch];
    [[-0.5, 0.75], [-0.5, -0.25], [0.5, -0.25], [0.5, 0.75]].map(|[x, y]| {
        let mut at: [f32; 3] = std::array::from_fn(|i| (right[i] * x + up[i] * y) * SCALE);
        at[1] += LIFT;
        at
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_and_slows_down_in_the_air() {
        let asked = speed([0.1, 0.0, 0.0], false, [0.0; 4]);
        assert_eq!(asked, [0.1, -0.03, 0.0]);
        let left = after(asked, asked, 0.6);
        assert!((left[0] - 0.098).abs() < 1.0e-9 && (left[1] + 0.0294).abs() < 1.0e-9);
    }

    #[test]
    fn the_ground_stops_it_and_ice_lets_it_slide() {
        let moved = [0.1, -0.01, 0.0];
        let left = after([0.1, -0.2, 0.0], moved, 0.6);
        assert!((left[0] - 0.0588).abs() < 1.0e-9 && left[1] == 0.0);
        assert!(after([0.1, -0.2, 0.0], moved, 0.98)[0] > 0.09);
    }

    #[test]
    fn lava_lifts_it_and_ends_it_in_the_second_tick() {
        let up = speed([0.0, -1.0, 0.0], true, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(up, [0.2, 0.2, -0.2]);
        let mut orb = Orb::worth(3);
        assert!(orb.lives_on(Surrounding::Lava));
        assert!(!orb.lives_on(Surrounding::Lava));
    }

    #[test]
    fn a_burning_orb_burns_up_unless_it_gets_wet() {
        let mut orb = Orb::worth(3);
        assert!(orb.lives_on(Surrounding::Fire));
        let mut wet = orb;
        assert!(wet.lives_on(Surrounding::Water));
        assert_eq!(wet.fire, 0);
        let ticks = (0..).take_while(|_| orb.lives_on(Surrounding::Air)).count();
        assert!((60..=80).contains(&ticks), "{ticks}");
    }

    #[test]
    fn lives_for_five_minutes() {
        let mut orb = Orb::worth(3);
        let lived = (0..).take_while(|_| orb.lives_on(Surrounding::Air)).count();
        assert_eq!(lived, 5999);
    }

    #[test]
    fn leaves_a_block_by_the_nearest_open_side() {
        let middle = [0.2, 0.5, 0.5];
        let out = pushed_out([0.0; 3], middle, [true; 5], 0.0);
        assert_eq!(out, [-0.1, 0.0, 0.0]);
        let out = pushed_out([0.0; 3], middle, [false, false, true, false, false], 1.0);
        assert!((out[1] - 0.3).abs() < 1.0e-6);
        // Walled in: up, as the original.
        assert!(pushed_out([0.0; 3], middle, [false; 5], 0.0)[1] > 0.0);
    }

    #[test]
    fn a_player_takes_what_is_a_block_away_and_one_in_two_ticks() {
        let player = [[0.0, 0.0, 0.0], [0.6, 1.8, 0.6]];
        let orb = |x: f64| [[x, 0.0, 0.0], [x + SIZE, SIZE, SIZE]];
        assert!(within_reach(player, orb(1.5)));
        assert!(!within_reach(player, orb(1.7)));
        assert!(may_take(None, 5) && may_take(Some(3), 5));
        assert!(!may_take(Some(4), 5) && !may_take(Some(5), 5));
        // Another world, whose time is behind.
        assert!(may_take(Some(900), 5));
    }

    #[test]
    fn the_turn_carries_the_picture() {
        assert_eq!([0, 3, 50, 2477, i16::MAX].map(icon), [0, 1, 4, 10, 10]);
        for picture in 0..=10 {
            let [yaw, pitch] = mark(picture);
            assert_eq!(icon_of([yaw, pitch]), Some(picture));
            assert_eq!(icon_of([yaw - 360.0, pitch]), Some(picture));
            assert!(pitch < 90.0);
        }
        let [yaw, pitch] = mark(0);
        for other in [[yaw, 0.0], [yaw, 90.0], [0.0, pitch], [yaw, pitch - STEP]] {
            assert_eq!(icon_of(other), None);
        }
    }

    #[test]
    fn faces_the_viewer() {
        // Looking south, level: right is west, the picture stands upright.
        let [top_left, bottom_left, bottom_right, _] = corners(0.0, 0.0);
        assert!(top_left[1] > bottom_left[1]);
        assert!(bottom_left[0] > bottom_right[0]);
        assert!(bottom_left[2].abs() < 1.0e-6);
        // Straight down: it lies flat, its top to the south.
        let [top, bottom, ..] = corners(0.0, 90.0);
        assert!(top[2] > bottom[2] && (top[1] - bottom[1]).abs() < 1.0e-6);
    }
}
