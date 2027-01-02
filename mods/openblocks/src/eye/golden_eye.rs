pub const USED_UP: u32 = 100;
pub const STRUCTURE: &str = "Structure";
pub const REST: i32 = 20;
pub const RADIUS: i32 = 100;
pub const AROUND: i32 = 16 * 16;
pub const SEARCHES: usize = 8;
pub const VOLUME: f32 = 0.5;

pub fn may_fly(damage: u32, structure: &str) -> bool {
    damage < USED_UP && !structure.is_empty()
}

pub fn around([x, y, z]: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    const STEPS: [i32; 3] = [-AROUND, 0, AROUND];
    let all = STEPS.into_iter().flat_map(|dx| STEPS.map(|dz| (dx, dz)));
    all.filter(|step| *step != (0, 0))
        .map(move |(dx, dz)| [x.saturating_add(dx), y, z.saturating_add(dz)])
}

pub fn nearest(from: [f64; 3], found: &[[i32; 3]]) -> Option<usize> {
    let away = |at: &[i32; 3]| -> f64 {
        let ways = at.iter().zip(from);
        ways.map(|(&at, from)| (f64::from(at) - from).powi(2)).sum()
    };
    let distances = found.iter().map(away).enumerate();
    distances
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(index, _)| index)
}

pub fn pitch(roll: f32) -> f32 {
    0.4 / (roll * 0.4 + 0.8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_flies_until_it_is_used_up_and_only_to_a_structure() {
        assert!(may_fly(0, "minecraft:fortress"));
        assert!(may_fly(99, "#minecraft:village"));
        assert!(!may_fly(100, "#minecraft:village"));
        assert!(!may_fly(101, "#minecraft:village"));
        assert!(!may_fly(0, ""));
    }

    #[test]
    fn it_learns_the_nearest() {
        let from = [100.5, 64.0, -20.0];
        assert_eq!(nearest(from, &[]), None);
        assert_eq!(nearest(from, &[[9000, 0, 0]]), Some(0));
        let found = [[0, 0, 0], [160, 0, -20], [90, 0, -90]];
        assert_eq!(nearest(from, &found), Some(1));
        assert_eq!(nearest([0.0; 3], &[[5, 0, 0], [0, 0, 5]]), Some(0));
    }

    #[test]
    fn no_cell_within_sixteen_chunks_is_left_out() {
        let from = [-37, 70, 400];
        let mut asked: Vec<_> = around(from).collect();
        assert_eq!(asked.len(), 8);
        asked.push(from);
        for cell in [24 * 16, 27 * 16, 34 * 16] {
            for dx in (-AROUND..=AROUND).step_by(16) {
                for dz in (-AROUND..=AROUND).step_by(16) {
                    let of = |[x, _, z]: [i32; 3]| [x.div_euclid(cell), z.div_euclid(cell)];
                    let there = of([from[0] + dx, 0, from[2] + dz]);
                    assert!(asked.iter().any(|&place| of(place) == there));
                }
            }
        }
    }

    #[test]
    fn the_sound_is_a_bow_shot_low() {
        assert_eq!(pitch(0.0), 0.5);
        assert!((pitch(1.0) - 1.0 / 3.0).abs() < 1e-6);
    }
}
