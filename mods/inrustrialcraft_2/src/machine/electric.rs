//! `TileEntityElectricMachine#g` (the tick) and the operation it drives. The hooks own the item
//! slots, recipes, batteries and the scrap roll, and answer through `Work`.

use serde::{Deserialize, Serialize};

use super::upgrades::{rescale_progress, Rates};
use super::{Kind, Sound};
use crate::energy::Buffer;
use crate::Stack;

/// What the hooks do with the slots and recipes.
pub trait Work {
    /// `canOperate()`: there is an input with a result and the output takes it.
    fn can_operate(&mut self) -> bool;
    /// `operate()`: consume the input and add the result to the output.
    fn operate(&mut self);
    /// `provideEnergy()`: discharge the charge slot into at most `room` EU of `tier`. Returns
    /// the EU given; the single-use battery gives its full buffer whatever the room.
    fn refill(&mut self, room: i32, tier: i32) -> i32;
}

/// What one tick changed that the hooks must act on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Done {
    /// `setActive` must run (the lit model).
    pub active_changed: bool,
    /// `d()` must run; the hook then calls `Machine::apply_rates` with fresh `Rates`.
    pub inventory_changed: bool,
    /// The loop sound. A tick can send two events (finish, then start); the later one is kept.
    pub sound: Option<Sound>,
}

/// The saved state of one electric machine. Its energy is in the `Buffer`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Machine {
    /// Ticks done of the current operation (`progress`, saved).
    pub progress: i32,
    /// `getActive()`. Saved, as the hooks read the state back for every tick.
    pub active: bool,
    /// The operation length last applied; 0 means the kind's default.
    pub length: i32,
}

impl Machine {
    /// The progress part of `setOverclockRates`: rescale from the length last applied, then
    /// record the new one.
    pub fn apply_rates(&mut self, kind: Kind, rates: &Rates) {
        let old = if self.length > 0 {
            self.length
        } else {
            kind.length()
        };
        self.progress = rescale_progress(self.progress, old, rates.length);
        self.length = rates.length;
    }

    /// `TileEntityElectricMachine#g`, one server tick, in the Java's order.
    pub fn tick(
        &mut self,
        kind: Kind,
        buffer: &mut Buffer,
        rates: &Rates,
        work: &mut dyn Work,
    ) -> Done {
        buffer.capacity = rates.capacity;
        buffer.max_in = rates.max_in;
        let mut done = Done::default();
        let eu = rates.eu_per_tick;

        // 1 and 2: refill only when the buffer cannot cover one full operation.
        let mut can = work.can_operate();
        if i64::from(buffer.energy) <= i64::from(eu) * i64::from(rates.length) && can {
            let given = work.refill(buffer.demand().max(0), rates.tier);
            buffer.energy = buffer.energy.saturating_add(given);
            done.inventory_changed = given > 0;
        }

        // 3 and 4: a finished operation runs `operate` and stops the loop.
        let mut active = self.active;
        if self.progress >= rates.length {
            if work.can_operate() {
                work.operate();
            }
            done.inventory_changed = true;
            self.progress = 0;
            active = false;
            done.sound = Some(Sound::Finish);
        }

        // 5 to 8: interrupt, start or idle.
        can = work.can_operate();
        if active && self.progress != 0 {
            if !can || buffer.energy < eu {
                if !can {
                    self.progress = 0;
                }
                active = false;
                done.sound = Some(if kind.interrupt_sound().is_some() {
                    Sound::Interrupt
                } else {
                    Sound::Finish
                });
            }
        } else if can && buffer.energy >= eu {
            active = true;
            done.sound = Some(Sound::Start);
        } else if !can {
            self.progress = 0;
        }

        // 9: one tick of work costs `eu`.
        if active {
            self.progress += 1;
            buffer.energy -= eu;
        }

        // 10: the lit model follows `active`.
        done.active_changed = active != self.active;
        self.active = active;
        done
    }
}

/// `canOperate`'s output test: an empty slot takes anything; otherwise the same stack must fit
/// under its max stack size.
pub fn output_fits(slot: Option<&Stack>, result: &Stack) -> bool {
    match slot {
        None => true,
        Some(s) => {
            s.item_id == result.item_id
                && s.damage == result.damage
                && s.extra == result.extra
                && s.count.saturating_add(result.count) <= s.max_stack_size
        }
    }
}

/// `operate`'s output step: an empty slot takes the result; otherwise its count grows.
pub fn add_output(slot: &mut Option<Stack>, result: &Stack) {
    match slot {
        Some(s) => s.count = s.count.saturating_add(result.count),
        None => *slot = Some(result.clone()),
    }
}

/// `recycleChance()`: one input in this many gives scrap.
pub const RECYCLE_CHANCE: u32 = 8;

/// The recycler's roll (`nextInt(8) == 0`). `random` is any uniform number. The roll is made
/// even for a blacklisted input, which then never gives scrap.
pub const fn recycler_yields_scrap(random: u32, blacklisted: bool) -> bool {
    !blacklisted && random.is_multiple_of(RECYCLE_CHANCE)
}

/// The snowball the compressor makes with a pump beside it (`up.aD`).
pub const SNOW_ID: &str = "minecraft:snowball";

/// With a valid pump and nothing to press, the compressor asks only that the output takes a snowball.
pub fn pump_output_fits(slot: Option<&Stack>) -> bool {
    output_fits(slot, &Stack::new(SNOW_ID, 1))
}
