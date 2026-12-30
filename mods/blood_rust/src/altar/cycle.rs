use crate::altar::tank::AltarTank;
use crate::altar::upgrades::Multipliers;
use crate::network::{orb_capacity, Binding, SoulNetwork};
use rekkit_core::inventory::ItemStack;

pub const CYCLE_TICKS: u64 = 100;

const PAUSE_AFTER_CRAFTING: i32 = 500;

pub fn fill_capacity(tier: u8, mult: &Multipliers) -> i32 {
    (orb_capacity(tier) as f32 * mult.orb_capacity) as i32
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recipe {
    pub liquid_required: i32,
    pub can_be_filled: bool,
    pub consumption: i32,
    pub drain: i32,
}

pub struct CycleEnv<'a> {
    pub mult: &'a Multipliers,

    pub tier: u8,

    pub bound_orb: Option<(u8, &'a Binding)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cycle {
    pub active: bool,
    pub progress: i32,
    pub liquid_required: i32,
    pub can_be_filled: bool,
    pub consumption: i32,
    pub drain: i32,
    pub cooldown: i32,
}

impl Default for Cycle {
    fn default() -> Self {
        Self {
            active: false,
            progress: 0,
            liquid_required: 0,
            can_be_filled: false,
            consumption: 0,
            drain: 0,
            cooldown: PAUSE_AFTER_CRAFTING,
        }
    }
}

impl Cycle {
    pub fn due(&self, world_tick: u64) -> bool {
        world_tick.is_multiple_of(CYCLE_TICKS) && (self.active || self.cooldown <= 0)
    }

    pub fn start(&mut self, main: i32, recipe: Option<Recipe>) {
        if main < 1 {
            return;
        }
        if !self.active {
            self.progress = 0;
        }
        match recipe {
            Some(r) => {
                self.active = true;
                self.liquid_required = r.liquid_required;
                self.can_be_filled = r.can_be_filled;
                self.consumption = r.consumption;
                self.drain = r.drain;
            }
            None => self.active = false,
        }
    }

    pub fn tick(
        &mut self,
        slot: &mut Option<ItemStack>,
        tank: &mut AltarTank,
        net: Option<&mut SoulNetwork>,
        env: &CycleEnv<'_>,
        output: &dyn Fn(&ItemStack) -> Option<ItemStack>,
    ) {
        if !self.active {
            if self.cooldown > 0 {
                self.cooldown -= 1;
            }
            return;
        }
        if slot.is_none() {
            return;
        }
        if self.can_be_filled {
            if let Some(net) = net {
                self.fill(tank, net, env);
            }
        } else {
            self.craft(slot, tank, env, output);
        }
    }

    fn rate(&self, env: &CycleEnv<'_>) -> i32 {
        let base = self.consumption as f32;
        let boosted = if env.tier >= 2 {
            base * (1.0 + env.mult.consumption)
        } else {
            base
        };
        boosted as i32
    }

    fn craft(
        &mut self,
        slot: &mut Option<ItemStack>,
        tank: &mut AltarTank,
        env: &CycleEnv<'_>,
        output: &dyn Fn(&ItemStack) -> Option<ItemStack>,
    ) {
        if tank.main >= 1 {
            let Some(stack) = slot.as_ref() else {
                return;
            };
            let total = self.liquid_required * stack.count as i32;

            let taken = self
                .rate(env)
                .min(tank.main)
                .min(total - self.progress)
                .max(0);
            tank.main -= taken;
            self.progress += taken;
            if self.progress >= total {
                let made = output(stack).map(|mut out| {
                    out.count = out.count.saturating_mul(stack.count);
                    out
                });
                *slot = made;
                self.progress = 0;
                self.active = false;
            }
        } else if self.progress > 0 {
            self.progress -= (env.mult.efficiency * self.drain as f32) as i32;
        }
    }

    fn fill(&mut self, tank: &mut AltarTank, net: &mut SoulNetwork, env: &CycleEnv<'_>) {
        let Some((tier, owner)) = env.bound_orb else {
            return;
        };
        if tank.main < 1 {
            return;
        }
        let capacity = fill_capacity(tier, env.mult);
        let sent = self.rate(env).min(tank.main);
        tank.main -= net.add_from_orb(owner.owner, sent, capacity);
    }
}
