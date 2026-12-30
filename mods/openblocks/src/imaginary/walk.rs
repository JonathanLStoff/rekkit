//! The room a player has inside the blocks that are nothing to them: boxes the engine lets them
//! through, as few as the cells allow.

use std::collections::BTreeSet;

/// How far from a player blocks count. Nobody goes farther in a tick.
pub const REACH: i32 = 6;

/// Cells beside each other in one box, the nearest to `from` first, `most` at most.
pub fn boxes(cells: &[[i32; 3]], from: [f64; 3], most: usize) -> Vec<[f64; 6]> {
    let mut left: BTreeSet<[i32; 3]> = cells.iter().copied().collect();
    let mut boxes = Vec::new();
    while let Some(&low) = left.first() {
        // Grown along each axis in turn, as long as the whole next layer is there.
        let mut high = low;
        for axis in 0..3 {
            loop {
                let (mut from, mut to) = (low, high);
                from[axis] = high[axis] + 1;
                to[axis] = high[axis] + 1;
                if !within(from, to).all(|cell| left.contains(&cell)) {
                    break;
                }
                high = to;
            }
        }
        for cell in within(low, high) {
            left.remove(&cell);
        }
        let [x, y, z] = low.map(f64::from);
        let [to_x, to_y, to_z] = high.map(|to| f64::from(to) + 1.0);
        boxes.push([x, y, z, to_x, to_y, to_z]);
    }
    boxes.sort_by(|a, b| distance(a, from).total_cmp(&distance(b, from)));
    boxes.truncate(most);
    boxes
}

fn within(low: [i32; 3], high: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    (low[0]..=high[0]).flat_map(move |x| {
        (low[1]..=high[1]).flat_map(move |y| (low[2]..=high[2]).map(move |z| [x, y, z]))
    })
}

/// The square of the way from a point to a box.
fn distance(room: &[f64; 6], from: [f64; 3]) -> f64 {
    (0..3)
        .map(|axis| {
            let nearest = from[axis].clamp(room[axis], room[axis + 3]);
            (from[axis] - nearest).powi(2)
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_share_a_box() {
        let wall: Vec<_> = within([0, 0, 0], [3, 2, 0]).collect();
        assert_eq!(boxes(&wall, [0.0; 3], 64), [[0.0, 0.0, 0.0, 4.0, 3.0, 1.0]]);
    }

    #[test]
    fn every_cell_is_in_one_box_only() {
        let bend = [[0, 0, 0], [1, 0, 0], [1, 0, 1], [1, 1, 1], [-4, 7, 2]];
        let found = boxes(&bend, [0.0; 3], 64);
        let volume: f64 = found
            .iter()
            .map(|b| (b[3] - b[0]) * (b[4] - b[1]) * (b[5] - b[2]))
            .sum();
        assert_eq!(volume, 5.0);
        for cell in bend {
            let middle = cell.map(|c| f64::from(c) + 0.5);
            let holds = |b: &&[f64; 6]| (0..3).all(|i| b[i] < middle[i] && middle[i] < b[i + 3]);
            assert_eq!(found.iter().filter(holds).count(), 1, "{cell:?}");
        }
    }

    #[test]
    fn the_nearest_ones_count_when_there_are_too_many() {
        let apart: Vec<_> = (0..200).map(|x| [x * 2, 0, 0]).collect();
        let found = boxes(&apart, [200.5, 0.5, 0.5], 64);
        assert_eq!(found.len(), 64);
        assert_eq!(found[0][0], 200.0);
        assert!(found.iter().all(|b| (b[0] - 200.0).abs() <= 64.0));
    }

    #[test]
    fn no_cells_no_boxes() {
        assert!(boxes(&[], [0.0; 3], 64).is_empty());
    }
}
