//! Arcane bore digging (`TileArcaneBore#g`, `#dig`, `#findNextBlockToDig`): the swing of the head, the spiral search,
//! the time and vis a block takes, native clusters, the wear and repair of its tools, and where items are thrown.
//!
//! The original saves none of [`Digger`]: a loaded bore starts its spiral anew.

use rekkit_core::side::Direction;

use crate::arcane_bore::{base_side, beside};
use crate::recipes::bonus::{METALS, cluster};
use crate::research::entry::Metal;

/// The radius of the hole without Potency.
pub const RADIUS: u32 = 2;
/// How far it digs, counted from the place before its head.
pub const REACH: i32 = 64;
/// The most columns it looks down in one tick.
pub const COLUMNS: u32 = 180;

pub const CORE_PICKAXE: &str = "thaumrust_3:pickaxe_of_the_core";
pub const SILK_TOUCH: &str = "minecraft:silk_touch";
pub const UNBREAKING: &str = "minecraft:unbreaking";
pub const FRUGAL: &str = "thaumrust_3:frugal";
pub const CHARGING: &str = "thaumrust_3:charging";
pub const REPAIR: &str = "thaumrust_3:repair";

pub const RUMBLE: &str = "thaumrust_3:rumble";
pub const RUMBLE_VOLUME: f32 = 0.3;
/// It rumbles until it has found nothing for this many ticks.
const QUIET: i32 = 100;
/// The least ticks from one rumble to the next, and how many more a random number may add.
const RUMBLE_TICKS: i32 = 24;
pub const RUMBLE_SPREAD: i32 = 3;

/// The two angles the head turns to for a side: about the vertical, and its tilt.
pub fn angles(facing: Direction) -> [i32; 2] {
    match facing {
        Direction::Down => [0, 180],
        Direction::Up => [0, 0],
        Direction::North => [270, 90],
        Direction::South => [90, 90],
        Direction::West => [0, 90],
        Direction::East => [180, 90],
    }
}

/// One tick of one angle: it speeds up on its way and swings back when it went too far.
pub fn swing(angle: &mut i32, speed: &mut i32, to: i32) {
    let way = (to - *angle).signum();
    if way == 0 {
        *speed = 0;
        return;
    }
    *angle += *speed;
    if (to - *angle).signum() == way {
        *speed += way;
    } else {
        *speed /= 3;
    }
}

/// The game's sine, from a table of 65,536 steps.
fn sine(step: f32) -> f32 {
    let step = f64::from(step as i32 & 0xffff);
    (step * std::f64::consts::TAU / 65536.0).sin() as f32
}

/// What a bore remembers between ticks.
#[derive(Clone, Debug, PartialEq)]
pub struct Digger {
    facing: Direction,
    angles: [i32; 2],
    speeds: [i32; 2],
    /// Ticks until it digs `target` or looks for the next one.
    count: i32,
    target: Option<[i32; 3]>,
    /// In degrees.
    spiral: i32,
    radius: f32,
    /// What the radius grows by a step; 0 until it is worked out.
    growth: f32,
    /// The column it looked down last.
    column: [i32; 3],
    /// Blocks since it last paid vis.
    unpaid: i32,
    /// Ticks since it last found a block.
    quiet: i32,
    rumble: i32,
}

impl Digger {
    pub fn new(facing: Direction) -> Self {
        Self {
            facing,
            angles: angles(facing),
            speeds: [0; 2],
            count: 0,
            target: None,
            spiral: 0,
            radius: 0.0,
            growth: 0.0,
            column: [0; 3],
            unpaid: 0,
            quiet: QUIET,
            rumble: 0,
        }
    }

    /// As numbers, which a block entity keeps while it is loaded.
    pub fn save(&self) -> Vec<i32> {
        let [x, y, z] = self.target.unwrap_or_default();
        let [cx, cy, cz] = self.column;
        let facing = Direction::ALL.iter().position(|side| *side == self.facing);
        vec![
            facing.unwrap_or(0) as i32,
            self.angles[0],
            self.angles[1],
            self.speeds[0],
            self.speeds[1],
            self.count,
            i32::from(self.target.is_some()),
            x,
            y,
            z,
            self.spiral,
            self.radius.to_bits().cast_signed(),
            self.growth.to_bits().cast_signed(),
            cx,
            cy,
            cz,
            self.unpaid,
            self.quiet,
            self.rumble,
        ]
    }

