#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Potion {
    Toxin,
    Virus,
    FrostBite,
}

pub const POISON_DAMAGE: f32 = 1.0;

pub const FROST_BLOCK_DAMAGE: f32 = 2.0;

pub const FROST_KILL_BELOW: f32 = 6.0;

pub const KILL_DAMAGE: f32 = 999_999_999.0;

pub const SPREAD_RANGE: f64 = 13.0;

impl Potion {
    #[must_use]
    pub const fn period(self) -> i32 {
        match self {
            Self::Toxin | Self::Virus => 40,
            Self::FrostBite => 20,
        }
    }

    #[must_use]
    pub const fn acts_at(self, duration: i32) -> bool {
        duration % self.period() == 0
    }
}

#[must_use]
pub const fn poison_damage(mutant: bool) -> f32 {
    if mutant {
        0.0
    } else {
        POISON_DAMAGE
    }
}

#[must_use]
pub fn frost_exhaustion(amplifier: i32) -> f32 {
    3.0 * (amplifier + 1) as f32
}

#[must_use]
pub fn frost_kills(health: f32) -> bool {
    health < FROST_KILL_BELOW
}

#[must_use]
pub const fn spreads(protected: bool) -> bool {
    !protected
}

#[must_use]
pub fn spread_box(center: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    (
        center.map(|c| c - SPREAD_RANGE),
        center.map(|c| c + SPREAD_RANGE),
    )
}

#[must_use]
pub fn swapped_kind(kind: &str) -> Option<&'static str> {
    match kind {
        "minecraft:pig" => Some("minecraft:zombified_piglin"),
        "minecraft:villager" => Some("minecraft:zombie"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toxin_and_virus_act_every_40_ticks() {
        assert!(Potion::Toxin.acts_at(80));
        assert!(!Potion::Virus.acts_at(41));
    }

    #[test]
    fn frost_bite_acts_every_20_ticks() {
        assert!(Potion::FrostBite.acts_at(20));
        assert!(!Potion::FrostBite.acts_at(30));
    }

    #[test]
    fn mutants_take_no_poison() {
        assert_eq!(poison_damage(true), 0.0);
        assert_eq!(poison_damage(false), POISON_DAMAGE);
    }

    #[test]
    fn frost_bite_exhaustion_and_kill_threshold() {
        assert_eq!(frost_exhaustion(0), 3.0);
        assert_eq!(frost_exhaustion(1), 6.0);
        assert!(frost_kills(5.9));
        assert!(!frost_kills(6.0));
    }

    #[test]
    fn spread_only_when_not_protected() {
        assert!(spreads(false));
        assert!(!spreads(true));
    }

    #[test]
    fn spread_box_and_swaps() {
        assert_eq!(
            spread_box([1.0, 2.0, 3.0]),
            ([-12.0, -11.0, -10.0], [14.0, 15.0, 16.0])
        );
        assert_eq!(
            swapped_kind("minecraft:pig"),
            Some("minecraft:zombified_piglin")
        );
        assert_eq!(swapped_kind("minecraft:cow"), None);
    }
}
