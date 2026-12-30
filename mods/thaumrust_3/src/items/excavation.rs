//! The Wand of Excavation: how long a block takes it, and what each player is digging (`ItemWandExcavation`).

use std::collections::HashMap;

/// How far it digs, in blocks.
pub const RANGE: f64 = 10.0;
/// The ticks between two rumbles.
pub const SOUND_TICKS: i64 = 24;

const PICKAXE: &str = "minecraft:mineable/pickaxe";
const SHOVEL: &str = "minecraft:mineable/shovel";
/// Dug with a shovel, but neither grass, dirt nor sand to the original.
const NOT_EARTH: [&str; 4] = ["clay", "snow", "snow_block", "powder_snow"];
/// Ends of the names of what a pickaxe digs and the original did not count as stone.
const NOT_STONE: [&str; 26] = [
    "iron_block",
    "gold_block",
    "diamond_block",
    "emerald_block",
    "redstone_block",
    "netherite_block",
    "iron_bars",
    "iron_door",
    "iron_trapdoor",
    "anvil",
    "cauldron",
    "hopper",
    "brewing_stand",
    "chain",
    "lantern",
    "bell",
    "rail",
    "piston",
    "piston_head",
    "ice",
    "button",
    "shulker_box",
    "weighted_pressure_plate",
    "lightning_rod",
    "amethyst_cluster",
    "amethyst_bud",
];

/// What the wand adds each tick for the block `id`.
pub fn speed(id: &str, in_tag: impl Fn(&str) -> bool, potency: u32) -> f32 {
    let potency = potency as f32;
    if id == "minecraft:obsidian" {
        50.0 + potency * 5.0
    } else if quick(id, in_tag) {
        1.0 + potency * 0.25
    } else {
        0.1 + potency * 0.1
    }
}

/// Stone, grass, dirt and sand. The game no longer has materials: their tools tell them apart.
fn quick(id: &str, in_tag: impl Fn(&str) -> bool) -> bool {
    let name = id.split_once(':').map_or(id, |(_, name)| name);
    if in_tag(SHOVEL) {
        return !NOT_EARTH.contains(&name);
    }
    // A raw metal's block is ore, not metal.
    let raw = name.starts_with("raw_");
    let copper = name.contains("copper") && !name.ends_with("_ore");
    let metal = copper || NOT_STONE.iter().any(|end| name.ends_with(end));
    in_tag(PICKAXE) && (raw || !metal)
}

/// The sum at which a block goes. `share` is what the player digs of it in a tick. `None`: it cannot be broken.
pub fn needed(hardness: f32, share: f32) -> Option<f32> {
    if hardness == 0.0 {
        return Some(0.0);
    }
    (hardness > 0.0).then(|| hardness / share / 100.0)
}

/// What the look line meets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aim {
    pub pos: [i32; 3],
    /// From [`needed`].
    pub needed: Option<f32>,
    /// From [`speed`].
    pub speed: f32,
}

/// What one player digs.
#[derive(Debug, Default)]
struct Dig {
    pulling: bool,
    /// The inventory slot the wand is held in.
    slot: i32,
    target: Option<[i32; 3]>,
    progress: f32,
    /// Blocks dug and not yet charged to the wand.
    mined: i32,
    sound_due: i64,
}

impl Dig {
    fn forget_block(&mut self) {
        self.target = None;
        self.progress = 0.0;
    }
}

/// What each player digs, on the server.
#[derive(Debug, Default)]
pub struct Digs(HashMap<u128, Dig>);

impl Digs {
    /// A held tick with the wand in `slot`; `first` says the pull is new. Returns the blocks of earlier pulls
    /// still to be charged: those of a pull that ran its whole time, or that ended without a word.
    pub fn hold(&mut self, player: u128, slot: i32, first: bool) -> i32 {
        let dig = self.0.entry(player).or_default();
        let new = first || !dig.pulling;
        dig.pulling = true;
        dig.slot = slot;
        if new {
            std::mem::take(&mut dig.mined)
        } else {
            0
        }
    }

