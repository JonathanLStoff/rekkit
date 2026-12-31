#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    Name,
    BlankTag,
    Lead,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Game,
    Nothing,
    Open,
    PickUp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leash {
    None,
    Mine,
    Other,
}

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

pub fn pitch(roll: f32) -> f32 {
    roll * 0.1 + 0.9
}

pub const SPARKS: usize = 50;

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
