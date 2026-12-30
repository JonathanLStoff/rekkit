#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Plate,
    Leggings,
    Helmet,
    Boots,
}

impl Piece {
    pub const ALL: [Piece; 4] = [Piece::Plate, Piece::Leggings, Piece::Helmet, Piece::Boots];

    pub fn bound_id(self) -> &'static str {
        match self {
            Piece::Plate => "blood_magic:bound_plate",
            Piece::Leggings => "blood_magic:bound_leggings",
            Piece::Helmet => "blood_magic:bound_helmet",
            Piece::Boots => "blood_magic:bound_boots",
        }
    }

    fn components(self) -> &'static [(i32, i32)] {
        match self {
            Piece::Plate => &[
                (-1, 0),
                (1, 0),
                (-1, -1),
                (0, -1),
                (1, -1),
                (-1, -2),
                (0, -2),
                (1, -2),
            ],
            Piece::Leggings => &[(-1, 1), (0, 1), (1, 1), (-1, 0), (1, 0), (-1, -1), (1, -1)],
            Piece::Helmet => &[(-1, 1), (0, 1), (1, 1), (-1, 0), (1, 0)],
            Piece::Boots => &[(-1, 1), (1, 1), (-1, 0), (1, 0)],
        }
    }
}

pub fn offset(dir: u8, (x, z): (i32, i32)) -> [i32; 3] {
    match dir {
        1 => [x, 0, -z],
        2 => [z, 0, x],
        3 => [-x, 0, z],
        4 => [-z, 0, -x],
        5 => [x, z, 0],
        6 => [0, z, x],
        _ => [0; 3],
    }
}

pub fn sockets(piece: Piece, dir: u8) -> impl Iterator<Item = [i32; 3]> {
    piece.components().iter().map(move |&c| offset(dir, c))
}

pub fn find(has_socket: impl Fn([i32; 3]) -> bool) -> Option<(Piece, u8)> {
    Piece::ALL.into_iter().find_map(|piece| {
        (1..=6u8)
            .find(|&dir| sockets(piece, dir).all(&has_socket))
            .map(|dir| (piece, dir))
    })
}

pub const LP_PER_POINT: i32 = 75;

pub fn repair_cost(points: i32) -> i32 {
    points.max(0).saturating_mul(LP_PER_POINT)
}