    /// From what [`Digger::save`] gave; `None` for anything else.
    pub fn load(numbers: &[i32]) -> Option<Self> {
        let numbers: [i32; 19] = numbers.try_into().ok()?;
        let [
            facing,
            turn,
            tilt,
            turning,
            tilting,
            count,
            has,
            x,
            y,
            z,
            ..,
        ] = numbers;
        let [
            ..,
            spiral,
            radius,
            growth,
            cx,
            cy,
            cz,
            unpaid,
            quiet,
            rumble,
        ] = numbers;
        Some(Self {
            facing: *Direction::ALL.get(usize::try_from(facing).ok()?)?,
            angles: [turn, tilt],
            speeds: [turning, tilting],
            count,
            target: (has != 0).then_some([x, y, z]),
            spiral,
            radius: f32::from_bits(radius.cast_unsigned()),
            growth: f32::from_bits(growth.cast_unsigned()),
            column: [cx, cy, cz],
            unpaid,
            quiet,
            rumble,
        })
    }

    /// Follows the side of the block, which a command may have changed too.
    pub fn face(&mut self, facing: Direction) {
        if facing != self.facing {
            self.turn(facing);
        }
    }

    /// Turns to a side (`setOrientation`), even the one it faces: it forgets its target, and the head has to
    /// swing there.
    pub fn turn(&mut self, facing: Direction) {
        self.facing = facing;
        self.target = None;
        self.growth = 0.0;
        self.quiet = QUIET;
        self.column = [0, self.column[1], 0];
    }

    /// Moves the head for a tick; true when it points where it digs.
    pub fn swing(&mut self) -> bool {
        let to = angles(self.facing);
        for ((angle, speed), to) in self.angles.iter_mut().zip(&mut self.speeds).zip(to) {
            swing(angle, speed, to);
        }
        self.angles == to
    }

    /// Whether it rumbles in this tick of work; `roll` is a random number below [`RUMBLE_SPREAD`].
    pub fn rumbles(&mut self, roll: i32) -> bool {
        self.quiet = (self.quiet + 1).min(QUIET);
        self.rumble = (self.rumble - 1).max(0);
        let now = self.quiet < QUIET && self.rumble == 0;
        if now {
            self.rumble = RUMBLE_TICKS + roll;
        }
        now
    }

    /// Counts a tick; true when the block's time is over.
    pub fn waited(&mut self) -> bool {
        self.count = self.count.saturating_sub(1);
        self.count <= 0
    }

    /// The block to dig now, once.
    pub fn take_target(&mut self) -> Option<[i32; 3]> {
        self.target.take()
    }

    /// The vis the next block costs: 1 for every third.
    pub fn price(&self) -> i32 {
        i32::from(self.unpaid == 2)
    }

    /// The next block was found and paid for.
    pub fn aim(&mut self, target: [i32; 3], ticks: i32) {
        self.unpaid = (self.unpaid + 1) % 3;
        self.target = Some(target);
        self.count = ticks;
        self.quiet = 0;
    }

    /// The next block it can dig: down one column after another from `mouth`, the place before its head. `hardness`
    /// answers for a block that can be dug.
    pub fn search(
        &mut self,
        mouth: [i32; 3],
        potency: u32,
        mut hardness: impl FnMut([i32; 3]) -> Option<f32>,
    ) -> Option<([i32; 3], f32)> {
        let step = self.facing.offset();
        for _ in 0..COLUMNS {
            let column = self.next_column(mouth, potency);
            for depth in 1..=REACH {
                let pos = std::array::from_fn(|axis| column[axis] + step[axis] * depth);
                if let Some(hardness) = hardness(pos) {
                    return Some((pos, hardness));
                }
            }
        }
        None
    }

