//! The mining laser (`ItemToolMiningLaser`, `EntityMiningLaser`): the seven modes and what each fires,
//! and the rules of one beam step (`EntityMiningLaser#j_`).

use serde::{Deserialize, Serialize};

/// `ExplosionIC2` strength of an explosive hit (`EntityMiningLaser#explode`).
pub const EXPLOSION_STRENGTH: f32 = 5.0;
/// EU of a horizontal shot (mode 3), spent by `ItemToolMiningLaser#onItemUseFirst`.
pub const HORIZONTAL_EU: i32 = 3000;
/// Chat text when the horizontal aim is too steep.
pub const STEEP_MESSAGE: &str = "Mining laser aiming angle too steep";
/// "Infinite" range. f32::MAX, not infinity: infinity does not survive the JSON save.
pub const UNLIMITED: f32 = f32::MAX;
/// "Infinite" blocks (`Integer.MAX_VALUE`).
pub const UNLIMITED_BLOCKS: i32 = i32::MAX;

/// The laser's modes, in the NBT `laserSetting` order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Mode {
    Mining = 0,
    LowFocus = 1,
    LongRange = 2,
    Horizontal = 3,
    SuperHeat = 4,
    Scatter = 5,
    Explosive = 6,
}

/// What a firing mode sends (the `EntityMiningLaser` arguments).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shot {
    /// Blocks of flight.
    pub range: f32,
    pub power: f32,
    /// Blocks it may break.
    pub block_breaks: i32,
    pub explosive: bool,
    pub smelt: bool,
    /// Mode 5: 25 beams, one per `scatter_offsets` entry.
    pub scatter: bool,
}

/// A shot with unlimited range and blocks, no smelt, explosion or scatter.
const fn plain(power: f32) -> Shot {
    Shot {
        range: UNLIMITED,
        power,
        block_breaks: UNLIMITED_BLOCKS,
        explosive: false,
        smelt: false,
        scatter: false,
    }
}

impl Mode {
    /// The mode of a stored setting. The setting wraps at 7, as the mode-switch key does.
    pub fn from_setting(setting: u8) -> Mode {
        match setting % 7 {
            0 => Mode::Mining,
            1 => Mode::LowFocus,
            2 => Mode::LongRange,
            3 => Mode::Horizontal,
            4 => Mode::SuperHeat,
            5 => Mode::Scatter,
            _ => Mode::Explosive,
        }
    }

    /// The stored setting of the mode.
    pub fn setting(self) -> u8 {
        self as u8
    }

    /// The mode after this one when the mode-switch key is held: `(setting + 1) % 7`.
    pub fn next(self) -> Mode {
        Mode::from_setting(self as u8 + 1)
    }

    /// The mode's name, shown as "Laser Mode: " + name.
    pub fn name(self) -> &'static str {
        match self {
            Mode::Mining => "Mining",
            Mode::LowFocus => "Low-Focus",
            Mode::LongRange => "Long-Range",
            Mode::Horizontal => "Horizontal",
            Mode::SuperHeat => "Super-Heat",
            Mode::Scatter => "Scatter",
            Mode::Explosive => "Explosive",
        }
    }

    /// EU spent on use (`#a(ur,yc,qx)`). Horizontal spends `HORIZONTAL_EU` on its block click instead.
    pub fn eu(self) -> i32 {
        match self {
            Mode::Mining => 1250,
            Mode::LowFocus => 100,
            Mode::LongRange => 5000,
            Mode::Horizontal => 0,
            Mode::SuperHeat => 2500,
            Mode::Scatter => 10000,
            Mode::Explosive => 5000,
        }
    }

    /// The shot fired on use. None for Horizontal, which fires from `horizontal_shot` on a block click.
    pub fn shot(self) -> Option<Shot> {
        Some(match self {
            Mode::Mining => plain(5.0),
            Mode::LowFocus => Shot {
                range: 4.0,
                block_breaks: 1,
                ..plain(5.0)
            },
            Mode::LongRange => plain(20.0),
            Mode::Horizontal => return None,
            Mode::SuperHeat => Shot {
                smelt: true,
                ..plain(8.0)
            },
            Mode::Scatter => Shot {
                scatter: true,
                ..plain(12.0)
            },
            Mode::Explosive => Shot {
                explosive: true,
                ..plain(12.0)
            },
        })
    }

    /// The sound the shot plays (`Tools/MiningLaser/...`).
    pub fn sound(self) -> &'static str {
        match self {
            Mode::Mining | Mode::Horizontal | Mode::SuperHeat => {
                "Tools/MiningLaser/MiningLaser.ogg"
            }
            Mode::LowFocus => "Tools/MiningLaser/MiningLaserLowFocus.ogg",
            Mode::LongRange => "Tools/MiningLaser/MiningLaserLongRange.ogg",
            Mode::Scatter => "Tools/MiningLaser/MiningLaserScatter.ogg",
            Mode::Explosive => "Tools/MiningLaser/MiningLaserExplosive.ogg",
        }
    }
}

/// The shot of a horizontal click (`ItemToolMiningLaser#onItemUseFirst`): range and blocks unlimited, power 5.0.
pub fn horizontal_shot() -> Shot {
    plain(5.0)
}

/// `#onItemUseFirst`: a horizontal shot reaches a block when the eye (`eye_y`, feet plus eye height)
/// is within 1.5 blocks of the block's centre, after the 0.1 offset.
pub fn horizontal_in_reach(eye_y: f64, block_y: i32) -> bool {
    (eye_y - 0.1 - (f64::from(block_y) + 0.5)).abs() < 1.5
}

