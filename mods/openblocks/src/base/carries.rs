//! Which side of a block something can stand on or hang from, as the original's game answers it
//! (`Block#isSideSolid` in Forge for 1.7.10). Today's word for it, a sturdy face, also says yes to
//! glass and ice and no to a hopper's top.

use rekkit_core::side::Direction;

/// Whether `side` of the block `id` carries something. `full` says whether it is an opaque cube
/// that passes on a signal, today's words for a normal cube; `property` reads one of its state.
pub fn carries<S: AsRef<str>>(
    id: &str,
    full: bool,
    side: Direction,
    property: impl Fn(&str) -> Option<S>,
) -> bool {
    let is = |key: &str, value: &str| property(key).is_some_and(|found| found.as_ref() == value);
    let up = side == Direction::Up;
    match id {
        "openblocks:tank" | "minecraft:redstone_block" => return true,
        "minecraft:hopper" => return up,
        "minecraft:farmland" => return !matches!(side, Direction::Up | Direction::Down),
        "minecraft:snow" => return is("layers", "8"),
        "minecraft:piston" | "minecraft:sticky_piston" => return false,
        _ => {}
    }
    match shape(&property) {
        Shape::Slab => is("type", "top") && up || is("type", "double") && full,
        Shape::Stairs => up && is("half", "top") || is("facing", name(side)),
        Shape::Other => full,
    }
}

/// Whether a trapdoor of 1.7.10 can be hung on the block (`BlockTrapDoor`), whichever its side.
pub fn holds_trapdoor<S: AsRef<str>>(
    id: &str,
    full: bool,
    property: impl Fn(&str) -> Option<S>,
) -> bool {
    let named = ["minecraft:glowstone", "minecraft:redstone_block"].contains(&id);
    let piston = ["minecraft:piston", "minecraft:sticky_piston"].contains(&id);
    named || full && !piston || shape(&property) != Shape::Other
}

#[derive(PartialEq, Eq)]
enum Shape {
    Slab,
    Stairs,
    Other,
}

/// By the names of its state, which slabs and stairs of every mod share.
fn shape<S: AsRef<str>>(property: impl Fn(&str) -> Option<S>) -> Shape {
    let kind = property("type");
    if kind.is_some_and(|kind| ["top", "bottom", "double"].contains(&kind.as_ref())) {
        return Shape::Slab;
    }
    let corner = property("shape");
    let stairs = corner.is_some_and(|corner| {
        let corner = corner.as_ref();
        corner == "straight" || corner.starts_with("inner_") || corner.starts_with("outer_")
    });
    if stairs {
        Shape::Stairs
    } else {
        Shape::Other
    }
}

fn name(side: Direction) -> &'static str {
    match side {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sides that carry, by their first letters.
    fn sides(id: &str, full: bool, state: &[(&str, &str)]) -> String {
        let read = |key: &str| state.iter().find(|(name, _)| *name == key).map(|(_, v)| *v);
        let carrying = Direction::ALL
            .into_iter()
            .filter(|&side| carries(id, full, side, read));
        carrying.map(|side| &name(side)[..1]).collect()
    }

    #[test]
    fn a_whole_opaque_cube_carries_on_every_side() {
        assert_eq!(sides("minecraft:stone", true, &[]), "dunswe");
        assert_eq!(sides("othermod:marble", true, &[]), "dunswe");
        assert_eq!(sides("minecraft:redstone_block", false, &[]), "dunswe");
        assert_eq!(sides("othermod:pipe", false, &[]), "");
        for id in ["glass", "ice", "frosted_ice", "glowstone", "oak_leaves"] {
            assert_eq!(sides(&format!("minecraft:{id}"), false, &[]), "");
        }
        assert_eq!(sides("minecraft:piston", true, &[("facing", "up")]), "");
    }

    #[test]
    fn a_slab_carries_on_top_when_it_is_the_upper_one() {
        let slab = |kind| sides("minecraft:oak_slab", kind == "double", &[("type", kind)]);
        assert_eq!(
            [slab("bottom"), slab("top"), slab("double")],
            ["", "u", "dunswe"]
        );
        // A chest has a `type` too.
        assert_eq!(sides("minecraft:chest", false, &[("type", "left")]), "");
    }

    #[test]
    fn stairs_carry_at_their_back_and_on_top_when_upside_down() {
        let stairs = |half| {
            let state = [("facing", "west"), ("half", half), ("shape", "straight")];
            sides("minecraft:stone_stairs", false, &state)
        };
        assert_eq!([stairs("bottom"), stairs("top")], ["w", "uw"]);
        // A rail has a `shape` too.
        assert_eq!(
            sides("minecraft:rail", false, &[("shape", "north_south")]),
            ""
        );
    }

    #[test]
    fn some_blocks_have_their_own_sides() {
        assert_eq!(sides("minecraft:snow", false, &[("layers", "8")]), "dunswe");
        assert_eq!(sides("minecraft:snow", true, &[("layers", "7")]), "");
        assert_eq!(sides("minecraft:farmland", false, &[]), "nswe");
        assert_eq!(sides("minecraft:hopper", false, &[("facing", "down")]), "u");
        assert_eq!(sides("openblocks:tank", false, &[]), "dunswe");
    }

    #[test]
    fn a_trapdoor_hangs_on_more() {
        let holds = |id: &str, full, state: &[(&str, &str)]| {
            let read = |key: &str| state.iter().find(|(name, _)| *name == key).map(|(_, v)| *v);
            holds_trapdoor(id, full, read)
        };
        assert!(holds("minecraft:stone", true, &[]));
        assert!(holds("minecraft:glowstone", false, &[]));
        assert!(holds("minecraft:oak_slab", false, &[("type", "bottom")]));
        assert!(holds(
            "minecraft:oak_stairs",
            false,
            &[("shape", "outer_left")]
        ));
        for id in ["glass", "farmland", "hopper", "snow"] {
            assert!(!holds(&format!("minecraft:{id}"), false, &[]));
        }
    }
}