    /// Follows the spiral to the next column.
    fn next_column(&mut self, mouth: [i32; 3], potency: u32) -> [i32; 3] {
        let limit = (RADIUS + potency) as f32;
        if self.growth == 0.0 {
            self.growth = limit / 360.0;
        }
        loop {
            self.spiral = (self.spiral + 2) % 360;
            self.radius += self.growth;
            if self.radius.abs() > limit {
                self.growth = -self.growth;
            }
            let at = self.offset();
            let column = std::array::from_fn(|axis| {
                (f64::from(mouth[axis]) + 0.5 + at[axis]).floor() as i32
            });
            if column != self.column {
                self.column = column;
                return column;
            }
        }
    }

    /// Where the spiral is, from the middle of the hole.
    fn offset(&self) -> [f64; 3] {
        let angle = self.spiral as f32 / 180.0 * std::f32::consts::PI * 10430.378;
        let across = f64::from(self.radius) * f64::from(sine(angle));
        let along = f64::from(self.radius) * f64::from(sine(angle + 16384.0));
        match self.facing {
            Direction::North | Direction::South => [across, along, 0.0],
            Direction::East => [0.0, along, -across],
            Direction::West => [0.0, along, across],
            Direction::Up => [across, 0.0, -along],
            Direction::Down => [across, 0.0, along],
        }
    }
}

/// The ticks for a block, with the pickaxe's Efficiency as `speed`.
pub fn dig_ticks(hardness: f32, speed: u32) -> i32 {
    let speed = speed as i32;
    (10 - speed).max((hardness * 2.0) as i32 - speed * 2)
}

/// Whether the wand wears for a block, by its Frugal; `roll` is in 0..1.
pub fn wand_wears(frugal: u32, roll: f32) -> bool {
    roll < 1.0 - frugal as f32 / 5.0
}

/// Whether Unbreaking spares a tool; `roll` is a random number from 0 to the level.
pub fn spared(unbreaking: u32, roll: i32) -> bool {
    unbreaking > 0 && roll > 0
}

/// What Charging takes off the wand's damage every 50 ticks, for 1 vis.
pub const CHARGE: u32 = 5;
/// What Repair takes off the pickaxe's, for 1 vis.
pub const MEND: u32 = 1;

pub fn charge_period(level: u32) -> Option<i64> {
    (level > 0).then_some(50)
}

pub fn mend_period(level: u32) -> Option<i64> {
    match level {
        0 => None,
        1 => Some(40),
        _ => Some(20 - (i64::from(level - 2) * 2).min(15)),
    }
}

/// The chance that the Pickaxe of the Core makes a dropped ore a cluster.
pub fn cluster_chance(fortune: u32) -> f32 {
    0.275 + fortune as f32 * 0.075
}

/// The cluster an ore becomes (`Utils#findSpecialMiningResult`). Ores drop raw metal now, which counts as the ore.
pub fn cluster_of(item: &str, in_tag: impl Fn(&str) -> bool) -> Option<&'static str> {
    match item {
        "minecraft:raw_iron" | "minecraft:iron_ore" | "minecraft:deepslate_iron_ore" => {
            return Some("thaumrust_3:native_iron_cluster");
        }
        "minecraft:raw_gold" | "minecraft:gold_ore" | "minecraft:deepslate_gold_ore" => {
            return Some("thaumrust_3:native_gold_cluster");
        }
        "minecraft:raw_copper" | "minecraft:copper_ore" | "minecraft:deepslate_copper_ore" => {
            return Some(cluster(Metal::Copper));
        }
        _ => {}
    }
    let found = METALS.into_iter().find(|metal| {
        let [ore, raw] = match metal {
            Metal::Copper => ["c:ores/copper", "c:raw_materials/copper"],
            Metal::Tin => ["c:ores/tin", "c:raw_materials/tin"],
            Metal::Silver => ["c:ores/silver", "c:raw_materials/silver"],
            Metal::Lead => ["c:ores/lead", "c:raw_materials/lead"],
        };
        in_tag(ore) || in_tag(raw)
    });
    found.map(cluster)
}

/// An item thrown out of the base: where its bottom is, and its motion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Throw {
    pub at: [f64; 3],
    pub motion: [f64; 3],
}

