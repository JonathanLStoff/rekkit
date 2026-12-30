//! The screens of the clay, stone, tallow and wood golems and of the iron guardian: where their parts are, what a
//! click changes and what they say. All places are from the panel's top left.

use crate::golems::state::{Core, GolemKind, GolemState, TallowJob, TargetSwitch, Targets};

pub const SIZE: [f32; 2] = [176.0, 166.0];

/// The kinds with a screen here.
pub const KINDS: [GolemKind; 5] = [
    GolemKind::Clay,
    GolemKind::Wood,
    GolemKind::Stone,
    GolemKind::Tallow,
    GolemKind::IronGuardian,
];

/// The marker colours' names, white first.
pub const COLOR_NAMES: [&str; 16] = [
    "White",
    "Orange",
    "Magenta",
    "Light Blue",
    "Yellow",
    "Lime",
    "Pink",
    "Gray",
    "Light Gray",
    "Cyan",
    "Purple",
    "Blue",
    "Brown",
    "Green",
    "Red",
    "Black",
];

/// The marker colours, 0xRRGGBB.
pub const COLORS: [u32; 16] = [
    0xF0_F0F0, 0xEB_8844, 0xC3_54CD, 0x66_89D3, 0xDE_CF2A, 0x41_CD34, 0xD8_8198, 0x43_4343,
    0xA0_A0A0, 0x28_7697, 0x7B_2FBE, 0x25_3192, 0x51_301A, 0x3B_511A, 0xB3_312C, 0x1E_1B1B,
];

pub fn color_name(color: i8) -> &'static str {
    let index = usize::try_from(color).ok();
    index
        .and_then(|i| COLOR_NAMES.get(i).copied())
        .unwrap_or("Any color")
}

/// None for "any", which has no swatch.
pub fn color_rgb(color: i8) -> Option<u32> {
    COLORS.get(usize::try_from(color).ok()?).copied()
}

/// The menu type of a golem's screen. One with the intelligence core has its own, as it has other slots.
pub fn menu_name(kind: GolemKind, smart: bool) -> Option<&'static str> {
    Some(match (kind, smart) {
        (GolemKind::Clay, false) => "golem_clay",
        (GolemKind::Clay, true) => "golem_clay_smart",
        (GolemKind::Stone, false) => "golem_stone",
        (GolemKind::Stone, true) => "golem_stone_smart",
        (GolemKind::Tallow, false) => "golem_tallow",
        (GolemKind::Tallow, true) => "golem_tallow_smart",
        (GolemKind::Wood, false) => "golem_wood",
        (GolemKind::Wood, true) => "golem_wood_smart",
        (GolemKind::IronGuardian, false) => "golem_iron",
        (GolemKind::IronGuardian, true) => "golem_iron_smart",
        _ => return None,
    })
}

pub fn menus() -> impl Iterator<Item = (GolemKind, bool)> {
    KINDS
        .into_iter()
        .flat_map(|kind| [(kind, false), (kind, true)])
}

/// The golem a menu type is for, and whether it has the intelligence core.
pub fn menu_of(name: &str) -> Option<(GolemKind, bool)> {
    menus().find(|&(kind, smart)| menu_name(kind, smart) == Some(name))
}

pub fn slots(kind: GolemKind, smart: bool) -> &'static [[f32; 2]] {
    match (kind, smart) {
        (GolemKind::Clay | GolemKind::Stone, false) => &[[142.0, 22.0]],
        (GolemKind::Clay | GolemKind::Stone, true) => {
            &[[142.0, 22.0], [129.0, 48.0], [155.0, 48.0]]
        }
        (GolemKind::Tallow, false) => &[[144.0, 22.0]],
        (GolemKind::Tallow, true) => &[[144.0, 22.0], [144.0, 48.0]],
        (GolemKind::Wood, true) => &[[144.0, 16.0], [144.0, 44.0]],
        _ => &[],
    }
}

/// How many of the shown slots hold something. The original's smart tallow golem shows a second slot that its
/// inventory of one does not have.
pub fn usable_slots(kind: GolemKind, smart: bool) -> usize {
    slots(kind, smart).len().min(kind.slots())
}

/// How many more of an item fit in a slot with `held` of the same.
pub fn room(slot_limit: u32, item_limit: u32, held: u32) -> u32 {
    slot_limit.min(item_limit).saturating_sub(held)
}

/// The x of the colour picker's minus arrow; its swatch and plus arrow are 8 and 14 further right.
pub fn picker_x(kind: GolemKind) -> Option<f32> {
    match kind {
        GolemKind::Clay | GolemKind::Stone => Some(139.0),
        GolemKind::Tallow => Some(141.0),
        _ => None,
    }
}

