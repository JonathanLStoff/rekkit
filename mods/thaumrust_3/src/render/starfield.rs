use rekkit_core::side::Direction;

pub const LAYERS: usize = 16;

pub const TINT_SEED: i64 = 31100;

pub const TUNNEL_LAYERS: [f32; 2] = [0.0, 1.0];
pub const FIELD_LAYERS: [f32; 2] = [1.0, LAYERS as f32];

pub const SIGHT: f64 = 64.0;

const NEAR: f32 = 0.05;

pub const DATA_LEN: usize = 4 * (1 + 4 * LAYERS);

pub const EDGE_SPARKLE: i32 = 2;
pub const BLOCK_SPARKLE: i32 = 5;

pub const FRESH_TICKS: u64 = 5;

pub const SIDES: [Direction; 6] = [
    Direction::Down,
    Direction::Up,
    Direction::North,
    Direction::South,
    Direction::West,
    Direction::East,
];

#[derive(Debug, Clone, Copy, PartialEq)]
struct Layer {
    depth: f32,
    scale: f32,
    degrees: f32,
    tint: [f32; 3],
}

fn layers(mut draw: impl FnMut() -> f32) -> [Layer; LAYERS] {
    std::array::from_fn(|i| {
        let (depth, scale, bright) = match i {
            0 => (65.0, 0.125, 0.1),
            _ => {
                let depth = (LAYERS - i) as f32;
                let scale = if i == 1 { 0.5 } else { 0.0625 };
                (depth, scale, 1.0 / (depth + 1.0))
            }
        };
        let drawn = [0.1, 0.4, 0.5].map(|least| draw() * 0.5 + least);
        let tint = if i == 0 { [1.0; 3] } else { drawn };
        Layer {
            depth,
            scale,
            degrees: ((i * i * 4321 + i * 9) * 2) as f32,
            tint: tint.map(|part| part * bright),
        }
    })
}

const fn plane(axis: usize) -> [usize; 2] {
    match axis {
        0 => [2, 1],
        1 => [0, 2],
        _ => [0, 1],
    }
}

pub fn shader_data(
    camera: [f64; 3],
    look: [f32; 3],
    millis: u128,
    draw: impl FnMut() -> f32,
) -> Vec<f32> {
    let drift = (millis % 700_000) as f64 / 250_000.0;
    let mut data = Vec::with_capacity(DATA_LEN);
    data.extend(look.map(|part| part * NEAR));
    data.push(0.0);
    for layer in layers(draw) {
        let (sin, cos) = f64::from(layer.degrees).to_radians().sin_cos();
        data.extend([layer.depth, layer.scale, cos as f32, sin as f32]);
        data.extend(layer.tint);
        data.push(0.0);
        for axis in 0..3 {
            let [s, t] = plane(axis).map(|along| -camera[along] - 0.5);
            let scale = f64::from(layer.scale);
            let u = scale * (0.5 + cos * s - sin * t);
            let v = drift + scale * (0.5 + sin * s + cos * t);
            data.extend([u, v].map(|part| part.rem_euclid(1.0) as f32));
        }
        data.extend([0.0; 2]);
    }
    data
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    pub corners: [[f64; 3]; 4],

    pub normal: Direction,
}

fn axis(side: Direction) -> usize {
    side.offset()
        .iter()
        .position(|&part| part != 0)
        .unwrap_or(1)
}

pub fn axis_color(normal: Direction) -> u32 {
    [0xFFFF_0000, 0xFF00_FF00, 0xFF00_00FF][axis(normal)]
}

impl Face {
    fn new(pos: [i32; 3], normal: Direction, out: f64, rect: [f64; 4]) -> Self {
        let n = normal.offset().map(f64::from);

        let up = match normal {
            Direction::Up => [0.0, 0.0, -1.0],
            Direction::Down => [0.0, 0.0, 1.0],
            _ => [0.0, 1.0, 0.0],
        };
        let right: [f64; 3] = std::array::from_fn(|i| {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            up[j] * n[k] - up[k] * n[j]
        });
        let [left, top, right_end, bottom] = rect.map(|edge| edge / 16.0 - 0.5);
        let corner = |x: f64, y: f64| {
            std::array::from_fn(|i| {
                f64::from(pos[i]) + 0.5 + n[i] * (out - 0.5) + right[i] * x - up[i] * y
            })
        };
        Self {
            corners: [
                corner(left, top),
                corner(left, bottom),
                corner(right_end, bottom),
                corner(right_end, top),
            ],
            normal,
        }
    }

    fn middle(&self) -> [f64; 3] {
        std::array::from_fn(|i| (self.corners[0][i] + self.corners[2][i]) / 2.0)
    }

    pub fn distance(&self, eye: [f64; 3]) -> f64 {
        let middle = self.middle();
        let squares = (0..3).map(|i| (middle[i] - eye[i]).powi(2));
        squares.sum::<f64>().sqrt()
    }