/// How the base of the bore at `pos` throws an item out on the side it faces.
pub fn throw(pos: [i32; 3], hung: bool, out: Direction) -> Throw {
    let [x, y, z] = beside(pos, base_side(hung)).map(f64::from);
    let [dx, _, dz] = out.offset().map(f64::from);
    Throw {
        // The original gives the middle of the item, 0.125 higher.
        at: [x + 0.5 + dx * 0.66, y + 0.4 - 0.125, z + 0.5 + dz * 0.66],
        motion: [0.075 * dx, 0.025, 0.075 * dz],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    const MOUTH: [i32; 3] = [10, 60, -4];

    /// All that a bore digs of a wall `depth` blocks before its mouth.
    fn hole(digger: &mut Digger, potency: u32, depth: i32) -> BTreeSet<[i32; 3]> {
        let step = digger.facing.offset();
        let mut dug = BTreeSet::new();
        for _ in 0..600 {
            let found = digger.search(MOUTH, potency, |pos: [i32; 3]| {
                let far = (0..3).map(|i| (pos[i] - MOUTH[i]) * step[i]).sum::<i32>();
                (far == depth && !dug.contains(&pos)).then_some(1.5)
            });
            dug.extend(found.map(|(pos, _)| pos));
        }
        dug
    }

    #[test]
    fn the_hole_is_21_blocks_and_wider_with_potency() {
        for side in Direction::ALL {
            assert_eq!(hole(&mut Digger::new(side), 0, 3).len(), 21, "{side:?}");
            assert_eq!(hole(&mut Digger::new(side), 1, 3).len(), 37, "{side:?}");
            let wide = hole(&mut Digger::new(side), 3, 3);
            assert!((80..=97).contains(&wide.len()), "{side:?} {}", wide.len());
            let axis = if side.offset()[0] == 0 { 0 } else { 2 };
            let across: BTreeSet<i32> = wide.iter().map(|pos| pos[axis]).collect();
            assert_eq!(across.len(), 11, "{side:?}");
        }
    }

    #[test]
    fn it_reaches_64_blocks_past_its_mouth() {
        let mut digger = Digger::new(Direction::Up);
        assert_eq!(hole(&mut digger, 0, REACH).len(), 21);
        assert!(hole(&mut digger, 0, REACH + 1).is_empty());
        assert!(hole(&mut digger, 0, 0).is_empty());
    }

    #[test]
    fn a_block_takes_10_ticks_at_least_and_less_with_efficiency() {
        assert_eq!(dig_ticks(1.5, 0), 10);
        assert_eq!(dig_ticks(1.5, 5), 5);
        assert_eq!(dig_ticks(50.0, 0), 100);
        assert_eq!(dig_ticks(50.0, 5), 90);
        assert_eq!(dig_ticks(5.4, 0), 10);
        assert_eq!(dig_ticks(5.6, 0), 11);
    }

    #[test]
    fn it_waits_the_ticks_of_a_block() {
        let mut digger = Digger::new(Direction::Up);
        assert!(digger.waited() && digger.take_target().is_none());
        digger.aim([1, 2, 3], 10);
        assert_eq!((0..9).filter(|_| digger.waited()).count(), 0);
        assert!(digger.waited());
        assert_eq!(digger.take_target(), Some([1, 2, 3]));
        assert_eq!(digger.take_target(), None);
    }

    #[test]
    fn every_third_block_costs_vis() {
        let mut digger = Digger::new(Direction::Up);
        let prices: Vec<i32> = (0..6)
            .map(|_| {
                let price = digger.price();
                digger.aim([0; 3], 1);
                price
            })
            .collect();
        assert_eq!(prices, [0, 0, 1, 0, 0, 1]);
    }

    #[test]
    fn the_head_arrives_from_any_side_at_any_other() {
        for from in Direction::ALL {
            for to in Direction::ALL {
                let mut digger = Digger::new(from);
                digger.face(to);
                let ticks = (0..400).take_while(|_| !digger.swing()).count();
                assert!(ticks < 200, "{from:?} to {to:?}: {ticks}");
                assert_eq!(ticks == 0, from == to);
            }
        }
    }

    #[test]
    fn a_turn_forgets_the_target() {
        let mut digger = Digger::new(Direction::Up);
        digger.aim([1, 2, 3], 10);
        digger.face(Direction::Up);
        assert!(digger.target.is_some());
        digger.face(Direction::East);
        assert_eq!((digger.target, digger.growth), (None, 0.0));
    }

    #[test]
    fn a_wand_on_the_side_it_faces_starts_it_anew() {
        let mut digger = Digger::new(Direction::Up);
        digger.search(MOUTH, 2, |_| None);
        digger.aim([1, 2, 3], 10);
        digger.turn(Direction::Up);
        assert_eq!((digger.target, digger.growth), (None, 0.0));
        assert_eq!((digger.column[0], digger.column[2]), (0, 0));
        assert_eq!(digger.quiet, QUIET);
        assert!(digger.swing());
    }

    #[test]
    fn it_keeps_its_state_as_numbers() {
        let mut digger = Digger::new(Direction::West);
        digger.search(MOUTH, 2, |_| None);
        digger.aim([-1, 70, 3], 7);
        digger.face(Direction::North);
        digger.swing();
        digger.aim([-1, 70, 3], 7);
        assert_eq!(Digger::load(&digger.save()), Some(digger));
        assert_eq!(Digger::load(&[]), None);
        assert_eq!(Digger::load(&[9; 19]), None);
    }

    #[test]
    fn it_rumbles_while_it_finds_blocks() {
        let mut digger = Digger::new(Direction::Up);
        assert!(!digger.rumbles(0));
        digger.aim([0; 3], 10);
        let heard: Vec<usize> = (0..200).filter(|_| digger.rumbles(1)).collect();
        assert_eq!(heard, [0, 25, 50, 75]);
    }

    #[test]
    fn frugal_and_unbreaking_spare_tools() {
        assert!(wand_wears(0, 0.99));
        assert!(wand_wears(2, 0.59) && !wand_wears(2, 0.61));
        assert!(!wand_wears(5, 0.0));
        assert!(!spared(0, 1) && !spared(3, 0) && spared(3, 2));
    }

    #[test]
    fn charging_and_repair_have_their_periods() {
        assert_eq!((charge_period(0), charge_period(1)), (None, Some(50)));
        let periods = [0, 1, 2, 3, 9, 10, 50].map(mend_period);
        let expected = [
            None,
            Some(40),
            Some(20),
            Some(18),
            Some(6),
            Some(5),
            Some(5),
        ];
        assert_eq!(periods, expected);
    }

    #[test]
    fn ores_become_their_own_cluster() {
        let of = |item: &str, tag: &str| cluster_of(item, |asked| asked == tag);
        assert_eq!(
            of("minecraft:raw_iron", ""),
            Some("thaumrust_3:native_iron_cluster")
        );
        assert_eq!(
            of("minecraft:gold_ore", ""),
            Some("thaumrust_3:native_gold_cluster")
        );
        assert_eq!(
            of("minecraft:raw_copper", ""),
            Some("thaumrust_3:native_copper_cluster")
        );
        assert_eq!(
            of("a:x", "c:ores/tin"),
            Some("thaumrust_3:native_tin_cluster")
        );
        assert_eq!(
            of("a:x", "c:raw_materials/lead"),
            Some("thaumrust_3:native_lead_cluster")
        );
        assert_eq!(of("minecraft:diamond", "c:gems/diamond"), None);
        assert!((cluster_chance(0) - 0.275).abs() < 1e-6);
        assert!((cluster_chance(3) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn items_fly_out_of_the_base_the_way_it_faces() {
        let out = throw([0, 5, 0], false, Direction::East);
        assert_eq!(out.motion, [0.075, 0.025, 0.0]);
        assert!((out.at[0] - 1.16).abs() < 1e-9 && (out.at[1] - 4.275).abs() < 1e-9);
        let hung = throw([0, 5, 0], true, Direction::North);
        assert!((hung.at[1] - 6.275).abs() < 1e-9 && (hung.at[2] + 0.16).abs() < 1e-9);
    }
}
