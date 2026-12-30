//! The luggage's screen (`GuiLuggage`, `ContainerLuggage`).

const COLUMNS: usize = 9;
const PITCH: f32 = 18.0;
const FIRST: [f32; 2] = [8.0, 18.0];

pub fn size(special: bool) -> [f32; 2] {
    [176.0, if special { 221.0 } else { 167.0 }]
}

/// Where the player's slots begin.
pub fn inventory(special: bool) -> [f32; 2] {
    [8.0, if special { 139.0 } else { 85.0 }]
}

/// The slots of a luggage with `count` of them.
pub fn slots(count: usize) -> impl Iterator<Item = [f32; 2]> {
    (0..count).map(|slot| {
        let (column, row) = (slot % COLUMNS, slot / COLUMNS);
        [
            FIRST[0] + column as f32 * PITCH,
            FIRST[1] + row as f32 * PITCH,
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::luggage::inventory;

    #[test]
    fn the_last_slots_stand_where_the_original_has_them() {
        let last = |count| slots(count).last();
        assert_eq!(last(inventory::NORMAL), Some([152.0, 54.0]));
        assert_eq!(last(inventory::SPECIAL), Some([152.0, 108.0]));
    }
}
