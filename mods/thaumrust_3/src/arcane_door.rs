//! Arcane door: who opens it, what the plates beside it do, and how it is hung (`BlockArcaneDoor`,
//! `ItemArcaneDoor`). Owner, guests and coming back are in [`crate::warding`].

use crate::warding::{Person, Ward};

pub const BLOCK: &str = crate::warding::DOOR;

pub const REFUSAL: &str = "The door refuses to budge.";
/// The sound of a refusal, its volume and its pitch.
pub const REFUSED: (&str, f32, f32) = ("thaumrust_3:doorfail", 0.66, 1.0);

/// Either sound comes at random, whichever way the door moves, as in the original.
const SOUNDS: [&str; 2] = [
    "minecraft:block.wooden_door.open",
    "minecraft:block.wooden_door.close",
];

/// The sound of a moving door and its pitch, from two random numbers in 0..1.
pub fn sound(which: f32, pitch: f32) -> (&'static str, f32) {
    let [open, close] = SOUNDS;
    let sound = if which < 0.5 { open } else { close };
    (sound, pitch * 0.1 + 0.9)
}

/// Whether the door is open after a player's click. None: it refuses.
pub fn clicked(ward: &Ward, player: &Person, open: bool) -> Option<bool> {
    ward.may_use(player).then_some(!open)
}

/// Whether the door must be open by the plates on the four sides of one half: each with its ward and whether it is
/// pressed. None: no plate here has an owner who may open the door, so it stays as it is.
pub fn plates_want<'a>(
    door: &Ward,
    plates: impl IntoIterator<Item = (&'a Ward, bool)>,
) -> Option<bool> {
    let theirs = plates
        .into_iter()
        .filter(|(plate, _)| plate.works_door(door));
    // One pressed plate outweighs any number of others.
    theirs.map(|(_, pressed)| pressed).max()
}

/// The way a player with this yaw looks, which a new door faces.
pub fn facing(yaw: f32) -> &'static str {
    let quarter = (f64::from(yaw) * 4.0 / 360.0 + 0.5).floor() as i64;
    ["south", "west", "north", "east"][(quarter & 3) as usize]
}

/// The step to the left of someone who looks along `facing`; to the right is its opposite.
pub fn left_of(facing: &str) -> [i32; 3] {
    match facing {
        "south" => [1, 0, 0],
        "west" => [0, 0, 1],
        "north" => [-1, 0, 0],
        _ => [0, 0, -1],
    }
}

/// What stands on one side of a new door, beside both halves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Side {
    /// How many of the two are whole solid blocks.
    pub solid: u8,
    /// Whether one of them is an arcane door.
    pub door: bool,
}

pub fn hinge(left: Side, right: Side) -> &'static str {
    if (left.door && !right.door) || right.solid > left.solid {
        "right"
    } else {
        "left"
    }
}

/// Whether a broken half drops the door: only the lower one, and only while wards are not enforced.
pub fn drops(half: Option<&str>, enforced: bool) -> bool {
    !enforced && half == Some("lower")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::warding::{Access, Guest};

    fn person(name: &str, id: u128) -> Person {
        Person {
            name: name.into(),
            id: Some(id),
        }
    }

    fn ward(owner: &Person, guests: &[(&Person, Access)]) -> Ward {
        let guests = guests.iter().map(|&(person, access)| Guest {
            person: person.clone(),
            access,
        });
        Ward {
            owner: Some(owner.clone()),
            guests: guests.collect(),
        }
    }

    #[test]
    fn the_owner_and_both_levels_of_guests_move_it_and_nobody_else() {
        let [ann, bob, cid, dan] =
            [("Ann", 1), ("Bob", 2), ("Cid", 3), ("Dan", 4)].map(|(name, id)| person(name, id));
        let door = ward(&ann, &[(&bob, Access::Use), (&cid, Access::Share)]);
        for player in [&ann, &bob, &cid] {
            assert_eq!(clicked(&door, player, false), Some(true));
            assert_eq!(clicked(&door, player, true), Some(false));
        }
        for open in [false, true] {
            assert_eq!(clicked(&door, &dan, open), None);
            assert_eq!(clicked(&Ward::default(), &ann, open), None);
        }
    }

    #[test]
    fn plates_whose_owner_may_open_it_move_it() {
        let [ann, bob, dan] = [("Ann", 1), ("Bob", 2), ("Dan", 4)].map(|(n, id)| person(n, id));
        let door = ward(&ann, &[(&bob, Access::Use)]);
        let own = ward(&ann, &[]);
        let guests = ward(&bob, &[]);
        // The door's people are only guests of this plate.
        let shared = ward(&dan, &[(&ann, Access::Use), (&bob, Access::Share)]);
        let strange = ward(&dan, &[]);
        let nobodys = Ward::default();
        for plate in [&own, &guests] {
            assert_eq!(plates_want(&door, [(plate, true)]), Some(true));
            assert_eq!(plates_want(&door, [(plate, false)]), Some(false));
        }
        for plate in [&strange, &shared, &nobodys] {
            assert_eq!(plates_want(&door, [(plate, true)]), None);
            assert_eq!(plates_want(&nobodys, [(plate, true)]), None);
        }
        assert_eq!(plates_want(&door, []), None);
        let mixed = [(&own, false), (&guests, true), (&own, false)];
        assert_eq!(plates_want(&door, mixed), Some(true));
        let mixed = [(&own, false), (&strange, true)];
        assert_eq!(plates_want(&door, mixed), Some(false));
    }

    #[test]
    fn it_faces_the_way_its_placer_looks() {
        let cases = [
            (0.0, "south"),
            (44.9, "south"),
            (45.0, "west"),
            (180.0, "north"),
            (-180.0, "north"),
            (-90.0, "east"),
            (270.0, "east"),
            (-45.1, "east"),
            (-45.0, "south"),
        ];
        for (yaw, expected) in cases {
            assert_eq!(facing(yaw), expected, "{yaw}");
        }
        // As `placeDoorBlock` counts: south looks towards +z, with +x on the left.
        assert_eq!(left_of("south"), [1, 0, 0]);
        assert_eq!(left_of("west"), [0, 0, 1]);
        assert_eq!(left_of("north"), [-1, 0, 0]);
        assert_eq!(left_of("east"), [0, 0, -1]);
    }

    #[test]
    fn it_hinges_on_the_side_with_more_blocks_or_away_from_its_twin() {
        let side = |solid, door| Side { solid, door };
        let none = Side::default();
        assert_eq!(hinge(none, none), "left");
        assert_eq!(hinge(none, side(1, false)), "right");
        assert_eq!(hinge(side(1, false), side(1, false)), "left");
        assert_eq!(hinge(side(1, false), side(2, false)), "right");
        assert_eq!(hinge(side(0, true), none), "right");
        assert_eq!(hinge(none, side(0, true)), "left");
        assert_eq!(hinge(side(0, true), side(0, true)), "left");
        assert_eq!(hinge(side(2, true), none), "right");
    }

    #[test]
    fn either_sound_a_little_lower_at_random() {
        assert_eq!(sound(0.0, 0.0), (SOUNDS[0], 0.9));
        assert_eq!(sound(0.5, 1.0), (SOUNDS[1], 1.0));
    }

    #[test]
    fn only_the_lower_half_drops_and_only_without_wards() {
        assert!(drops(Some("lower"), false));
        assert!(!drops(Some("upper"), false));
        assert!(!drops(Some("lower"), true));
    }
}
