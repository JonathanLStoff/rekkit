use std::collections::{BTreeSet, VecDeque};

pub const ID: &str = "mystcraft:linkportal";
pub const SOUND: &str = "myst.sound.link-portal";
const MAX_REGION: usize = 1024;
const DIRS: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

pub fn offset(at: [i32; 3], by: [i32; 3]) -> [i32; 3] {
    [
        at[0].wrapping_add(by[0]),
        at[1].wrapping_add(by[1]),
        at[2].wrapping_add(by[2]),
    ]
}

pub fn neighbours(at: [i32; 3]) -> [[i32; 3]; 6] {
    DIRS.map(|d| offset(at, d))
}

pub fn supports(at: [i32; 3], solid: &dyn Fn([i32; 3]) -> bool) -> [bool; 3] {
    let mut out = [false; 3];
    for (axis, flag) in out.iter_mut().enumerate() {
        let mut low = at;
        low[axis] = low[axis].wrapping_sub(1);
        let mut high = at;
        high[axis] = high[axis].wrapping_add(1);
        *flag = solid(low) && solid(high);
    }
    out
}

pub fn tension(at: [i32; 3], solid: &dyn Fn([i32; 3]) -> bool) -> bool {
    supports(at, solid).iter().filter(|&&s| s).count() > 1
}

pub fn region(start: &[[i32; 3]], portal: &dyn Fn([i32; 3]) -> bool) -> Vec<[i32; 3]> {
    let mut seen = BTreeSet::new();
    let mut queue: VecDeque<[i32; 3]> = start.iter().copied().filter(|&at| portal(at)).collect();
    let mut out = Vec::new();
    while let Some(at) = queue.pop_front() {
        if out.len() >= MAX_REGION {
            break;
        }
        if !seen.insert(at) {
            continue;
        }
        out.push(at);
        queue.extend(
            neighbours(at)
                .into_iter()
                .filter(|n| portal(*n) && !seen.contains(n)),
        );
    }
    out
}

pub fn grow(
    seeds: &[[i32; 3]],
    passable: &dyn Fn([i32; 3]) -> bool,
    solid: &dyn Fn([i32; 3]) -> bool,
) -> Vec<([i32; 3], usize)> {
    for normal in 0..3 {
        let mut reach = BTreeSet::new();
        let mut queue: VecDeque<[i32; 3]> =
            seeds.iter().copied().filter(|&at| passable(at)).collect();
        let mut leak = false;
        while let Some(at) = queue.pop_front() {
            if !reach.insert(at) {
                continue;
            }
            if reach.len() > MAX_REGION {
                leak = true;
                break;
            }
            queue.extend(
                neighbours(at)
                    .into_iter()
                    .filter(|n| n[normal] == at[normal] && passable(*n) && !reach.contains(n)),
            );
        }
        if leak || reach.is_empty() {
            continue;
        }
        let mut chosen = reach;
        loop {
            let before = chosen.len();
            let kept = chosen.clone();
            chosen.retain(|&at| {
                let lit = |p: [i32; 3]| solid(p) || kept.contains(&p);
                tension(at, &lit)
            });
            if chosen.len() == before {
                break;
            }
        }
        if !chosen.is_empty() {
            return chosen.into_iter().map(|at| (at, normal)).collect();
        }
    }
    Vec::new()
}
