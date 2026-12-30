//! What the village highlighter scans: the chunk sections around its own, and how it keeps the
//! marked ones.

/// A scan is due in every tenth tick.
pub const EVERY: i64 = 10;
/// How many sections the scan reaches each way from the block's own.
const REACH: [i32; 3] = [4, 2, 4];
/// The blocks along each side of a section.
const SECTION: i32 = 16;

/// The first corner of the section `offset` sections away from the one `pos` is in.
pub fn corner(pos: [i32; 3], offset: [i32; 3]) -> [i32; 3] {
    std::array::from_fn(|i| (pos[i].div_euclid(SECTION) + offset[i]) * SECTION)
}

/// Every section the scan asks about, as its offset from the block's own.
pub fn scanned() -> impl Iterator<Item = [i32; 3]> {
    let [x, y, z] = REACH;
    (-y..=y).flat_map(move |dy| (-z..=z).flat_map(move |dz| (-x..=x).map(move |dx| [dx, dy, dz])))
}

/// The marked sections as saved and sent: three numbers each.
pub fn pack(marked: &[[i32; 3]]) -> Vec<i32> {
    marked.iter().flatten().copied().collect()
}

pub fn unpack(packed: &[i32]) -> Vec<[i32; 3]> {
    packed.as_chunks().0.to_vec()
}

/// What it gives its neighbours, weak and strong alike.
pub fn signal(in_village: bool) -> u8 {
    if in_village {
        15
    } else {
        0
    }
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
}
