//! The screens of the advanced clay and stone golems: six slots, each with a marker colour of its own. All places
//! are from the panel's top left.

use crate::golem_screens::inside;
use crate::golems::state::{GolemKind, GolemState};

pub const KINDS: [GolemKind; 2] = [GolemKind::AdvancedClay, GolemKind::AdvancedStone];

pub const SLOTS: [[f32; 2]; 6] = [
    [97.0, 17.0],
    [125.0, 17.0],
    [153.0, 17.0],
    [97.0, 54.0],
    [125.0, 54.0],
    [153.0, 54.0],
];

/// The clay golem's amount switch, `[x, y, w, h]`.
const AMOUNT: [f32; 4] = [72.0, 62.0, 18.0, 13.0];
/// Its button's number.
const AMOUNT_BUTTON: i32 = 22;
const ARROW: [f32; 2] = [8.0, 8.0];
const PLUS: f32 = 14.0;

/// What it says; one is drawn each time the screen opens.
pub const LINES: [&str; 6] = [
    "What?",
    "What golem uprising? I don't know anything about a golem uprising.",
    "Let me guess, you want me to carry something?",
    "Mwu ha ha ha ha ha ha ha ha ha ha ha ha ha ha ha ha ha ha ha ha ha ha ha!",
    "Don't worry, I'm definitely not plotting nothing.",
    "Why don't you go take a nap? You look sleepy. So very sleepy.",
];
/// How wide its lines may be, before they are scaled down.
pub const LINE_WIDTH: f32 = 72.0;

pub fn menu_name(kind: GolemKind) -> Option<&'static str> {
    match kind {
        GolemKind::AdvancedClay => Some("golem_clay_advanced"),
        GolemKind::AdvancedStone => Some("golem_stone_advanced"),
        _ => None,
    }
}

/// Where a slot's colour picker starts, which is its minus arrow; the swatch is at (8, 1) from there.
pub fn picker(slot: usize) -> [f32; 2] {
    let (column, row) = (slot % 3, slot / 3);
    [94.0 + 28.0 * column as f32, 5.0 + 37.0 * row as f32]
}

/// The slot whose picker the pointer is over; its colour's name shows then.
pub fn over_picker(at: [f32; 2]) -> Option<usize> {
    (0..SLOTS.len()).find(|&slot| {
        let [x, y] = picker(slot);
        inside([x, y, 22.0, 8.0], at)
    })
}

/// The number of the button at a place, as the original counts them: 0-5 a colour down, 6-11 up, 22 the amount.
pub fn button_at(kind: GolemKind, at: [f32; 2]) -> Option<i32> {
    for (slot, id) in (0..SLOTS.len()).zip(0..) {
        let [x, y] = picker(slot);
        if inside([x, y, ARROW[0], ARROW[1]], at) {
            return Some(id);
        }
        if inside([x + PLUS, y, ARROW[0], ARROW[1]], at) {
            return Some(id + 6);
        }
    }
    (kind.has_toggle() && inside(AMOUNT, at)).then_some(AMOUNT_BUTTON)
}

/// Presses a button; false for one this golem does not have.
pub fn press(golem: &mut GolemState, id: i32) -> bool {
    if !golem.kind.has_slot_colors() {
        return false;
    }
    match usize::try_from(id) {
        Ok(slot @ 0..6) => golem.cycle_slot_color(slot, false),
        Ok(button @ 6..12) => golem.cycle_slot_color(button - 6, true),
        _ if id == AMOUNT_BUTTON && golem.kind.has_toggle() => golem.flip_toggle(),
        _ => return false,
    }
    true
}

/// What the client's screen shows of a golem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    pub colors: [i8; 6],
    /// "Any amount".
    pub any_amount: bool,
}

impl View {
    pub fn of(golem: &GolemState) -> Self {
        Self {
            colors: std::array::from_fn(|slot| golem.slot_color(slot)),
            any_amount: golem.toggle,
        }
    }

    pub fn encode(self) -> [i32; 7] {
        let [a, b, c, d, e, f] = self.colors.map(i32::from);
        [a, b, c, d, e, f, self.any_amount.into()]
    }

