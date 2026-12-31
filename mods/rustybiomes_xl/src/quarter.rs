#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    Nw,
    Ne,
    Sw,
    Se,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    North,
    South,
    East,
    West,
}

impl Axis {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "x" => Some(Self::X),
            "y" => Some(Self::Y),
            "z" => Some(Self::Z),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Z => "z",
        }
    }
}

impl Corner {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "nw" => Some(Self::Nw),
            "ne" => Some(Self::Ne),
            "sw" => Some(Self::Sw),
            "se" => Some(Self::Se),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Nw => "nw",
            Self::Ne => "ne",
            Self::Sw => "sw",
            Self::Se => "se",
        }
    }
}

pub fn axis_for_face(face: Dir) -> Axis {
    match face {
        Dir::Up | Dir::Down => Axis::Y,
        Dir::North | Dir::South => Axis::Z,
        Dir::East | Dir::West => Axis::X,
    }
}

type Rule = (Dir, Corner, Corner);

fn rules(axis: Axis) -> &'static [Rule] {
    match axis {
        Axis::Y => &[
            (Dir::North, Corner::Nw, Corner::Sw),
            (Dir::North, Corner::Ne, Corner::Se),
            (Dir::East, Corner::Ne, Corner::Nw),
            (Dir::East, Corner::Se, Corner::Sw),
            (Dir::South, Corner::Sw, Corner::Nw),
            (Dir::South, Corner::Se, Corner::Ne),
            (Dir::West, Corner::Nw, Corner::Ne),
            (Dir::West, Corner::Sw, Corner::Se),
        ],
        Axis::Z => &[
            (Dir::Up, Corner::Nw, Corner::Sw),
            (Dir::Up, Corner::Ne, Corner::Se),
            (Dir::East, Corner::Ne, Corner::Nw),
            (Dir::East, Corner::Se, Corner::Sw),
            (Dir::Down, Corner::Sw, Corner::Nw),
            (Dir::Down, Corner::Se, Corner::Ne),
            (Dir::West, Corner::Nw, Corner::Ne),
            (Dir::West, Corner::Sw, Corner::Se),
        ],
        Axis::X => &[
            (Dir::North, Corner::Sw, Corner::Se),
            (Dir::North, Corner::Ne, Corner::Nw),
            (Dir::Up, Corner::Nw, Corner::Se),
            (Dir::Up, Corner::Ne, Corner::Sw),
            (Dir::South, Corner::Se, Corner::Sw),
            (Dir::South, Corner::Nw, Corner::Ne),
            (Dir::Down, Corner::Sw, Corner::Ne),
            (Dir::Down, Corner::Se, Corner::Nw),
        ],
    }
}

pub fn place_corner(axis: Axis, neighbour: impl Fn(Dir) -> Option<Corner>) -> Corner {
    rules(axis)
        .iter()
        .find_map(|&(dir, seen, made)| (neighbour(dir) == Some(seen)).then_some(made))
        .unwrap_or(Corner::Nw)
}

pub fn next_axis(axis: Axis) -> Axis {
    match axis {
        Axis::Y => Axis::X,
        Axis::X => Axis::Z,
        Axis::Z => Axis::Y,
    }
}

pub fn next_corner(corner: Corner) -> Corner {
    match corner {
        Corner::Sw => Corner::Ne,
        Corner::Ne => Corner::Nw,
        Corner::Nw => Corner::Se,
        Corner::Se => Corner::Sw,
    }
}

pub fn turn(axis: Axis, corner: Corner) -> (Axis, Corner) {
    let made = next_axis(axis);
    let corner = if made == Axis::Y {
        next_corner(corner)
    } else {
        corner
    };
    (made, corner)
}