pub const PICKER_Y: f32 = 10.0;
const ARROW: [f32; 2] = [8.0, 8.0];
const PLUS: f32 = 14.0;
/// The clay golem's amount switch, `[x, y, w, h]`.
const AMOUNT: [f32; 4] = [102.0, 50.0, 18.0, 13.0];

/// The guardian's check of this target, `[x, y, w, h]`.
pub fn check(switch: TargetSwitch) -> [f32; 4] {
    let row = match switch {
        TargetSwitch::Hostiles => 0.0,
        TargetSwitch::Animals => 1.0,
        TargetSwitch::Players => 2.0,
        TargetSwitch::Creepers => 3.0,
    };
    [124.0, 5.0 + 16.0 * row, 13.0, 13.0]
}

/// A check's label and its 0xRRGGBB.
pub fn check_label(switch: TargetSwitch) -> (&'static str, u32) {
    match switch {
        TargetSwitch::Hostiles => ("Monsters", 0xFF_CCCC),
        TargetSwitch::Animals => ("Animals", 0xFF_FFCC),
        TargetSwitch::Players => ("Players", 0xCC_CCFF),
        TargetSwitch::Creepers => ("Creepers", 0xCC_FFCC),
    }
}

pub fn inside([x, y, w, h]: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= x && at[1] >= y && at[0] < x + w && at[1] < y + h
}

/// Whether the pointer is over the colour picker, which then shows the colour's name.
pub fn over_picker(kind: GolemKind, at: [f32; 2]) -> bool {
    picker_x(kind).is_some_and(|x| inside([x, PICKER_Y, 22.0, 8.0], at))
}

/// The number of the button at a place, as the original counts them.
pub fn button_at(kind: GolemKind, smart: bool, at: [f32; 2]) -> Option<i32> {
    if let Some(x) = picker_x(kind) {
        let arrow = |x| inside([x, PICKER_Y, ARROW[0], ARROW[1]], at);
        if arrow(x) {
            return Some(0);
        }
        if arrow(x + PLUS) {
            return Some(1);
        }
    }
    match kind {
        GolemKind::Clay => inside(AMOUNT, at).then_some(2),
        GolemKind::IronGuardian if smart => (0..)
            .zip(TargetSwitch::ALL)
            .find(|&(_, switch)| inside(check(switch), at))
            .map(|(id, _)| id),
        _ => None,
    }
}

/// How the golem in the screen holds its head: the yaw from its body and the pitch, in degrees. A wood golem
/// without the intelligence core hangs it.
pub fn head(kind: GolemKind, smart: bool) -> [f32; 2] {
    match (kind, smart) {
        (GolemKind::Wood, false) => [-10.0, 30.0],
        (GolemKind::Wood, true) => [17.0, 3.0],
        _ => [20.0, 3.0],
    }
}

/// Presses a button; false for one this golem does not have. `pvp` is whether players may fight on this server.
pub fn press(golem: &mut GolemState, id: i32, pvp: bool) -> bool {
    match (golem.kind, id) {
        (GolemKind::Clay | GolemKind::Stone | GolemKind::Tallow, 0 | 1) => {
            golem.cycle_color(id == 1);
        }
        (GolemKind::Clay, 2) => golem.flip_toggle(),
        (GolemKind::IronGuardian, _) if golem.core == Core::Intelligence => {
            let switch = usize::try_from(id).ok();
            let Some(&switch) = switch.and_then(|i| TargetSwitch::ALL.get(i)) else {
                return false;
            };
            golem.flip_target(switch, pvp);
        }
        _ => return false,
    }
    true
}

/// What the client's screen shows of a golem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    pub color: i8,
    /// "Any amount".
    pub any_amount: bool,
    pub targets: Targets,
    pub job: TallowJob,
}

impl View {
    pub fn of(golem: &GolemState) -> Self {
        Self {
            color: golem.color,
            any_amount: golem.toggle,
            targets: golem.targets(),
            job: golem.tallow_job,
        }
    }

    pub fn encode(self) -> [i32; 4] {
        [
            self.color.into(),
            self.any_amount.into(),
            self.targets.bits().into(),
            self.job as i32,
        ]
    }

    pub fn decode([color, any_amount, targets, job]: [i32; 4]) -> Self {
        Self {
            color: color.clamp(-1, 15) as i8,
            any_amount: any_amount != 0,
            targets: Targets::from_bits((targets & 15) as u8),
            job: if job == TallowJob::Alembic as i32 {
                TallowJob::Alembic
            } else {
                TallowJob::Crucible
            },
        }
    }
}

pub fn amount_text(any_amount: bool) -> &'static str {
    if any_amount {
        "Any amount"
    } else {
        "Precise amount"
    }
}

