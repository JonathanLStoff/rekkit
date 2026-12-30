use crate::network::{orb_capacity, Binding, SoulNetwork};

pub const RS_POWER_OUTPUT: u8 = 5;

pub fn level(network: &SoulNetwork, bound_orb: Option<(u8, &Binding)>) -> u8 {
    let Some((tier, binding)) = bound_orb else {
        return 0;
    };
    let current = i64::from(network.lp(binding.owner));
    let max = i64::from(orb_capacity(tier));
    (current * 15 / max).clamp(0, 15) as u8
}
