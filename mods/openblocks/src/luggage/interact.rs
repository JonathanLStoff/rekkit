//! What a click on a luggage does (`EntityLuggage.interact`).

/// What the player holds in the main hand, as far as the luggage cares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// A name tag that carries a name.
    Name,
    /// A name tag without one: it does nothing, and opens nothing either.
    BlankTag,
    Lead,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    /// The game's own: a tag names it, a lead ties it or comes off.
    Game,
    Nothing,
    Open,
    PickUp,
}

/// The lead it is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leash {
    None,
    /// This player's.
    Mine,
    Other,
}

/// `owner` tells whether the player owns it: the game ties a tamed animal for nobody else
/// (`EntityLiving.interactFirst`).
pub fn click(held: Held, sneaks: bool, leash: Leash, owner: bool) -> Click {
    match held {
        _ if leash == Leash::Mine => Click::Game,
        Held::Lead if leash == Leash::None && owner => Click::Game,
        Held::Name => Click::Game,
        Held::BlankTag => Click::Nothing,
        _ if sneaks => Click::PickUp,
        _ => Click::Open,
    }
}

/// The pitch of both sounds for a roll from 0 to 1.
pub fn pitch(roll: f32) -> f32 {
    roll * 0.1 + 0.9
}

/// Particles of a sneak click.
pub const SPARKS: usize = 50;

/// Where a particle starts, beside the feet and above, for two rolls from 0 to 1. The original
/// starts at the middle and goes to one side only.
pub fn spark([x, y, z]: [f64; 3], [width, height]: [f64; 2], rolls: [f64; 2]) -> [f64; 3] {
    [x + width * rolls[0], y + height, z + width * rolls[1]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_tag_opens_nothing() {
        assert_eq!(click(Held::Name, false, Leash::None, true), Click::Game);
        assert_eq!(click(Held::Name, true, Leash::None, false), Click::Game);
        assert_eq!(
            click(Held::BlankTag, true, Leash::None, true),
            Click::Nothing
        );
    }

    #[test]
    fn sneaking_picks_up() {
        assert_eq!(click(Held::Other, false, Leash::None, true), Click::Open);
        assert_eq!(click(Held::Other, true, Leash::None, true), Click::PickUp);
    }

    #[test]
    fn a_lead_goes_on_and_comes_off() {
        assert_eq!(click(Held::Lead, false, Leash::None, true), Click::Game);
        assert_eq!(click(Held::Lead, false, Leash::Other, true), Click::Open);
        assert_eq!(click(Held::Other, false, Leash::Mine, true), Click::Game);
    }

    #[test]
    fn a_stranger_with_a_lead_ties_nothing() {
        assert_eq!(click(Held::Lead, false, Leash::None, false), Click::Open);
        assert_eq!(click(Held::Lead, true, Leash::None, false), Click::PickUp);
    }

    #[test]
    fn sparks_start_on_top() {
        let at = spark([1.0, 2.0, 3.0], [0.5, 0.5], [1.0, 0.0]);
        assert_eq!(at, [1.5, 2.5, 3.0]);
    }
}
