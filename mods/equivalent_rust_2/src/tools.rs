//! The dark and red matter tools as rules: which job each tool does, the block areas of its
//! modes and actions, the charge bonus to mining speed and the area damage. No engine types.

/// The two matters. Dark tools charge to 2, red tools to 3 (red katar and morning star to 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Matter {
    Dark,
    Red,
}

/// What a tool is for. The katar and morning star are red tools of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    Pickaxe,
    Shovel,
    Axe,
    Hoe,
    Shears,
    Hammer,
    Sword,
    Katar,
    Mace,
}

/// The matter and job of a tool's name without its namespace, or None for anything else.
pub fn of(name: &str) -> Option<(Matter, Job)> {
    match name {
        "red_katar" => return Some((Matter::Red, Job::Katar)),
        "red_morning_star" => return Some((Matter::Red, Job::Mace)),
        _ => {}
    }
    let (matter, job) = name.split_once("_matter_")?;
    let matter = match matter {
        "dark" => Matter::Dark,
        "red" => Matter::Red,
        _ => return None,
    };
    let job = match job {
        "pickaxe" => Job::Pickaxe,
        "shovel" => Job::Shovel,
        "axe" => Job::Axe,
        "hoe" => Job::Hoe,
        "shears" => Job::Shears,
        "hammer" => Job::Hammer,
        "sword" => Job::Sword,
        _ => return None,
    };
    Some((matter, job))
}

/// The side of a block or of a look: 0 down, 1 up, 2 +z, 3 -x, 4 -z, 5 +x, as the original numbers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Down,
    Up,
    South,
    West,
    North,
    East,
}

impl Side {
    /// The side with this index, or None past 5.
    pub fn from_index(index: u8) -> Option<Side> {
        Some(match index {
            0 => Side::Down,
            1 => Side::Up,
            2 => Side::South,
            3 => Side::West,
            4 => Side::North,
            5 => Side::East,
            _ => return None,
        })
    }

    /// The unit step of this side.
    pub fn step(self) -> [i32; 3] {
        match self {
            Side::Down => [0, -1, 0],
            Side::Up => [0, 1, 0],
            Side::South => [0, 0, 1],
            Side::West => [-1, 0, 0],
            Side::North => [0, 0, -1],
            Side::East => [1, 0, 0],
        }
    }

    /// The side of a look, from its yaw and pitch in degrees: beyond 45 degrees up or down it is
    /// vertical, else the horizontal side the yaw faces.
    pub fn of_look(yaw: f32, pitch: f32) -> Side {
        if pitch > 45.0 {
            return Side::Down;
        }
        if pitch < -45.0 {
            return Side::Up;
        }
        let yaw = f64::from(yaw).to_radians();
        let (dx, dz) = (-yaw.sin(), yaw.cos());
        match (dz.abs() >= dx.abs(), dz >= 0.0, dx >= 0.0) {
            (true, true, _) => Side::South,
            (true, false, _) => Side::North,
            (false, _, true) => Side::East,
            (false, _, false) => Side::West,
        }
    }
}

/// Tool mode of a pickaxe or spade (and the mace's tool mode): 0 standard, 1 tall, 2 wide, 3 long.
/// The original keeps it per player in memory, so it is not saved.
pub fn next_tool_mode(mode: u8) -> u8 {
    (mode + 1) % 4
}

/// The chat line the original shows after a tool mode change.
pub fn tool_mode_line(mode: u8) -> &'static str {
    match mode {
        1 => "Tool 3x tall-shot mode active.",
        2 => "Tool 3x wide-shot mode active.",
        3 => "Tool 3x long-shot mode active.",
        _ => "Tool 1x standard mode active.",
    }
}

/// The chat line after a hammer mode change.
pub fn hammer_mode_line(on: bool) -> &'static str {
    if on {
        "Tool Mega-Impact mode."
    } else {
        "Tool Normal-Impact mode."
    }
}