/// What the golem says, and how wide its lines may be.
pub fn line(kind: GolemKind, smart: bool, job: TallowJob) -> (&'static str, f32) {
    match (kind, smart) {
        (GolemKind::Clay, _) => (
            "What do you want me to keep in this container, Master?",
            96.0,
        ),
        (GolemKind::Stone, _) => (
            "Master, should I move everything from this container, or something specific?",
            96.0,
        ),
        (GolemKind::Tallow, _) => (
            match job {
                TallowJob::Crucible => {
                    "If you give me a bucket, Master, I shall keep the crucible filled with water."
                }
                TallowJob::Alembic => {
                    "I shall gather the essences from the alembic for you Master. I only need phials or a place to get them."
                }
            },
            96.0,
        ),
        (GolemKind::Wood, false) => (
            "Sorry Master, I am just a simple Wood Golem and much too dumb for anything complicated.",
            130.0,
        ),
        (GolemKind::Wood, true) => (
            "Master, do you want me to pick up something specific or continue picking up everything?",
            96.0,
        ),
        (GolemKind::IronGuardian, false) => (
            "I will protect this area from any hostile monsters, Master.",
            130.0,
        ),
        (GolemKind::IronGuardian, true) => (
            "What kind of enemies do you wish me to attack, Master?",
            80.0,
        ),
        _ => ("", 96.0),
    }
}

