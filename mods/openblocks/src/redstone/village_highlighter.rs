pub const EVERY: i64 = 10;
const REACH: [i32; 3] = [4, 2, 4];
const SECTION: i32 = 16;

pub fn corner(pos: [i32; 3], offset: [i32; 3]) -> [i32; 3] {
    std::array::from_fn(|i| (pos[i].div_euclid(SECTION) + offset[i]) * SECTION)
}

pub fn scanned() -> impl Iterator<Item = [i32; 3]> {
    let [x, y, z] = REACH;
    (-y..=y).flat_map(move |dy| (-z..=z).flat_map(move |dz| (-x..=x).map(move |dx| [dx, dy, dz])))
}

pub fn pack(marked: &[[i32; 3]]) -> Vec<i32> {
    marked.iter().flatten().copied().collect()
}

pub fn unpack(packed: &[i32]) -> Vec<[i32; 3]> {
    packed.as_chunks().0.to_vec()
}

pub fn signal(in_village: bool) -> u8 {
    if in_village {
        15
    } else {
        0
    }
}

const SIDES: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];
const GIVES: i32 = 15;
const MOST_WIRES: usize = 64;

pub trait Redstone {
    fn wire(&self, at: [i32; 3]) -> Option<i32>;
    fn conducts(&self, at: [i32; 3]) -> bool;
    fn gives(&self, at: [i32; 3], side: [i32; 3]) -> bool;
    fn gives_strongly(&self, at: [i32; 3], side: [i32; 3]) -> bool;
}

fn beside(at: [i32; 3], side: [i32; 3]) -> [i32; 3] {
    std::array::from_fn(|i| at[i] + side[i])
}

pub fn is_powered(redstone: &impl Redstone, own: [i32; 3], in_village: bool) -> bool {
    has_source(redstone, own, own, |wire| {
        !in_village || is_lit_by_another(redstone, own, wire)
    })
}

fn has_source(
    redstone: &impl Redstone,
    at: [i32; 3],
    own: [i32; 3],
    wires: impl Fn([i32; 3]) -> bool,
) -> bool {
    SIDES.into_iter().any(|side| {
        let next = beside(at, side);
        if next == own {
            return false;
        }
        if !redstone.conducts(next) {
            return redstone.gives(next, side) && (redstone.wire(next).is_none() || wires(next));
        }
        SIDES.into_iter().any(|side| {
            let far = beside(next, side);
            far != own
                && far != at
                && redstone.gives_strongly(far, side)
                && (redstone.wire(far).is_none() || wires(far))
        })
    })
}

fn is_lit_by_another(redstone: &impl Redstone, own: [i32; 3], wire: [i32; 3]) -> bool {
    let mut seen = vec![(wire, GIVES)];
    let mut next = 0;
    while let Some(&(at, own_light)) = seen.get(next) {
        next += 1;
        if redstone.wire(at) > Some(own_light) || has_source(redstone, at, own, |_| false) {
            return true;
        }
        for side in &SIDES[2..] {
            for step in [0, 1, -1] {
                let mut to = beside(at, *side);
                let blocked = match step {
                    0 => false,
                    1 => redstone.conducts(beside(at, [0, 1, 0])),
                    _ => redstone.conducts(to),
                };
                to[1] += step;
                let new = !blocked
                    && own_light > 1
                    && seen.len() < MOST_WIRES
                    && redstone.wire(to) > Some(0)
                    && seen.iter().all(|(known, _)| *known != to);
                if new {
                    seen.push((to, own_light - 1));
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_nine_by_five_by_nine_sections() {
        let all: Vec<_> = scanned().collect();
        assert_eq!(all.len(), 9 * 5 * 9);
        assert_eq!(all[0], [-4, -2, -4]);
        assert!(all.contains(&[0, 0, 0]));
        assert_eq!(all[all.len() - 1], [4, 2, 4]);
    }

    #[test]
    fn corners_are_right_below_zero_too() {
        assert_eq!(corner([17, 64, -1], [0, 0, 0]), [16, 64, -16]);
        assert_eq!(corner([17, 64, -1], [-1, 1, 2]), [0, 80, 16]);
    }

    #[test]
    fn marked_sections_survive_packing() {
        let marked = vec![[0, 0, 0], [-4, 2, 3]];
        assert_eq!(unpack(&pack(&marked)), marked);
    }

    #[test]
    fn gives_full_power_in_a_village_only() {
        assert_eq!([signal(true), signal(false)], [15, 0]);
    }

    #[derive(Default)]
    struct Map {
        levers: Vec<[i32; 3]>,
        wires: Vec<([i32; 3], i32)>,
        own: bool,
    }

    impl Redstone for Map {
        fn wire(&self, at: [i32; 3]) -> Option<i32> {
            let found = self.wires.iter().find(|(place, _)| *place == at);
            found.map(|(_, power)| *power)
        }
        fn conducts(&self, at: [i32; 3]) -> bool {
            at[1] == 0
        }
        fn gives(&self, at: [i32; 3], _: [i32; 3]) -> bool {
            self.levers.contains(&at) || self.wire(at) > Some(0) || (self.own && at == [0, 1, 0])
        }
        fn gives_strongly(&self, at: [i32; 3], side: [i32; 3]) -> bool {
            side == [0, 1, 0] && self.gives(at, side)
        }
    }

    const OWN: [i32; 3] = [0, 1, 0];

    #[test]
    fn its_own_signal_back_from_the_stone_is_none() {
        let mut map = Map {
            own: true,
            ..Map::default()
        };
        assert!(!is_powered(&map, OWN, true));
        map.levers = vec![[1, 1, 0]];
        assert!(is_powered(&map, OWN, true));
        map.levers = vec![[5, 1, 0]];
        assert!(!is_powered(&map, OWN, true));
    }

    #[test]
    fn a_wire_counts_when_another_source_lights_it() {
        let mut map = Map {
            own: true,
            wires: vec![([1, 1, 0], 15), ([2, 1, 0], 14), ([3, 1, 0], 13)],
            ..Map::default()
        };
        assert!(!is_powered(&map, OWN, true));
        map.wires[2].1 = 15;
        assert!(is_powered(&map, OWN, true));
        map.wires[2].1 = 13;
        map.levers = vec![[1, 1, 1]];
        assert!(is_powered(&map, OWN, true));
        map.levers.clear();
        map.wires[0].1 = 3;
        assert!(is_powered(&map, OWN, false));
    }
}
