pub const SIZE: [f32; 2] = [176.0, 142.0];
pub const SLOT: [f32; 2] = [80.0, 23.0];
pub const INVENTORY: [f32; 2] = [8.0, 60.0];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub from: [f32; 4],
    pub to: [f32; 4],
}

pub fn panel([w, h]: [f32; 2]) -> [Piece; 9] {
    let piece = |from, to| Piece { from, to };
    [
        piece([19.0, 5.0, 1.0, 1.0], [2.0, 2.0, w - 4.0, h - 4.0]),
        piece([4.0, 5.0, 1.0, 3.0], [4.0, 0.0, w - 7.0, 3.0]),
        piece([14.0, 5.0, 1.0, 3.0], [3.0, h - 3.0, w - 7.0, 3.0]),
        piece([0.0, 9.0, 3.0, 1.0], [0.0, 4.0, 3.0, h - 7.0]),
        piece([8.0, 5.0, 3.0, 1.0], [w - 3.0, 3.0, 3.0, h - 7.0]),
        piece([0.0, 5.0, 4.0, 4.0], [0.0, 0.0, 4.0, 4.0]),
        piece([5.0, 5.0, 3.0, 3.0], [w - 3.0, 0.0, 3.0, 3.0]),
        piece([11.0, 5.0, 3.0, 3.0], [0.0, h - 3.0, 3.0, 3.0]),
        piece([15.0, 5.0, 4.0, 4.0], [w - 4.0, h - 4.0, 4.0, 4.0]),
    ]
}

pub fn slot_frame([x, y]: [f32; 2]) -> Piece {
    Piece {
        from: [0.0, 20.0, 18.0, 18.0],
        to: [x - 1.0, y - 1.0, 18.0, 18.0],
    }
}

pub fn player_slots([left, top]: [f32; 2]) -> impl Iterator<Item = [f32; 2]> {
    [0.0, 18.0, 36.0, 58.0]
        .into_iter()
        .flat_map(move |down| (0..9u8).map(move |i| [left + f32::from(i) * 18.0, top + down]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_covers_the_screen_to_its_edges() {
        let pieces = panel(SIZE);
        let far = |i: usize| {
            pieces
                .iter()
                .map(|p| p.to[i] + p.to[i + 2])
                .fold(0.0, f32::max)
        };
        assert_eq!([far(0), far(1)], SIZE);
    }

    #[test]
    fn slots_stand_where_the_container_puts_them() {
        assert_eq!(slot_frame(SLOT).to, [79.0, 22.0, 18.0, 18.0]);
        let slots: Vec<_> = player_slots(INVENTORY).collect();
        assert_eq!(slots.len(), 36);
        assert_eq!(slots[0], [8.0, 60.0]);
        assert_eq!(slots[26], [152.0, 96.0]);
        assert_eq!(slots[27], [8.0, 118.0]);
    }
}