    pub fn seen_from(&self, eye: [f64; 3]) -> bool {
        let n = self.normal.offset();
        let front: f64 = (0..3)
            .map(|i| (eye[i] - self.corners[0][i]) * f64::from(n[i]))
            .sum();
        front > 0.0 && self.distance(eye) <= SIGHT
    }
}

pub fn seen(faces: impl Iterator<Item = Face>, eye: [f64; 3], most: usize) -> Vec<Face> {
    let mut seen: Vec<Face> = faces.filter(|face| face.seen_from(eye)).collect();
    if seen.len() > most {
        seen.sort_by(|a, b| a.distance(eye).total_cmp(&b.distance(eye)));
        seen.truncate(most);
    }
    seen
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Neighbour {
    pub solid: bool,
    pub hole: bool,
}

pub fn hole_faces(pos: [i32; 3], around: [Neighbour; 6]) -> Vec<Face> {
    let walls = SIDES.into_iter().zip(around);
    let walls = walls.filter(|(_, next)| next.solid && !next.hole);
    walls
        .map(|(side, _)| Face::new(pos, side.opposite(), 0.001, [0.0, 0.0, 16.0, 16.0]))
        .collect()
}

const OPENING: [[f64; 4]; 5] = [
    [6.0, 3.0, 10.0, 4.0],
    [5.0, 4.0, 11.0, 6.0],
    [4.0, 6.0, 12.0, 10.0],
    [5.0, 10.0, 11.0, 12.0],
    [6.0, 12.0, 10.0, 13.0],
];

const GLASS_OUT: f64 = 0.0625 + 0.001;

pub fn mirror_faces(pos: [i32; 3], facing: Direction) -> [Face; 5] {
    OPENING.map(|rect| Face::new(pos, facing, GLASS_OUT, rect))
}

pub fn mirror_sheen(pos: [i32; 3], facing: Direction) -> Face {
    Face::new(pos, facing, GLASS_OUT + 0.001, [0.0, 0.0, 16.0, 16.0])
}

pub fn edge_sparkles(
    pos: [i32; 3],
    around: [Neighbour; 6],
    mut draw: impl FnMut() -> f32,
) -> Vec<[f64; 3]> {
    let sides = || SIDES.into_iter().zip(around);
    let mut found = Vec::new();
    for (wall, _) in sides().filter(|(_, next)| next.solid) {
        for (open, _) in sides().filter(|(_, next)| !next.solid && !next.hole) {
            if axis(open) == axis(wall) {
                continue;
            }
            let ends = [open, wall].map(Direction::offset);
            found.push(std::array::from_fn(|i| {
                let along = match ends[0][i] + ends[1][i] {
                    0 => f64::from(draw()),
                    end => f64::from(end.max(0)),
                };
                f64::from(pos[i]) + along
            }));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALL: Neighbour = Neighbour {
        solid: true,
        hole: false,
    };
    const OPEN: Neighbour = Neighbour {
        solid: false,
        hole: false,
    };
    const HOLE: Neighbour = Neighbour {
        solid: false,
        hole: true,
    };

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn the_layers_are_the_originals() {
        let layers = layers(|| 0.5);
        assert_eq!(layers[0].depth, 65.0);
        assert_eq!(layers[0].scale, 0.125);
        assert_eq!(layers[0].tint, [0.1; 3]);
        assert_eq!((layers[1].depth, layers[1].scale), (15.0, 0.5));
        assert_eq!((layers[2].depth, layers[2].scale), (14.0, 0.0625));
        assert_eq!(layers[2].degrees, 34604.0);
        assert_eq!((layers[15].depth, layers[15].scale), (1.0, 0.0625));
        for (part, whole) in layers[15].tint.into_iter().zip([0.35, 0.65, 0.75]) {
            assert!((part - whole / 2.0).abs() < 1e-6);
        }
    }

    fn by_matrices(
        layer: &Layer,
        at: usize,
        p: [f64; 3],
        camera: [f64; 3],
        drift: f64,
    ) -> [f64; 2] {
        let [s, t] = plane(at);
        let (depth, scale) = (f64::from(layer.depth), f64::from(layer.scale));
        let distance = p[at].abs();
        let q = -distance / (distance + depth);
        let u = p[s] / q - camera[s] - 0.5;
        let v = p[t] / q - camera[t] - 0.5;
        let (sin, cos) = f64::from(layer.degrees).to_radians().sin_cos();
        [
            scale * (u * cos - v * sin + 0.5),
            drift + scale * (u * sin + v * cos + 0.5),
        ]
    }

    fn by_shader(data: &[f32], layer: usize, at: usize, p: [f64; 3]) -> [f64; 2] {
        let entry = |i: usize| f64::from(data[i]);
        let base = 4 + 16 * layer;
        let [depth, scale, cos, sin] = [0, 1, 2, 3].map(|i| entry(base + i));
        let across: [f64; 3] = std::array::from_fn(|i| p[i] - entry(i));
        let [s, t] = plane(at).map(|along| -(p[along] + across[along] * depth / across[at].abs()));
        let offset = base + 8 + 2 * at;
        [
            entry(offset) + scale * (cos * s - sin * t),
            entry(offset + 1) + scale * (sin * s + cos * t),
        ]
    }

    #[test]
    fn the_shaders_numbers_give_the_originals_texture() {
        let camera = [100.25, 70.5, -33.75];
        let data = shader_data(camera, [0.0; 3], 950_000, || 0.5);
        assert_eq!(data.len(), DATA_LEN);
        for (i, layer) in layers(|| 0.5).iter().enumerate() {
            for (at, p) in [[2.5, 0.4, -1.0], [0.3, -1.6, 0.8], [1.2, -0.7, -3.0]]
                .into_iter()
                .enumerate()
            {
                let wanted = by_matrices(layer, at, p, camera, 1.0);
                let got = by_shader(&data, i, at, p);
                for (wanted, got) in wanted.into_iter().zip(got) {
                    let off = (wanted - got + 0.5).rem_euclid(1.0) - 0.5;
                    assert!(near(off, 0.0), "layer {i}, axis {at}: {wanted} {got}");
                }
            }
        }
    }

    #[test]
    fn the_layers_start_at_the_near_plane_and_drift() {
        let data = |millis| shader_data([0.0; 3], [0.0, 0.0, -1.0], millis, || 0.0);
        assert_eq!(data(0)[..4], [0.0, 0.0, -0.05, 0.0]);

        let v = |millis| f64::from(data(millis)[4 + 16 + 9]);
        assert!(near((v(62_500) - v(0)).rem_euclid(1.0), 0.25));
        assert_eq!(data(700_000), data(0));
    }

    #[test]
    fn a_hole_shows_stars_only_on_solid_walls() {
        let faces = hole_faces([1, 2, 3], [WALL, OPEN, HOLE, WALL, OPEN, HOLE]);
        assert_eq!(faces.len(), 2);
        assert_eq!(faces[0].normal, Direction::Up);
        assert!(faces[0].corners.iter().all(|at| near(at[1], 2.001)));
        assert_eq!(faces[1].normal, Direction::North);
        assert!(faces[1].corners.iter().all(|at| near(at[2], 3.999)));

        let odd = Neighbour {
            solid: true,
            hole: true,
        };
        assert!(hole_faces([0; 3], [odd; 6]).is_empty());
    }

    #[test]
    fn a_face_shows_only_from_its_front_and_from_near() {
        let floor = hole_faces([0; 3], [WALL, OPEN, OPEN, OPEN, OPEN, OPEN])[0];
        assert!(floor.seen_from([0.5, 1.6, 0.5]));
        assert!(!floor.seen_from([0.5, -1.0, 0.5]));
        assert!(!floor.seen_from([0.5, 65.0, 0.5]));
        let far = hole_faces([5, 0, 0], [WALL, OPEN, OPEN, OPEN, OPEN, OPEN])[0];
        assert_eq!(seen([far, floor].into_iter(), [0.5, 1.6, 0.5], 1), [floor]);
    }

    #[test]
    fn a_mirrors_stars_stay_in_its_frame() {
        let [first, ..] = mirror_faces([0; 3], Direction::North);
        let [top_left, _, bottom_right, _] = first.corners;
        assert!(near(top_left[0], 0.625) && near(top_left[1], 0.8125));
        assert!(near(bottom_right[0], 0.375) && near(bottom_right[1], 0.75));
        assert!(near(top_left[2], 1.0 - 0.0635));

        let sheen = mirror_sheen([0; 3], Direction::Up);
        assert!(near(sheen.corners[0][0], 0.0) && near(sheen.corners[0][2], 0.0));
        assert!(near(sheen.corners[0][1], 0.0645));
        let area = |rect: [f64; 4]| (rect[2] - rect[0]) * (rect[3] - rect[1]);
        assert_eq!(OPENING.map(area).into_iter().sum::<f64>(), 64.0);
    }

    #[test]
    fn sparkles_run_along_the_edges_of_the_opening() {
        let around = [WALL, HOLE, HOLE, HOLE, OPEN, HOLE];
        let found = edge_sparkles([10, 20, 30], around, || 0.25);
        assert_eq!(found, [[10.0, 20.0, 30.25]]);

        let around = [WALL, WALL, WALL, WALL, HOLE, OPEN];
        let found = edge_sparkles([0; 3], around, || 0.5);
        assert_eq!(found.len(), 4);
        assert!(found.iter().all(|at| at[0] == 1.0));

        let around = [WALL, OPEN, OPEN, OPEN, OPEN, OPEN];
        assert_eq!(edge_sparkles([0; 3], around, || 0.5).len(), 4);
        assert!(edge_sparkles([0; 3], [WALL; 6], || 0.5).is_empty());
    }

    #[test]
    fn the_shader_is_told_the_axis() {
        assert_eq!(axis_color(Direction::West), 0xFFFF_0000);
        assert_eq!(axis_color(Direction::Up), 0xFF00_FF00);
        assert_eq!(axis_color(Direction::South), 0xFF00_00FF);
    }
}