    /// Whether it rumbles at `now`, in ticks. Looking at nothing makes the next rumble come at once.
    pub fn rumbles(&mut self, player: u128, hits: bool, now: i64) -> bool {
        let dig = self.0.entry(player).or_default();
        if !hits {
            dig.sound_due = 0;
            return false;
        }
        let due = now >= dig.sound_due;
        if due {
            dig.sound_due = now + SOUND_TICKS;
        }
        due
    }

    /// Digs for a tick. True when the block goes now; report it with [`Self::mined`] once it is gone.
    pub fn dig(&mut self, player: u128, aim: Option<Aim>) -> bool {
        let dig = self.0.entry(player).or_default();
        let Some(aim) = aim else {
            dig.forget_block();
            return false;
        };
        // As in the original, what cannot be broken does not even take the place of the last block.
        let Some(needed) = aim.needed else {
            return false;
        };
        if dig.target != Some(aim.pos) {
            dig.target = Some(aim.pos);
            dig.progress = 0.0;
            return false;
        }
        if dig.progress >= needed {
            dig.forget_block();
            return true;
        }
        dig.progress += aim.speed;
        false
    }

    /// Counts a block that went, and returns how many are to be charged.
    pub fn mined(&mut self, player: u128) -> i32 {
        let dig = self.0.entry(player).or_default();
        dig.mined += 1;
        dig.mined
    }

    /// The pull ran its whole time: the next one goes on with the same block, and charges for this one.
    pub fn run_out(&mut self, player: u128) {
        if let Some(dig) = self.0.get_mut(&player) {
            dig.pulling = false;
        }
    }

    /// The player let go: the progress is lost. Returns the wand's slot and the blocks to charge.
    pub fn let_go(&mut self, player: u128) -> Option<(i32, i32)> {
        let dig = self.0.get_mut(&player)?;
        dig.pulling = false;
        dig.forget_block();
        let mined = std::mem::take(&mut dig.mined);
        (mined > 0).then_some((dig.slot, mined))
    }

