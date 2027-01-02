pub const DECAY_BLOCK: &str = "mystcraft:unstable";
pub const LIGHT: u8 = 0;
pub const TICK_RATE: u32 = 100;
pub const AIR_DIFFICULTY: u32 = 20;
pub const BLACK_DECAY_ROLL: u32 = 50;
pub const BLACK_CORRUPT_ROLL: u32 = 10;
pub const SIX: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

pub struct Handler {
    pub name: &'static str,
    pub meta: u8,
    pub texture: u8,
    pub hardness: f32,
    pub blast: f32,
}

pub const HANDLERS: [Handler; 6] = [
    Handler {
        name: "black",
        meta: 0,
        texture: 32,
        hardness: 0.5,
        blast: 2.5,
    },
    Handler {
        name: "red",
        meta: 1,
        texture: 33,
        hardness: 1.0,
        blast: 10.0,
    },
    Handler {
        name: "basic",
        meta: 2,
        texture: 34,
        hardness: 0.5,
        blast: 2.5,
    },
    Handler {
        name: "blue",
        meta: 3,
        texture: 35,
        hardness: 5.0,
        blast: 2.0,
    },
    Handler {
        name: "purple",
        meta: 4,
        texture: 36,
        hardness: 50.0,
        blast: 100.0,
    },
    Handler {
        name: "white",
        meta: 6,
        texture: 38,
        hardness: 50.0,
        blast: 100.0,
    },
];

pub fn handler(meta: u8) -> &'static Handler {
    HANDLERS
        .iter()
        .find(|handler| handler.meta == meta)
        .unwrap_or(&HANDLERS[0])
}

pub fn kind_name(meta: u8) -> &'static str {
    HANDLERS
        .iter()
        .find(|handler| handler.meta == meta)
        .map_or("unknown", |handler| handler.name)
}

#[derive(Clone, Copy)]
pub struct Neighbour {
    pub air: bool,
    pub decay: bool,
    pub solid: bool,
    pub tile: bool,
    pub replaceable: bool,
    pub hardness: f32,
    pub blast: f32,
}

impl Neighbour {
    pub fn convertible(&self) -> bool {
        self.air || (!self.decay && !self.tile && self.hardness >= 0.0)
    }

    pub fn clearable(&self) -> bool {
        !self.air && (self.convertible() || self.replaceable)
    }
}

pub fn spread_difficulty(meta: u8, neighbour: Neighbour) -> Option<u32> {
    let scale = |value: f32| value.clamp(0.0, 1000.0);
    Some(match meta {
        1 if neighbour.air => AIR_DIFFICULTY,
        1 => scale(neighbour.blast).max(1.0) as u32,
        3 if neighbour.air => AIR_DIFFICULTY,
        3 => (scale(neighbour.hardness).floor() * 2.0).clamp(1.0, 1000.0) as u32,
        4 if neighbour.air => 8,
        4 if neighbour.decay => 5,
        4 if neighbour.solid => 3,
        4 => ((scale(neighbour.hardness) * 2.0 + scale(neighbour.blast))
            .floor()
            .max(1.0)
            * 10.0)
            .clamp(0.0, 1000.0) as u32,
        6 if neighbour.air => 50,
        6 if neighbour.solid => 1,
        _ => return None,
    })
}
