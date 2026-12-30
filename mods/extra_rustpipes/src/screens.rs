use crate::{filter, Kind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Teleport,
    Distributor,
    AdvancedWood,
}

pub const MODE: usize = filter::SLOTS;

pub const SWITCH: usize = 6;

type Rect = [f32; 4];

impl Face {
    pub const ALL: [Self; 3] = [Self::Teleport, Self::Distributor, Self::AdvancedWood];

    pub const fn of(kind: Kind) -> Option<Self> {
        match kind {
            Kind::Distributor => Some(Self::Distributor),
            Kind::AdvancedWood => Some(Self::AdvancedWood),
            kind if kind.teleports() => Some(Self::Teleport),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Teleport => "teleport",
            Self::Distributor => "distributor",
            Self::AdvancedWood => "advanced_wood",
        }
    }

    pub const fn size(self) -> [f32; 2] {
        match self {
            Self::Teleport => [228.0, 117.0],
            Self::Distributor => [175.0, 130.0],
            Self::AdvancedWood => [175.0, 156.0],
        }
    }

    pub fn buttons(self) -> Vec<Rect> {
        match self {
            Self::Teleport => {
                let steps = [10.0, 46.0, 81.0, 116.0, 150.0, 189.0];
                let steps = steps.map(|x| [x, 20.0, 34.0, 20.0]);
                steps
                    .into_iter()
                    .chain([[16.0, 52.0, 34.0, 20.0]])
                    .collect()
            }
            Self::Distributor => (0..6)
                .flat_map(|row| {
                    let y = row_y(row);
                    [[31.0, y, 20.0, 17.0], [85.0, y, 20.0, 17.0]]
                })
                .collect(),
            Self::AdvancedWood => (0..filter::SLOTS)
                .map(cell)
                .chain([[8.0, 40.0, 140.0, 20.0]])
                .collect(),
        }
    }

    pub fn hit(self, [x, y]: [f32; 2]) -> Option<usize> {
        self.buttons().iter().position(|&[left, top, w, h]| {
            (left..left + w).contains(&x) && (top..top + h).contains(&y)
        })
    }
}

pub fn row_y(row: usize) -> f32 {
    17.0 + 18.0 * row as f32
}

pub fn cell(slot: usize) -> Rect {
    [8.0 + 18.0 * slot as f32, 18.0, 16.0, 16.0]
}