    pub fn decode([a, b, c, d, e, f, any_amount]: [i32; 7]) -> Self {
        Self {
            colors: [a, b, c, d, e, f].map(|color| color.clamp(-1, 15) as i8),
            any_amount: any_amount != 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::golems::state::Core;
    use rekkit_core::grid::BlockPos;
    use rekkit_core::side::Direction;

    fn golem(kind: GolemKind) -> GolemState {
        GolemState::new(kind, Core::Basic, BlockPos::new(0, 0, 0), Direction::Up)
    }

    #[test]
    fn both_kinds_have_a_menu_and_six_slots() {
        for kind in KINDS {
            assert!(menu_name(kind).is_some());
            assert!(kind.screen().is_some());
            assert_eq!(kind.slots(), SLOTS.len());
        }
        assert_ne!(menu_name(KINDS[0]), menu_name(KINDS[1]));
        assert_eq!(menu_name(GolemKind::Clay), None);
    }

    #[test]
    fn slots_hold_a_stack_or_one_item() {
        assert_eq!(golem(GolemKind::AdvancedClay).slot_limit(), 64);
        assert_eq!(golem(GolemKind::AdvancedStone).slot_limit(), 1);
    }

    #[test]
    fn arrows_are_where_the_original_has_them() {
        let corners = [
            [94.0, 5.0],
            [122.0, 5.0],
            [150.0, 5.0],
            [94.0, 42.0],
            [122.0, 42.0],
            [150.0, 42.0],
        ];
        for kind in KINDS {
            for ([x, y], id) in corners.into_iter().zip(0..) {
                assert_eq!(button_at(kind, [x, y]), Some(id));
                assert_eq!(button_at(kind, [x + 7.9, y + 7.9]), Some(id));
                assert_eq!(button_at(kind, [x + 8.0, y]), None);
                assert_eq!(button_at(kind, [x + 14.0, y]), Some(id + 6));
                assert_eq!(button_at(kind, [x + 22.0, y]), None);
                assert_eq!(button_at(kind, [x, y + 8.0]), None);
            }
        }
    }

    #[test]
    fn only_the_clay_golem_has_the_amount_switch() {
        let (clay, stone) = (GolemKind::AdvancedClay, GolemKind::AdvancedStone);
        assert_eq!(button_at(clay, [72.0, 62.0]), Some(22));
        assert_eq!(button_at(clay, [89.9, 74.9]), Some(22));
        assert_eq!(button_at(clay, [90.0, 62.0]), None);
        assert_eq!(button_at(stone, [72.0, 62.0]), None);

        let mut clay = golem(clay);
        for any in [true, false] {
            assert!(press(&mut clay, 22));
            assert_eq!(View::of(&clay).any_amount, any);
        }
        let mut stone = golem(stone);
        assert!(!press(&mut stone, 22));
        assert!(!View::of(&stone).any_amount);
    }

    #[test]
    fn hovering_a_picker_names_its_color() {
        assert_eq!(over_picker([94.0, 5.0]), Some(0));
        assert_eq!(over_picker([115.9, 12.9]), Some(0));
        assert_eq!(over_picker([116.0, 5.0]), None);
        assert_eq!(over_picker([160.0, 45.0]), Some(5));
        assert_eq!(over_picker([97.0, 17.0]), None);
    }

    #[test]
    fn each_color_goes_round_alone_both_ways() {
        for kind in KINDS {
            for (slot, down) in (0..6_usize).zip(0..) {
                let mut golem = golem(kind);
                let mut expected = [-1; 6];
                for color in (0..16).chain([-1]) {
                    assert!(press(&mut golem, down + 6));
                    expected[slot] = color;
                    assert_eq!(View::of(&golem).colors, expected);
                }
                assert!(press(&mut golem, down));
                expected[slot] = 15;
                assert_eq!(View::of(&golem).colors, expected);
            }
        }
    }

    #[test]
    fn other_buttons_and_golems_change_nothing() {
        let mut advanced = golem(GolemKind::AdvancedClay);
        let before = advanced.clone();
        for id in [-1, 12, 21, 23, i32::MAX] {
            assert!(!press(&mut advanced, id));
        }
        assert_eq!(advanced, before);
        let mut plain = golem(GolemKind::Clay);
        let before = plain.clone();
        assert!(!press(&mut plain, 0));
        assert!(!press(&mut plain, 22));
        assert_eq!(plain, before);
    }

    #[test]
    fn view_survives_the_way_to_the_client() {
        let mut golem = golem(GolemKind::AdvancedClay);
        for id in [0, 7, 7, 11, 22] {
            assert!(press(&mut golem, id));
        }
        let view = View::decode(View::of(&golem).encode());
        assert_eq!(view, View::of(&golem));
        assert_eq!(view.colors, [15, 1, -1, -1, -1, 0]);
        assert!(view.any_amount);
        assert_eq!(View::decode([99, -9, 0, 0, 0, 0, 0]).colors[..2], [15, -1]);
    }
}
