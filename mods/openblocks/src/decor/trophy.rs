//! A trophy block's state (`TileEntityTrophy`).

use super::trophy_kinds::Trophy;

/// The names it is saved under, in a block.
pub const KIND: &str = "trophyIndex";
pub const COOLDOWN: &str = "cooldown";
/// Where an item keeps the name of its kind.
pub const ENTITY: &str = "entity";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub kind: Trophy,
    pub cooldown: i32,
}

impl State {
    /// From saved numbers; one that is not there leaves the default.
    pub fn read(kind: Option<i32>, cooldown: Option<i32>) -> Self {
        Self {
            kind: kind.map_or_else(Trophy::default, Trophy::of),
            cooldown: cooldown.unwrap_or(0).max(0),
        }
    }

    /// Of a block placed from an item: one of no known kind is the default one.
    pub fn placed(entity: Option<&str>, cooldown: Option<i32>) -> Self {
        Self {
            kind: entity.and_then(Trophy::named).unwrap_or_default(),
            cooldown: cooldown.unwrap_or(0).max(0),
        }
    }

    /// One tick later; None when nothing changes.
    pub fn ticked(self) -> Option<Self> {
        (self.cooldown > 0).then(|| Self {
            cooldown: self.cooldown - 1,
            ..self
        })
    }

    /// Whether a click does what the kind does.
    pub fn ready(self) -> bool {
        self.cooldown <= 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_block_is_a_zombie_pigman_that_is_ready() {
        let state = State::read(None, None);
        assert_eq!(state.kind, Trophy::PigZombie);
        assert!(state.ready());
        assert_eq!(State::placed(None, None), state);
        assert_eq!(State::placed(Some("Herobrine"), None), state);
    }

    #[test]
    fn an_item_keeps_its_kind_and_its_cooldown() {
        let state = State::placed(Some("Chicken"), Some(9_000));
        assert_eq!((state.kind, state.cooldown), (Trophy::Chicken, 9_000));
        assert!(!state.ready());
    }

    #[test]
    fn counts_down_to_zero_and_stops() {
        let mut state = State::read(Some(1), Some(2));
        let mut ticks = 0;
        while let Some(next) = state.ticked() {
            state = next;
            ticks += 1;
        }
        assert_eq!((ticks, state.cooldown), (2, 0));
        assert_eq!(state.kind, Trophy::Chicken);
        assert!(State::read(None, Some(-7)).ready());
    }
}
