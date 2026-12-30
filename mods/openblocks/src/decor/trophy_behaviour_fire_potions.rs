//! What the blaze, the cave spider and the witch do to who clicks them (`BlazeBehavior`,
//! `CaveSpiderBehavior`, `WitchBehavior`).

use super::trophy_kinds::Trophy;

/// The ticks the blaze's fire burns.
pub const BURNS: i32 = 80;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Potion {
    pub effect: &'static str,
    pub ticks: i32,
    pub amplifier: i32,
    /// The line it says.
    pub says: Option<&'static str>,
}

pub fn potion(kind: Trophy) -> Option<Potion> {
    match kind {
        Trophy::CaveSpider => Some(Potion {
            effect: "minecraft:poison",
            ticks: 200,
            amplifier: 3,
            says: None,
        }),
        Trophy::Witch => Some(Potion {
            effect: "minecraft:blindness",
            ticks: 70,
            amplifier: 1,
            says: Some("openblocks.misc.get_witched"),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::super::trophy_kinds::Behaviour;
    use super::*;

    #[test]
    fn all_but_the_blaze_have_a_potion() {
        for kind in Trophy::all().filter(|kind| kind.behaviour() == Behaviour::FirePotions) {
            assert_eq!(potion(kind).is_none(), kind == Trophy::Blaze);
        }
    }
}