    /// Blocks that found no wand to charge: the next pull is charged for them.
    pub fn owe(&mut self, player: u128, mined: i32) {
        self.0.entry(player).or_default().mined += mined;
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POS: [i32; 3] = [1, 2, 3];

    /// The share of a block dug in a tick with a bare hand.
    fn share(hardness: f32, harvest: bool) -> f32 {
        1.0 / hardness / if harvest { 30.0 } else { 100.0 }
    }

    fn aim(needed: f32, speed: f32) -> Option<Aim> {
        Some(Aim {
            pos: POS,
            needed: Some(needed),
            speed,
        })
    }

    /// The tick of a hold in which the block goes.
    fn ticks(aim: Option<Aim>) -> usize {
        let mut digs = Digs::default();
        1 + (0..10_000).take_while(|_| !digs.dig(1, aim)).count()
    }

    #[test]
    fn speeds_go_by_kind_and_potency() {
        let at = |id, tag: &str, potency| speed(id, |asked| asked == tag, potency);
        assert_eq!(at("minecraft:obsidian", PICKAXE, 0), 50.0);
        assert_eq!(at("minecraft:obsidian", PICKAXE, 3), 65.0);
        for (id, tag) in [
            ("minecraft:stone", PICKAXE),
            ("minecraft:iron_ore", PICKAXE),
            ("minecraft:raw_iron_block", PICKAXE),
            ("minecraft:raw_copper_block", PICKAXE),
            ("minecraft:dirt", SHOVEL),
            ("minecraft:sand", SHOVEL),
            ("other:marble", PICKAXE),
        ] {
            assert_eq!(at(id, tag, 0), 1.0, "{id}");
            assert_eq!(at(id, tag, 2), 1.5, "{id}");
        }
        for (id, tag) in [
            ("minecraft:oak_log", "minecraft:mineable/axe"),
            ("minecraft:iron_block", PICKAXE),
            ("minecraft:waxed_copper_block", PICKAXE),
            ("minecraft:clay", SHOVEL),
            ("minecraft:glass", ""),
        ] {
            assert_eq!(at(id, tag, 0), 0.1, "{id}");
            assert!((at(id, tag, 3) - 0.4).abs() < 1e-6, "{id}");
        }
    }

    #[test]
    fn the_sum_grows_with_the_square_of_the_hardness() {
        let obsidian = needed(50.0, share(50.0, false)).unwrap();
        assert!((obsidian - 2500.0).abs() < 0.1);
        let iron = needed(5.0, share(5.0, false)).unwrap();
        assert!((iron - 25.0).abs() < 1e-3);
        assert_eq!(needed(0.0, f32::INFINITY), Some(0.0));
        assert_eq!(needed(-1.0, 0.0), None);
    }

    #[test]
    fn the_first_tick_only_marks_the_block() {
        assert_eq!(ticks(aim(0.0, 1.0)), 2);
        assert_eq!(ticks(aim(2.25, 1.0)), 5);
        assert_eq!(ticks(aim(2500.0, 50.0)), 52);
    }

    #[test]
    fn a_pull_that_ran_out_goes_on_and_letting_go_starts_again() {
        let mut digs = Digs::default();
        let block = aim(3.0, 1.0);
        let three = |digs: &mut Digs| (0..3).any(|_| digs.dig(1, block));
        digs.hold(1, 0, true);
        assert!(!three(&mut digs));
        digs.let_go(1);
        assert!(!three(&mut digs));
        digs.run_out(1);
        digs.hold(1, 0, true);
        assert!(three(&mut digs));
    }

    #[test]
    fn another_block_or_none_starts_again_but_bedrock_does_not() {
        let mut digs = Digs::default();
        let block = aim(1.0, 1.0);
        let other = block.map(|aim| Aim { pos: [0; 3], ..aim });
        let bedrock = block.map(|aim| Aim {
            needed: None,
            ..aim
        });
        for (between, goes) in [(other, false), (None, false), (bedrock, true)] {
            digs.dig(1, None);
            digs.dig(1, block);
            digs.dig(1, block);
            assert!(!digs.dig(1, between));
            assert_eq!(digs.dig(1, block), goes, "{between:?}");
        }
        assert!(!(0..1000).any(|_| digs.dig(1, bedrock)));
    }

    #[test]
    fn a_full_pull_is_charged_at_the_next_one() {
        let mut digs = Digs::default();
        assert_eq!(digs.hold(1, 4, true), 0);
        digs.mined(1);
        assert_eq!(digs.mined(1), 2);
        assert_eq!(digs.hold(1, 4, false), 0);
        digs.run_out(1);
        assert_eq!(digs.hold(1, 5, true), 2);
        assert_eq!(digs.mined(1), 1);
        assert_eq!(digs.let_go(1), Some((5, 1)));
        assert_eq!(digs.let_go(1), None);
        digs.owe(1, 3);
        assert_eq!(digs.hold(1, 0, true), 3);
    }

    #[test]
    fn players_dig_apart() {
        let mut digs = Digs::default();
        let block = aim(0.0, 1.0);
        assert!(!digs.dig(1, block));
        assert!(!digs.dig(2, block));
        assert!(digs.dig(1, block));
        digs.hold(1, 0, true);
        digs.hold(2, 0, true);
        digs.mined(1);
        assert_eq!(digs.let_go(2), None);
        assert_eq!(digs.let_go(1), Some((0, 1)));
        assert!(digs.rumbles(1, true, 100));
        assert!(digs.rumbles(2, true, 101));
    }

    #[test]
    fn it_rumbles_every_24_ticks_and_at_once_after_a_look_away() {
        let mut digs = Digs::default();
        let ticks = 100..160;
        let heard: Vec<i64> = ticks.filter(|&now| digs.rumbles(1, true, now)).collect();
        assert_eq!(heard, [100, 124, 148]);
        assert!(!digs.rumbles(1, false, 160));
        assert!(digs.rumbles(1, true, 161));
    }
}