/// Breaks a text at its spaces into lines of at most `most`; a longer word has a line of its own.
pub fn wrap(text: &str, most: f32, width: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        if let Some(last) = lines.last_mut() {
            let longer = format!("{last} {word}");
            if width(&longer) <= most {
                *last = longer;
                continue;
            }
        }
        lines.push(word.to_owned());
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use rekkit_core::grid::BlockPos;
    use rekkit_core::side::Direction;

    fn golem(kind: GolemKind, core: Core) -> GolemState {
        GolemState::new(kind, core, BlockPos::new(0, 0, 0), Direction::Up)
    }

    #[test]
    fn every_menu_has_its_own_name() {
        assert_eq!(menus().count(), 10);
        for (kind, smart) in menus() {
            let name = menu_name(kind, smart).unwrap();
            assert_eq!(menu_of(name), Some((kind, smart)));
        }
        assert_eq!(menu_name(GolemKind::AdvancedClay, true), None);
        assert_eq!(menu_name(GolemKind::Straw, false), None);
        assert_eq!(menu_of("hungry_chest"), None);
    }

    #[test]
    fn color_names_on_hover() {
        assert_eq!(color_name(-1), "Any color");
        assert_eq!(color_name(0), "White");
        assert_eq!(color_name(3), "Light Blue");
        assert_eq!(color_name(15), "Black");
        assert!(over_picker(GolemKind::Clay, [139.0, 10.0]));
        assert!(over_picker(GolemKind::Clay, [160.9, 17.9]));
        assert!(!over_picker(GolemKind::Clay, [161.0, 10.0]));
        assert!(!over_picker(GolemKind::Tallow, [140.0, 10.0]));
        assert!(!over_picker(GolemKind::Wood, [145.0, 12.0]));
    }

    #[test]
    fn swatches_are_the_markers_colors() {
        assert_eq!(color_rgb(-1), None);
        assert_eq!(color_rgb(16), None);
        let original = [
            15790320, 15435844, 12801229, 6719955, 14602026, 4312372, 14188952, 4408131, 10526880,
            2651799, 8073150, 2437522, 5320730, 3887386, 11743532, 1973019,
        ];
        assert_eq!(COLORS, original);
    }

    #[test]
    fn slots_follow_the_core() {
        for (kind, smart) in menus() {
            let core = if smart {
                Core::Intelligence
            } else {
                Core::Basic
            };
            assert_eq!(usable_slots(kind, smart), kind.active_slots(core));
        }
        assert_eq!(slots(GolemKind::Tallow, true).len(), 2);
        assert_eq!(usable_slots(GolemKind::Tallow, true), 1);
    }

    #[test]
    fn room_is_the_smaller_limit() {
        assert_eq!(room(64, 64, 40), 24);
        assert_eq!(room(64, 16, 0), 16);
        assert_eq!(room(1, 64, 0), 1);
        assert_eq!(room(1, 64, 3), 0);
    }

    #[test]
    fn arrows_and_switches_are_where_the_original_has_them() {
        use GolemKind::{Clay, IronGuardian, Stone, Tallow, Wood};
        assert_eq!(button_at(Clay, false, [139.0, 10.0]), Some(0));
        assert_eq!(button_at(Clay, false, [147.0, 10.0]), None);
        assert_eq!(button_at(Stone, false, [160.9, 17.9]), Some(1));
        assert_eq!(button_at(Tallow, false, [140.0, 12.0]), None);
        assert_eq!(button_at(Tallow, false, [155.0, 12.0]), Some(1));
        assert_eq!(button_at(Clay, false, [102.0, 50.0]), Some(2));
        assert_eq!(button_at(Clay, false, [120.0, 50.0]), None);
        assert_eq!(button_at(Stone, false, [105.0, 55.0]), None);
        assert_eq!(button_at(Wood, true, [143.0, 14.0]), None);
        for (id, y) in [(0, 11.0), (1, 27.0), (2, 43.0), (3, 59.0)] {
            assert_eq!(button_at(IronGuardian, true, [130.0, y]), Some(id));
            assert_eq!(button_at(IronGuardian, false, [130.0, y]), None);
        }
        assert_eq!(button_at(IronGuardian, true, [130.0, 19.0]), None);
    }

    #[test]
    fn color_goes_round_both_ways() {
        for kind in [GolemKind::Clay, GolemKind::Stone, GolemKind::Tallow] {
            let mut golem = golem(kind, Core::Basic);
            for color in (0..16).chain([-1]) {
                assert!(press(&mut golem, 1, true));
                assert_eq!(golem.color, color);
            }
            assert!(press(&mut golem, 0, true));
            assert_eq!(golem.color, 15);
        }
    }

    #[test]
    fn only_the_clay_golem_has_the_amount_switch() {
        let mut clay = golem(GolemKind::Clay, Core::Basic);
        assert_eq!(amount_text(clay.toggle), "Precise amount");
        assert!(press(&mut clay, 2, true));
        assert_eq!(amount_text(clay.toggle), "Any amount");
        for kind in [GolemKind::Stone, GolemKind::Tallow, GolemKind::Wood] {
            let mut other = golem(kind, Core::Intelligence);
            let before = other.clone();
            assert!(!press(&mut other, 2, true));
            assert_eq!(other, before);
        }
    }

    #[test]
    fn checks_change_only_their_own_target_and_need_the_core() {
        let mut smart = golem(GolemKind::IronGuardian, Core::Intelligence);
        for (id, bits) in [(0, 0), (1, 2), (2, 6), (3, 14), (0, 15)] {
            assert!(press(&mut smart, id, true));
            assert_eq!(smart.targets().bits(), bits);
        }
        assert!(!press(&mut smart, 4, true));
        assert!(!press(&mut smart, -1, true));
        let mut plain = golem(GolemKind::IronGuardian, Core::Basic);
        assert!(!press(&mut plain, 1, true));
        assert_eq!(plain.targets().bits(), 1);
    }

    #[test]
    fn the_players_check_stays_off_without_pvp() {
        let mut smart = golem(GolemKind::IronGuardian, Core::Intelligence);
        // Pressed all the same: the original clicks.
        assert!(press(&mut smart, 2, false));
        assert_eq!(smart.targets().bits(), 1);
        assert!(press(&mut smart, 2, true));
        assert_eq!(smart.targets().bits(), 5);
        assert!(press(&mut smart, 2, false));
        assert_eq!(smart.targets().bits(), 1);
    }

    #[test]
    fn only_the_simple_wood_golem_hangs_its_head() {
        for kind in GolemKind::ALL {
            for smart in [false, true] {
                let [_, pitch] = head(kind, smart);
                assert_eq!(pitch > 3.0, kind == GolemKind::Wood && !smart);
            }
        }
    }

    #[test]
    fn view_survives_the_way_to_the_client() {
        let mut golem = golem(GolemKind::Clay, Core::Basic);
        assert_eq!(View::decode(View::of(&golem).encode()), View::of(&golem));
        press(&mut golem, 0, true);
        press(&mut golem, 2, true);
        golem.tallow_job = TallowJob::Alembic;
        let view = View::decode(View::of(&golem).encode());
        assert_eq!(view, View::of(&golem));
        assert_eq!((view.color, view.any_amount), (15, true));
        assert_eq!(View::decode([99, 0, -1, 7]).color, 15);
    }

    #[test]
    fn lines_follow_core_and_work() {
        let said = |kind, smart, job| line(kind, smart, job).0;
        let (water, essence) = (TallowJob::Crucible, TallowJob::Alembic);
        assert!(said(GolemKind::Tallow, false, water).contains("bucket"));
        assert!(said(GolemKind::Tallow, false, essence).contains("phials"));
        assert!(said(GolemKind::Wood, false, water).contains("too dumb"));
        assert!(said(GolemKind::Wood, true, water).contains("something specific"));
        assert!(menus().all(|(kind, smart)| !said(kind, smart, water).is_empty()));
    }

    #[test]
    fn text_breaks_at_spaces() {
        let width = |text: &str| text.len() as f32;
        assert_eq!(wrap("one two three", 7.0, width), ["one two", "three"]);
        assert_eq!(
            wrap("a verylongword b", 5.0, width),
            ["a", "verylongword", "b"]
        );
        assert!(wrap("", 5.0, width).is_empty());
    }
}
