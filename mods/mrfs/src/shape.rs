use rekkit_core::side::Direction;

const SLOT_LIMIT: u32 = 64;
const MAX_CELLS: usize = 262_144;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Wall,
    DiagonalWall,
    Deflector,
    Tube,
    Cube,
    Sphere,
    Containment,
    AdvancedCube,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldOption {
    Zapper,
    Sponge,
    Dome,
    Breaker,
    DefenceStation,
    MobDefence,
    Jammer,
    Camouflage,
    Fusion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setup {
    pub distance: u32,
    pub strength: u32,
    pub up: u32,
    pub down: u32,
    pub left: u32,
    pub right: u32,
    pub facing: Direction,
    pub dome: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cells {
    pub surface: Vec<[i32; 3]>,
    pub interior: Vec<[i32; 3]>,
}

struct Dims {
    distance: i32,
    strength: i32,
    left: i32,
    right: i32,
    down: i32,
    up: i32,
    dome: bool,
}

struct Frame {
    right: [i32; 3],
    up: [i32; 3],
    normal: [i32; 3],
}

impl Shape {
    pub fn from_item_id(id: &str) -> Option<Self> {
        Some(match id {
            "module_wall" => Self::Wall,
            "module_diagonal_wall" => Self::DiagonalWall,
            "module_deflector" => Self::Deflector,
            "module_tube" => Self::Tube,
            "module_cube" => Self::Cube,
            "module_sphere" => Self::Sphere,
            "module_containment" => Self::Containment,
            "module_advanced_cube" => Self::AdvancedCube,
            _ => return None,
        })
    }

    pub const fn supports_distance(self) -> bool {
        !matches!(self, Self::AdvancedCube)
    }

    pub const fn supports_strength(self) -> bool {
        !matches!(self, Self::Deflector | Self::Cube)
    }

    pub const fn supports_focus(self) -> bool {
        matches!(
            self,
            Self::Wall
                | Self::DiagonalWall
                | Self::Deflector
                | Self::Containment
                | Self::AdvancedCube
        )
    }

    pub const fn accepts(self, option: FieldOption) -> bool {
        use FieldOption::{
            Breaker, Camouflage, DefenceStation, Dome, Fusion, Jammer, MobDefence, Sponge, Zapper,
        };
        match self {
            Self::Wall | Self::DiagonalWall => matches!(option, Breaker | Camouflage | Zapper),
            Self::Deflector => matches!(option, Camouflage | Zapper),
            Self::Tube => matches!(
                option,
                Camouflage | Fusion | Dome | Jammer | Sponge | Breaker | Zapper
            ),
            Self::Cube | Self::Sphere | Self::AdvancedCube => matches!(
                option,
                Camouflage
                    | DefenceStation
                    | Fusion
                    | Dome
                    | Jammer
                    | MobDefence
                    | Sponge
                    | Breaker
            ),
            Self::Containment => matches!(
                option,
                Camouflage | DefenceStation | Fusion | Jammer | MobDefence | Sponge | Breaker
            ),
        }
    }
}

impl Frame {
    fn new(facing: Direction) -> Self {
        let normal = facing.offset();
        let (up, right) = if normal[1] != 0 {
            ([0, 0, -1], [1, 0, 0])
        } else {
            ([0, 1, 0], [-normal[2], 0, normal[0]])
        };
        Self { right, up, normal }
    }

    fn at(&self, a: i32, b: i32, d: i32) -> [i32; 3] {
        let mut p = [0; 3];
        for (i, slot) in p.iter_mut().enumerate() {
            *slot = a * self.right[i] + b * self.up[i] + d * self.normal[i];
        }
        p
    }
}

fn capped(value: u32) -> i32 {
    value.min(SLOT_LIMIT) as i32
}

pub fn cells(shape: Shape, setup: &Setup) -> Cells {
    let frame = Frame::new(setup.facing);
    let dims = Dims {
        distance: capped(setup.distance),
        strength: capped(setup.strength),
        left: capped(setup.left),
        right: capped(setup.right),
        down: capped(setup.down),
        up: capped(setup.up),
        dome: setup.dome,
    };
    let mut out = Cells::default();
    match shape {
        Shape::Wall => wall(&mut out, &frame, &dims),
        Shape::DiagonalWall => diagonal_wall(&mut out, &frame, &dims),
        Shape::Deflector => deflector(&mut out, &frame, &dims),
        Shape::Tube => tube(&mut out, &frame, &dims),
        Shape::Cube => cube(&mut out, &dims),
        Shape::Sphere => sphere(&mut out, &dims),
        Shape::Containment => containment(&mut out, &frame, &dims),
        Shape::AdvancedCube => advanced_cube(&mut out, &frame, &dims),
    }
    let surface = tidy(out.surface, MAX_CELLS);
    let room = MAX_CELLS.saturating_sub(surface.len());
    Cells {
        surface,
        interior: tidy(out.interior, room),
    }
}

fn wall(out: &mut Cells, f: &Frame, g: &Dims) {
    for k in 1..=g.strength + 1 {
        let d = g.distance + k;
        for a in -g.left..=g.right {
            for b in -g.down..=g.up {
                if a == 0 || b == 0 {
                    out.surface.push(f.at(a, b, d));
                }
            }
        }
    }
}

fn diagonal_wall(out: &mut Cells, f: &Frame, g: &Dims) {
    let quadrants = [
        (g.right, g.up, 1, 1),
        (g.left, g.up, -1, 1),
        (g.right, g.down, 1, -1),
        (g.left, g.down, -1, -1),
    ];
    for k in 1..=g.strength + 1 {
        let d = g.distance + k;
        for (across, along, sa, sb) in quadrants {
            if across == 0 || along == 0 {
                continue;
            }
            for x in 0..=across {
                for y in 0..=along {
                    if (x - y).abs() <= 1 {
                        out.surface.push(f.at(sa * x, sb * y, d));
                    }
                }
            }
        }
    }
}

fn deflector(out: &mut Cells, f: &Frame, g: &Dims) {
    let d = g.distance + 1;
    for a in -g.left..=g.right {
        for b in -g.down..=g.up {
            out.surface.push(f.at(a, b, d));
        }
    }
}

fn tube(out: &mut Cells, f: &Frame, g: &Dims) {
    let w = g.distance + 2;
    let (lo, hi) = if g.dome {
        (0, g.strength)
    } else {
        (-g.strength, g.strength)
    };
    for d in lo..=hi {
        for a in -w..=w {
            for b in -w..=w {
                let p = f.at(a, b, d);
                if a.abs() == w || b.abs() == w {
                    out.surface.push(p);
                } else {
                    out.interior.push(p);
                }
            }
        }
    }
}

fn cube(out: &mut Cells, g: &Dims) {
    let r = g.distance + 4;
    for x in -r..=r {
        for y in -r..=r {
            if g.dome && y < 0 {
                continue;
            }
            for z in -r..=r {
                let p = [x, y, z];
                if x.abs() == r || y.abs() == r || z.abs() == r {
                    out.surface.push(p);
                } else {
                    out.interior.push(p);
                }
            }
        }
    }
}

fn sphere(out: &mut Cells, g: &Dims) {
    let r = g.distance + 4;
    let shell = g.strength + 1;
    for x in -r..=r {
        for y in -r..=r {
            if g.dome && y < 0 {
                continue;
            }
            for z in -r..=r {
                let n = x * x + y * y + z * z;
                let dist = (n as f64).sqrt().round() as i32;
                if dist > r {
                    continue;
                }
                let p = [x, y, z];
                if dist > r - shell {
                    out.surface.push(p);
                } else {
                    out.interior.push(p);
                }
            }
        }
    }
}

fn containment(out: &mut Cells, f: &Frame, g: &Dims) {
    let (l, r, dn, u) = (g.left, g.right, g.down, g.up);
    let top = g.strength + 1;
    for t in 0..=top {
        let d = g.distance + 1 + t;
        for a in -l..=r {
            for b in -dn..=u {
                let p = f.at(a, b, d);
                let end = t == 0 || t == top;
                let edge = a == -l || a == r || b == -dn || b == u;
                if end || edge {
                    out.surface.push(p);
                } else {
                    out.interior.push(p);
                }
            }
        }
    }
}

fn advanced_cube(out: &mut Cells, f: &Frame, g: &Dims) {
    let top = g.strength + 2;
    for t in 0..=top {
        let d = t - 1;
        for a in -g.left..=g.right {
            for b in -g.down..=g.up {
                let p = f.at(a, b, d);
                let end = t == 0 || t == top;
                let edge = a == -g.left || a == g.right || b == -g.down || b == g.up;
                if !(end || edge) {
                    out.interior.push(p);
                } else if !(g.dome && d < 0) {
                    out.surface.push(p);
                }
            }
        }
    }
}

fn tidy(mut list: Vec<[i32; 3]>, limit: usize) -> Vec<[i32; 3]> {
    list.retain(|p| *p != [0, 0, 0]);
    list.sort_unstable_by_key(|p| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2], *p));
    list.dedup();
    list.truncate(limit);
    list
}
