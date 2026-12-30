pub const TOUCH_DAMAGE: f32 = 1.0;

pub const POISON_TICKS: i32 = 140;

pub const FIRE_TICKS: i32 = 140;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spike {
    Plain,
    Poison,
    Flammable,
}

impl Spike {
    pub const ALL: [Spike; 3] = [Spike::Plain, Spike::Poison, Spike::Flammable];

    pub const fn meta(self) -> u8 {
        self as u8
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    pub damage: f32,

    pub poison: Option<i32>,

    pub fire: Option<i32>,
}

pub const fn touch(spike: Spike) -> Touch {
    let hurt = Touch {
        damage: TOUCH_DAMAGE,
        poison: None,
        fire: None,
    };
    match spike {
        Spike::Plain => hurt,
        Spike::Poison => Touch {
            poison: Some(POISON_TICKS),
            ..hurt
        },
        Spike::Flammable => Touch {
            fire: Some(FIRE_TICKS),
            ..hurt
        },
    }
}

pub fn supported(solid: [bool; 6], piston: [bool; 6]) -> bool {
    solid.into_iter().chain(piston).any(|held| held)
}