/// The chat line after a sword mode change.
pub fn sword_mode_line(all: bool) -> &'static str {
    if all {
        "Sword Slay-All mode."
    } else {
        "Sword Slay-Aggro mode."
    }
}

/// The two blocks a tool mode also breaks, around a broken block. Tall and wide take the blocks
/// either side of it across one axis; long takes the one and two blocks ahead of the look.
/// `look` is the side looked at and `heading` the horizontal side the player faces.
pub fn mode_neighbours(mode: u8, look: Side, heading: Side) -> [[i32; 3]; 2] {
    let along = |axis: [i32; 3]| [axis, axis.map(|v| -v)];
    let [dx, dy, dz] = look.step();
    let faces_z = matches!(heading, Side::South | Side::North);
    match mode {
        1 if matches!(look, Side::Down | Side::Up) => {
            along(if faces_z { [0, 0, 1] } else { [1, 0, 0] })
        }
        1 => along([0, 1, 0]),
        2 if faces_z => along([1, 0, 0]),
        2 => along([0, 0, 1]),
        3 => [[dx, dy, dz], [2 * dx, 2 * dy, 2 * dz]],
        _ => [[0; 3]; 2],
    }
}

/// Offsets of a spade's square of radius `charge` around a block, shifted by `charge` towards the
/// faces the original shifts it for (2 and 3 along z, 4 and 5 along x; 0 and 1 not at all).
pub fn spade_square(charge: i32, face: u8) -> Vec<[i32; 3]> {
    let shift = match face {
        2 => [0, 0, charge],
        3 => [0, 0, -charge],
        4 => [charge, 0, 0],
        5 => [-charge, 0, 0],
        _ => [0; 3],
    };
    let mut out = Vec::new();
    for dx in -charge..=charge {
        for dz in -charge..=charge {
            out.push([dx + shift[0], 0, dz + shift[2]]);
        }
    }
    out
}

/// Offsets of a hammer's area: the box of `charge` each way, pushed to one side on each axis by
/// the face (the original's ranges per face, 0 to 5, read in `items_tools.md`).
pub fn hammer_box(charge: i32, face: u8) -> Vec<[i32; 3]> {
    // Per axis: the (low, high) multiplier of the box for the faces that push it to one side.
    let axis = |minus: u8, plus: u8| -> (i32, i32) {
        if face == plus {
            (-2 * charge, 0)
        } else if face == minus {
            (0, 2 * charge)
        } else {
            (-charge, charge)
        }
    };
    let (x0, x1) = axis(4, 5);
    let (y0, y1) = axis(0, 1);
    let (z0, z1) = axis(2, 3);
    let mut out = Vec::new();
    for x in x0..=x1 {
        for y in y0..=y1 {
            for z in z0..=z1 {
                out.push([x, y, z]);
            }
        }
    }
    out
}

/// Offsets of an axe's tree area for `charge`: x and z in -2c+1 .. 2c-1, y from -2 to 2c+1.
pub fn tree_box(charge: i32) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    for x in (1 - 2 * charge)..=(2 * charge - 1) {
        for y in -2..=(2 * charge + 1) {
            for z in (1 - 2 * charge)..=(2 * charge - 1) {
                out.push([x, y, z]);
            }
        }
    }
    out
}

/// Offsets of a cube of radius `r` around a point, the centre included.
pub fn cube(r: i32) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    for x in -r..=r {
        for y in -r..=r {
            for z in -r..=r {
                out.push([x, y, z]);
            }
        }
    }
    out
}

/// Offsets of a hoe's tilling area, x and z in -(c*c)-1 .. c*c+1, at one height.
pub fn hoe_area(charge: i32) -> Vec<[i32; 3]> {
    let r = charge * charge + 1;
    let mut out = Vec::new();
    for x in (-r)..=r {
        for z in (-r)..=r {
            out.push([x, 0, z]);
        }
    }
    out
}