/// Scatter's beam directions: yaw and pitch offsets of 20 degrees times x and y, for x and y in -2..=2.
pub fn scatter_offsets() -> Vec<(f32, f32)> {
    let mut offsets = Vec::with_capacity(25);
    for x in -2..=2 {
        for y in -2..=2 {
            offsets.push((20.0 * x as f32, 20.0 * y as f32));
        }
    }
    offsets
}

/// What a beam's next one-block step meets.
#[derive(Debug, Clone, PartialEq)]
pub enum Hit {
    Nothing,
    /// A living entity. On the path it wins over a block, even a nearer one.
    Entity,
    Block(BlockHit),
}

/// The block a beam meets, with the material and loot facts the rules need.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockHit {
    pub block_id: i32,
    /// `canMine`: false for the unmineable list. The beam then ends with no effect.
    pub can_mine: bool,
    /// `getExplosionResistance`.
    pub resistance: f32,
    /// Material `agi.d` (leaves): smelting removes it with no loot.
    pub leaves: bool,
    /// Material `agi.t`: its click event runs, and smelting is skipped.
    pub notify: bool,
    /// Material `cB.h()` (name not resolved): a removal may leave fire.
    pub flammable: bool,
    /// The smelting result of each loot entry that has one, in loot order. `Some((id, damage))` when
    /// the result is a block the hook found placeable; None for an item.
    pub smelted: Vec<Option<(i32, i32)>>,
}

/// What a beam does to its target.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Nothing,
    /// An explosive beam blows up where it is, with `EXPLOSION_STRENGTH`.
    Explode {
        strength: f32,
    },
    /// The entity takes `damage`: the power as an int, doubled by smelt; 0 means no damage.
    Entity {
        damage: i32,
    },
    Block(BlockBreak),
}

/// The result of a beam breaking a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockBreak {
    /// The block is set to air.
    pub remove: bool,
    /// The block's own loot drops, each kept with chance 0.9 (the hook rolls it).
    pub drop_loot: bool,
    /// The removal leaves fire (1 in 10, flammable blocks only).
    pub fire: bool,
    /// Index in `smelted` of the result placed in the hole.
    pub place: Option<usize>,
    /// Indices in `smelted` of results dropped as items at the block (pickup delay 10).
    pub spawn: Vec<usize>,
    /// Material `agi.t`: the block's click event runs first.
    pub notify: bool,
}

/// The effect of one tick and whether the beam is gone after it.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub effect: Effect,
    pub ends: bool,
}

/// One beam in flight. The hook keeps it and calls `step` once a tick.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Beam {
    pub range: f32,
    pub power: f32,
    pub block_breaks: i32,
    pub explosive: bool,
    pub smelt: bool,
}

impl Beam {
    /// A beam fired with `shot`.
    pub fn new(shot: Shot) -> Beam {
        Beam {
            range: shot.range,
            power: shot.power,
            block_breaks: shot.block_breaks,
            explosive: shot.explosive,
            smelt: shot.smelt,
        }
    }

    /// `EntityMiningLaser#j_` for one tick. `hit` is what the one-block step meets. `in_water` is the
    /// Java's `H()`, taken as the in-water test: the beam ends there (name not resolved). `rng` rolls
    /// the fire chance.
    pub fn step(&mut self, hit: Hit, in_water: bool, rng: &mut dyn FnMut(u32) -> u32) -> Step {
        if self.range < 1.0 || self.power <= 0.0 || self.block_breaks <= 0 {
            let effect = if self.explosive {
                Effect::Explode {
                    strength: EXPLOSION_STRENGTH,
                }
            } else {
                Effect::Nothing
            };
            return Step { effect, ends: true };
        }
        let effect = match hit {
            Hit::Nothing => Effect::Nothing,
            _ if self.explosive => {
                return Step {
                    effect: Effect::Explode {
                        strength: EXPLOSION_STRENGTH,
                    },
                    ends: true,
                };
            }
            Hit::Entity => {
                let points = self.power as i32;
                let damage = if points > 0 {
                    points * if self.smelt { 2 } else { 1 }
                } else {
                    0
                };
                return Step {
                    effect: Effect::Entity { damage },
                    ends: true,
                };
            }
            Hit::Block(block) => {
                if !block.can_mine {
                    return Step {
                        effect: Effect::Nothing,
                        ends: true,
                    };
                }
                self.power -= (block.resistance + 0.3) / 10.0;
                if self.power >= 0.0 {
                    Effect::Block(self.break_block(&block, rng))
                } else {
                    Effect::Nothing
                }
            }
        };
        // The flight speed is one block a tick.
        self.range -= 1.0;
        Step {
            effect,
            ends: in_water,
        }
    }

    /// The block-break branch: the smelt rules, the removal and the fire roll. Costs one break.
    fn break_block(&mut self, block: &BlockHit, rng: &mut dyn FnMut(u32) -> u32) -> BlockBreak {
        let mut out = BlockBreak {
            remove: true,
            drop_loot: true,
            fire: false,
            place: None,
            spawn: Vec::new(),
            notify: block.notify,
        };
        if block.notify {
            // Material agi.t: the Java runs its click event and skips the smelt branch.
        } else if self.smelt && block.leaves {
            out.drop_loot = false;
        } else if self.smelt && !block.smelted.is_empty() {
            out.drop_loot = false;
            self.power = 0.0;
            for (i, result) in block.smelted.iter().enumerate() {
                match result {
                    Some((id, _)) if out.place.is_none() && *id != block.block_id => {
                        out.place = Some(i);
                        out.remove = false;
                    }
                    _ => out.spawn.push(i),
                }
            }
        }
        if out.remove {
            // The Java draws nextInt(10) before it checks the flammable material.
            out.fire = rng(10) == 0 && block.flammable;
        }
        self.block_breaks -= 1;
        out
    }
}
