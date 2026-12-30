//! What four of the trophies give (`ItemDropBehavior`).

use super::trophy_kinds::Trophy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gift {
    pub item: &'static str,
    pub sound: Option<&'static str>,
}

/// The ticks nobody can pick it up for (`Entity.entityDropItem`).
pub const DELAY: u32 = 10;

pub fn gift(kind: Trophy) -> Option<Gift> {
    let (item, sound) = match kind {
        Trophy::Chicken => ("minecraft:egg", Some("minecraft:entity.chicken.egg")),
        Trophy::Cow => ("minecraft:leather", None),
        Trophy::PigZombie => ("minecraft:gold_nugget", None),
        Trophy::Pig => ("minecraft:porkchop", None),
        _ => return None,
    };
    Some(Gift { item, sound })
}

#[cfg(test)]
mod tests {
    use super::super::trophy_kinds::Behaviour;
    use super::*;

    #[test]
    fn whoever_drops_has_a_gift() {
        for kind in Trophy::all() {
            let drops = kind.behaviour() == Behaviour::Drop;
            assert_eq!(gift(kind).is_some(), drops, "{kind:?}");
        }
    }
}
