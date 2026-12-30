//! The tank as an item (`ItemTankBlock`): what a stack of them holds, and its words.

use rekkit_core::fluid::{FluidStack, FluidTank};

/// Fills `count` tanks like `each` alike with up to `mb` in all. What went in.
pub fn fill(each: &mut FluidTank, count: u32, fluid: &str, mb: u32) -> u32 {
    let share = mb.checked_div(count).unwrap_or(0);
    each.fill(FluidStack::new(fluid, share), true) * count
}

/// Takes up to `mb` in all from `count` tanks like `each`, the same from each. What came out.
pub fn drain(each: &mut FluidTank, count: u32, mb: u32) -> u32 {
    let share = mb.checked_div(count).unwrap_or(0);
    each.drain(share, true).map_or(0, |came| came.amount_mb) * count
}

/// The line under the name of one that holds something: `4000 mB (25%)`.
pub fn line(tank: &FluidTank) -> Option<String> {
    let mb = tank.amount_mb();
    let percent = 100.0 / f64::from(tank.capacity_mb.max(1)) * f64::from(mb);
    // Rounded as `%.0f` does: a half goes up.
    let percent = (percent.max(1.0) + 0.5).floor();
    (mb > 0).then(|| format!("{mb} mB ({percent}%)"))
}

/// Whether the item lists show a tank of this fluid: the original knew no flowing ones.
pub fn listed(fluid: &str) -> bool {
    let name = fluid.split_once(':').map_or(fluid, |(_, name)| name);
    name != "empty" && !name.contains("flowing")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lists_show_still_fluids() {
        assert!(listed("minecraft:lava") && listed("openblocks:xpjuice"));
        assert!(!listed("minecraft:flowing_lava") && !listed("minecraft:empty"));
    }

    fn tank(mb: u32) -> FluidTank {
        crate::xp::tank_fluid::stored("minecraft:water", mb.into(), 16_000)
    }

    #[test]
    fn a_stack_fills_and_drains_alike() {
        let mut each = tank(0);
        assert_eq!(fill(&mut each, 3, "minecraft:water", 1000), 999);
        assert_eq!(each.amount_mb(), 333);
        assert_eq!(fill(&mut each, 3, "minecraft:lava", 1000), 0);
        assert_eq!(fill(&mut each, 64, "minecraft:water", 63), 0);
        assert_eq!(drain(&mut each, 3, 1000), 999);
        assert_eq!(each.contents, None);
        assert_eq!(drain(&mut each, 3, 1000), 0);
    }

    #[test]
    fn says_how_much_it_holds() {
        let line = |mb| line(&tank(mb));
        assert_eq!(line(0), None);
        assert_eq!(line(1).as_deref(), Some("1 mB (1%)"));
        assert_eq!(line(400).as_deref(), Some("400 mB (3%)"));
        assert_eq!(line(1000).as_deref(), Some("1000 mB (6%)"));
        assert_eq!(line(16_000).as_deref(), Some("16000 mB (100%)"));
    }
}
