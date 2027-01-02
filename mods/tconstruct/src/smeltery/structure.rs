#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Air,
    Brick,
    Drain,
    Tank,
    Controller,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Structure {
    pub controller: [i32; 3],
    pub inner_min: [i32; 3],
    pub inner_max: [i32; 3],
    pub layers: u32,
    pub walls: Vec<[i32; 3]>,
    pub drains: Vec<[i32; 3]>,
    pub tanks: Vec<[i32; 3]>,
    pub capacity: u32,
    pub melting_slots: u32,
}

pub const MAX_SIDE: i32 = 7;
pub const MAX_LAYERS: i32 = 7;
pub const CAPACITY_PER_SLOT: u32 = 1440;
pub const MELTING_SLOT_LIMIT: u32 = 256;

fn is_wall(cell: Cell) -> bool {
    matches!(
        cell,
        Cell::Brick | Cell::Drain | Cell::Tank | Cell::Controller
    )
}

fn offset(origin: [i32; 3], along: [i32; 3], across: [i32; 3], a: i32, q: i32, y: i32) -> [i32; 3] {
    let mut out = [0; 3];
    for (i, cell) in out.iter_mut().enumerate() {
        *cell = origin[i]
            .saturating_add(along[i].saturating_mul(a))
            .saturating_add(across[i].saturating_mul(q));
    }
    out[1] = out[1].saturating_add(y);
    out
}

pub fn scan(
    controller: [i32; 3],
    facing: [i32; 3],
    block: &dyn Fn([i32; 3]) -> Cell,
) -> Option<Structure> {
    let flat = facing[1] == 0 && facing[0].abs() + facing[2].abs() == 1;
    if !flat || block(controller) != Cell::Controller {
        return None;
    }
    let along = facing;
    let across = [-facing[2], 0, facing[0]];
    let at = |a: i32, q: i32, y: i32| offset(controller, along, across, a, q, y);
    let air = |a: i32, q: i32, y: i32| block(at(a, q, y)) == Cell::Air;

    let mut depth = 0;
    while depth <= MAX_SIDE && air(depth + 1, 0, 1) {
        depth += 1;
    }
    if !(1..=MAX_SIDE).contains(&depth) || !is_wall(block(at(depth + 1, 0, 1))) {
        return None;
    }

    let mut right = 0;
    while right <= MAX_SIDE && air(1, right + 1, 1) {
        right += 1;
    }
    let mut left = 0;
    while left <= MAX_SIDE && air(1, -(left + 1), 1) {
        left += 1;
    }
    let width = right + left + 1;
    if width > MAX_SIDE
        || !is_wall(block(at(1, right + 1, 1)))
        || !is_wall(block(at(1, -(left + 1), 1)))
    {
        return None;
    }

    let inner_air = |y: i32| (1..=depth).all(|a| (-left..=right).all(|q| air(a, q, y)));
    let mut layers = 0;
    while layers < MAX_LAYERS && inner_air(layers + 1) {
        layers += 1;
    }
    if layers < 1 {
        return None;
    }

    let mut walls = Vec::new();
    let mut drains = Vec::new();
    let mut tanks = Vec::new();
    for y in 0..=layers + 1 {
        for a in 0..=depth + 1 {
            for q in -(left + 1)..=(right + 1) {
                let cell = block(at(a, q, y));
                let ring = a == 0 || a == depth + 1 || q == -(left + 1) || q == right + 1;
                let ok = if y == 0 {
                    if ring {
                        is_wall(cell)
                    } else {
                        cell == Cell::Brick
                    }
                } else if y <= layers {
                    if ring {
                        is_wall(cell)
                    } else {
                        cell == Cell::Air
                    }
                } else {
                    is_wall(cell)
                };
                if !ok {
                    return None;
                }
                if (ring || y > layers) && is_wall(cell) {
                    let pos = at(a, q, y);
                    walls.push(pos);
                    if ring && y >= 1 {
                        match cell {
                            Cell::Drain => drains.push(pos),
                            Cell::Tank => tanks.push(pos),
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    let corner_a = at(1, -left, 1);
    let corner_b = at(depth, right, layers);
    let inner_min = [0usize, 1, 2].map(|i| corner_a[i].min(corner_b[i]));
    let inner_max = [0usize, 1, 2].map(|i| corner_a[i].max(corner_b[i]));
    let cells = depth as u32 * width as u32 * layers as u32;
    let capacity = cells.checked_mul(CAPACITY_PER_SLOT)?;

    Some(Structure {
        controller,
        inner_min,
        inner_max,
        layers: layers as u32,
        walls,
        drains,
        tanks,
        capacity,
        melting_slots: cells.min(MELTING_SLOT_LIMIT),
    })
}
