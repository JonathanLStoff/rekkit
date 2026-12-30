pub const PICKAXE_BLOCK_LP: i32 = 5;

pub const AREA_LP: i32 = 10_000;

pub const TOOL_INTERVAL: i64 = 200;
pub const TOOL_INTERVAL_LP: i32 = 20;

pub const BLADE_HIT_LP: i32 = 50;
pub const BLADE_INTERVAL: i64 = 100;
pub const BLADE_INTERVAL_LP: i32 = 50;

pub const WEAKNESS_TICKS: i32 = 60;
pub const WEAKNESS_AMPLIFIER: i32 = 2;

pub const MINES_ABOVE: f32 = 1.1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    Cube,

    Column,
}

impl Area {
    pub fn offsets(self) -> Vec<[i32; 3]> {
        let (low, high) = match self {
            Area::Cube => (-5, 5),
            Area::Column => (0, 10),
        };
        let mut out = Vec::new();
        for dx in -5..=5 {
            for dy in low..=high {
                for dz in -5..=5 {
                    out.push([dx, dy, dz]);
                }
            }
        }
        out
    }
}

pub fn mines(speed: f32) -> bool {
    speed > MINES_ABOVE
}

pub fn switch_delay(time: i64, interval: i64) -> i64 {
    (time - 1).rem_euclid(interval)
}

pub fn due(time: i64, delay: i64, interval: i64) -> bool {
    time.rem_euclid(interval) == delay
}
