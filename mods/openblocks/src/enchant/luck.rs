//! Bad luck of the Flim Flam enchantment (`FlimFlamEnchantmentsHandler`): what a hit between two
//! players costs, and how probable a prank is.

pub const ID: &str = "openblocks:flim_flam";
/// Below it a hit brings a prank at once.
const FORCES: i32 = -30;
const SIDES: i32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unlucky {
    Attacker,
    Victim,
}

/// Who is unlucky after a hit, and how many rolls it costs: `tool` is the level of what the
/// attacker holds, `armour` the levels of all the victim wears.
pub fn unlucky(tool: u32, armour: u32) -> Option<(Unlucky, u32)> {
    let armour = armour / 3;
    match armour.checked_sub(tool) {
        Some(0) => None,
        Some(rolls) => Some((Unlucky::Attacker, rolls)),
        None => Some((Unlucky::Victim, tool - armour)),
    }
}

/// The rolls of one hit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rolls {
    total: i32,
    /// One of them was the highest.
    highest: bool,
}

impl Rolls {
    /// `below` gives a number from 0 to under the one it is asked for.
    pub fn roll(count: u32, mut below: impl FnMut(i32) -> i32) -> Self {
        let mut rolls = Self::default();
        for _ in 0..count {
            let roll = below(SIDES) + 1;
            rolls.highest |= roll == SIDES;
            rolls.total = rolls.total.saturating_add(roll);
        }
        rolls
    }

    /// The luck after them, and whether they bring a prank at once.
    pub fn take_from(self, luck: i32) -> (i32, bool) {
        let luck = luck.saturating_sub(self.total);
        (luck, self.highest || luck < FORCES)
    }
}

/// How probable a prank is when it is looked for, 0 to below 0.75.
pub fn probability(luck: i32) -> f64 {
    1.5 * ((f64::from(luck) / 250.0).atan() / std::f64::consts::PI).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rolls(of: &[i32]) -> Rolls {
        let mut of = of.iter();
        Rolls::roll(of.len() as u32, |sides| {
            assert_eq!(sides, 20);
            of.next().unwrap() - 1
        })
    }

    #[test]
    fn the_better_protected_is_not_the_unlucky_one() {
        assert_eq!(unlucky(0, 9), Some((Unlucky::Attacker, 3)));
        assert_eq!(unlucky(1, 16), Some((Unlucky::Attacker, 4)));
        assert_eq!(unlucky(3, 8), Some((Unlucky::Victim, 1)));
        assert_eq!(unlucky(4, 0), Some((Unlucky::Victim, 4)));
        assert_eq!(unlucky(1, 5), None);
        assert_eq!(unlucky(0, 2), None);
    }

    #[test]
    fn each_roll_is_taken_off() {
        assert_eq!(rolls(&[1, 19, 7]).take_from(100), (73, false));
        assert_eq!(rolls(&[]).take_from(5), (5, false));
        assert_eq!(rolls(&[5]).take_from(i32::MIN), (i32::MIN, true));
    }

    #[test]
    fn a_twenty_or_very_bad_luck_forces_a_prank() {
        assert_eq!(rolls(&[20]).take_from(100), (80, true));
        assert_eq!(rolls(&[1, 20, 1]).take_from(1000), (978, true));
        assert_eq!(rolls(&[10]).take_from(-20), (-30, false));
        assert_eq!(rolls(&[11]).take_from(-20), (-31, true));
    }

    #[test]
    fn worse_luck_is_more_probable() {
        let percent = |luck| (probability(luck) * 1000.0).round() / 10.0;
        let expected = [
            (0, 0.0),
            (-30, 5.7),
            (30, 5.7),
            (-100, 18.2),
            (-250, 37.5),
            (-500, 52.9),
            (-1000, 63.3),
        ];
        for (luck, chance) in expected {
            assert_eq!(percent(luck), chance, "luck {luck}");
        }
        assert!(probability(i32::MIN) < 0.75);
    }
}