/// Offsets of a hammer's mega impact: the eight blocks of the plane of `look` around a block
/// (x and z for a vertical look, x and y for south or north, y and z for west or east).
pub fn mega_plane(look: Side) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    for a in -1..=1 {
        for b in -1..=1 {
            if (a, b) == (0, 0) {
                continue;
            }
            out.push(match look {
                Side::Down | Side::Up => [a, 0, b],
                Side::South | Side::North => [a, b, 0],
                Side::West | Side::East => [0, a, b],
            });
        }
    }
    out
}

/// What a block is made of, as far as a tool's speed asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Rock,
    Wood,
    Earth,
    Other,
}

/// How many times faster a charged tool digs than an uncharged one (`getStrVsBlock`, which Forge's
/// player asks). The uncharged speeds are the items' own `minecraft:tool` components.
pub fn charge_speed(matter: Matter, job: Job, charge: u8, block: Material) -> f32 {
    if charge == 0 {
        return 1.0;
    }
    let c = f32::from(charge);
    let list = match matter {
        Matter::Dark => 14.0,
        Matter::Red => 18.0,
    };
    match (job, block) {
        (Job::Pickaxe | Job::Mace, Material::Rock) => 1.0 + c,
        (Job::Hammer, Material::Rock) => 30.0 / 14.0,
        (Job::Axe | Job::Katar, Material::Wood) => (list + 2.0 * c) / list,
        (Job::Hoe | Job::Katar | Job::Mace, Material::Earth) => (list + 4.0 * c) / list,
        (Job::Mace, _) => (2.0 + 4.0 * c) / 2.0,
        _ => 1.0,
    }
}

/// Area damage of a sword or katar's release: its weapon damage plus 2 per charge. None for a tool
/// without one. The katar's 23 and the swords' 12 (dark) and 14 (red) are the original's.
pub fn area_damage(matter: Matter, job: Job, charge: u8) -> Option<f32> {
    let base = match (job, matter) {
        (Job::Sword, Matter::Dark) => 12.0,
        (Job::Sword, Matter::Red) => 14.0,
        (Job::Katar, _) => 23.0,
        _ => return None,
    };
    Some(base + 2.0 * f32::from(charge))
}

/// The radius of a sword's area after `paid` levels: paid / 1.5 + 2 (the original's double maths).
pub fn sword_radius(paid: u8) -> f64 {
    f64::from(paid) / 1.5 + 2.0
}

/// Fuel of one sword level, a shear and one block of a shear or axe area.
pub const LEVEL_FUEL: i32 = 16;
pub const SHEAR_FUEL: i32 = 10;

/// The shear class by item name: the clone chance per shear, and the divisor of the charge that adds
/// to a sheep's wool (dark shears 1 and 8, red shears 2 and 4, the red katar 3 and 2).
pub fn shear_class(name: &str) -> (u32, u32) {
    match name {
        "red_matter_shears" => (2, 4),
        "red_katar" => (3, 2),
        _ => (1, 8),
    }
}

/// The chance in 100 that a second sheep or mooshroom appears: the class's per shear, times the shears.
pub fn clone_chance(per: u32, shears: u32) -> u32 {
    per * shears
}

/// The wool a sheep drops: 3 or 4 (`roll` 0 or 1), plus the charge over the class's divisor.
pub fn wool_count(roll: u32, charge: u32, div: u32) -> u32 {
    3 + roll + charge / div
}
pub const BLOCK_FUEL: i32 = 1;

/// The most blocks one vein takes. The original's flood fill has no cap; this keeps one tick
/// bounded. shortcut: no cap in the original, raise it if a real vein is cut short.
pub const VEIN_LIMIT: usize = 512;

/// The 26 neighbours of a block, for a vein's flood fill.
pub fn neighbours26() -> Vec<[i32; 3]> {
    cube(1).into_iter().filter(|d| *d != [0; 3]).collect()
}

/// Whether a sword's release hits a living thing: never the player who swings it; with sword mode
/// on every other one, else only the hostile ones (the original's class `yy`, `MobCategory::Monster`).
pub fn sword_hits(all_mode: bool, is_player: bool, monster: bool) -> bool {
    !is_player && (all_mode || monster)
}
