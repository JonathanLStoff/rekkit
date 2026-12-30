use std::collections::HashSet;

pub const CAPACITY: u32 = 128_000;

pub const BUCKET_MB: u32 = 1_000;

pub const STATES: [&str; 6] = [
    "Now in Syphoning Mode",
    "Now in Force-syphon Mode",
    "Now in Fluid Placement Mode",
    "Now in Fill Tank Mode",
    "Now in Drain Tank Mode",
    "Now in Beast Mode",
];

pub fn next_state(state: usize) -> usize {
    (state + 1) % STATES.len()
}

pub const BEAST_RADIUS: i32 = 5;

pub fn soak(amount: u32, force: bool) -> Option<u32> {
    let space = CAPACITY.saturating_sub(amount);
    let enough = if force { 1 } else { BUCKET_MB };
    (space >= enough).then(|| amount + space.min(BUCKET_MB))
}

pub fn beast_cells(centre: [i32; 3], mut is_fluid: impl FnMut([i32; 3]) -> bool) -> Vec<[i32; 3]> {
    const STEPS: [[i32; 3]; 6] = [
        [-1, 0, 0],
        [0, -1, 0],
        [0, 0, -1],
        [1, 0, 0],
        [0, 1, 0],
        [0, 0, 1],
    ];
    let reach = -BEAST_RADIUS..=BEAST_RADIUS;
    let mut found = vec![[0; 3]];
    let mut seen = HashSet::from([[0; 3]]);
    loop {
        let before = found.len();
        for x in reach.clone() {
            for y in reach.clone() {
                for z in reach.clone() {
                    if !seen.contains(&[x, y, z]) {
                        continue;
                    }
                    for step in STEPS {
                        let next = [x + step[0], y + step[1], z + step[2]];
                        if next.iter().all(|axis| reach.contains(axis))
                            && !seen.contains(&next)
                            && is_fluid(add(centre, next))
                        {
                            seen.insert(next);
                            found.push(next);
                        }
                    }
                }
            }
        }
        if found.len() == before {
            return found.into_iter().map(|cell| add(centre, cell)).collect();
        }
    }
}

fn add(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
