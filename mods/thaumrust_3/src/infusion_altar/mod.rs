//! Infusion altar (`TileInfusionWorkbench`, `ContainerInfusionWorkbench`): its slots and which result it shows. The
//! rest of its rules are the arcane worktable's, which has the same slots in the same order.

pub mod sources;
pub mod structure;

pub use crate::arcane_worktable::{
    GRID, OUTPUT, Route, SLOTS, Viewers, WAND, accepts, charge, player_slot, route,
};

use crate::arcane_worktable;
use crate::aspects::list::AspectList;
use crate::items::wand_vis::{self, Payment};
use sources::Sources;

/// The entry of the block entity with the id of the wand on it, null for none, which clients draw.
pub const WAND_KEY: &str = "wand";

/// The screen: its size, and where the player's inventory starts.
pub const SCREEN: [f32; 2] = [176.0, 187.0];
pub const INVENTORY: [f32; 2] = [8.0, 106.0];

/// Where the slots are on the screen, in index order.
pub fn places() -> Vec<[f32; 2]> {
    let grid = (0u8..3).flat_map(|row| (0u8..3).map(move |col| [col, row]));
    let grid = grid.map(|[col, row]| [36.0 + 20.0 * f32::from(col), 8.0 + 20.0 * f32::from(row)]);
    [[132.0, 28.0], [132.0, 61.0]]
        .into_iter()
        .chain(grid)
        .collect()
}

/// A result the altar offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer<T> {
    pub made: T,
    /// The vis on the wand after the craft; None if the craft leaves the wand alone.
    pub wand_left: Option<i32>,
    /// What the craft takes from the sources.
    pub aspects: AspectList,
}

/// An infusion the grid makes: the result, its cost for this player, discounts taken off, and its aspects.
pub struct Infusion<T> {
    pub made: T,
    pub cost: i32,
    pub aspects: AspectList,
}

/// The result: vanilla's, else the arcane one, else the infusion. The last two need a wand that can pay, the
/// infusion also a source with enough of each aspect (`ContainerInfusionWorkbench#a`).
///
/// `wand` is None without a casting wand, else its vis entry. `arcane` gives the arcane result and its cost.
pub fn choose<T>(
    vanilla: Option<T>,
    wand: Option<Option<i32>>,
    creative: bool,
    sources: &Sources,
    arcane: impl FnOnce() -> Option<(T, i32)>,
    infusion: impl FnOnce() -> Option<Infusion<T>>,
) -> Option<Offer<T>> {
    if let Some(offer) = arcane_worktable::choose(vanilla, wand, creative, arcane) {
        return Some(Offer {
            made: offer.made,
            wand_left: offer.wand_left,
            aspects: AspectList::new(),
        });
    }
    let vis = wand?;
    let Infusion {
        made,
        cost,
        aspects,
    } = infusion()?;
    match wand_vis::pay(vis, cost, creative) {
        Payment::Paid(left) if sources.satisfy(&aspects) => Some(Offer {
            made,
            wand_left: Some(left),
            aspects,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aspects::aspect::Aspect;

    const JAR: [i32; 3] = [4, 64, 4];

    fn motion(amount: i32) -> AspectList {
        [(Aspect::Motion, amount)].into_iter().collect()
    }

    fn jars(held: &[i32]) -> Sources {
        let mut sources = Sources::default();
        for (x, &amount) in (0..).zip(held) {
            sources.offer([JAR[0] + x, JAR[1], JAR[2]], &motion(amount));
        }
        sources
    }

    fn core() -> Option<Infusion<&'static str>> {
        Some(Infusion {
            made: "core",
            cost: 20,
            aspects: motion(12),
        })
    }

    /// The infusion alone, as nothing else is made of the grid.
    fn infuse(vis: Option<Option<i32>>, creative: bool, held: &[i32]) -> Option<Option<i32>> {
        choose(None, vis, creative, &jars(held), || None, core).map(|offer| offer.wand_left)
    }

    #[test]
    fn the_slots_are_where_the_original_draws_them() {
        let places = places();
        assert_eq!(places.len(), SLOTS);
        assert_eq!(places[OUTPUT], [132.0, 28.0]);
        assert_eq!(places[WAND], [132.0, 61.0]);
        assert_eq!(places[GRID.start], [36.0, 8.0]);
        assert_eq!(places[GRID.start + 5], [76.0, 28.0]);
        assert_eq!(places[10], [76.0, 48.0]);
    }

    #[test]
    fn vanilla_goes_first_then_arcane_then_infusion() {
        let sources = jars(&[12]);
        let made = |vanilla, vis, arcane: Option<(&'static str, i32)>| {
            choose(vanilla, vis, false, &sources, || arcane, core)
        };
        let full = Some(Some(50));

        let vanilla = made(Some("planks"), full, Some(("fabric", 5))).unwrap();
        assert_eq!((vanilla.made, vanilla.wand_left), ("planks", None));
        assert!(vanilla.aspects.is_empty());

        let arcane = made(None, full, Some(("fabric", 5))).unwrap();
        assert_eq!((arcane.made, arcane.wand_left), ("fabric", Some(45)));
        assert!(arcane.aspects.is_empty());

        let infusion = made(None, full, None).unwrap();
        assert_eq!((infusion.made, infusion.wand_left), ("core", Some(30)));
        assert_eq!(infusion.aspects, motion(12));

        // An arcane result the wand cannot pay leaves the infusion its turn.
        let dear = made(None, Some(Some(20)), Some(("fabric", 21))).unwrap();
        assert_eq!((dear.made, dear.wand_left), ("core", Some(0)));

        assert!(made(Some("planks"), None, None).is_some());
        assert_eq!(made(None, None, Some(("fabric", 5))), None);
    }

    #[test]
    fn an_infusion_needs_the_vis() {
        assert_eq!(infuse(Some(Some(20)), false, &[12]), Some(Some(0)));
        assert_eq!(infuse(Some(Some(19)), false, &[12]), None);
        assert_eq!(infuse(Some(None), false, &[12]), None);
        assert_eq!(infuse(None, false, &[12]), None);
        // A creative player needs it too but keeps it.
        assert_eq!(infuse(Some(Some(20)), true, &[12]), Some(Some(20)));
        assert_eq!(infuse(Some(Some(19)), true, &[12]), None);
    }

    #[test]
    fn an_infusion_needs_one_source_with_enough() {
        let vis = Some(Some(50));
        assert_eq!(infuse(vis, false, &[]), None);
        assert_eq!(infuse(vis, false, &[11]), None);
        assert_eq!(infuse(vis, false, &[8, 8]), None);
        assert_eq!(infuse(vis, false, &[8, 13]), Some(Some(30)));
        // Creative mode does not pay the aspects.
        assert_eq!(infuse(vis, true, &[8, 8]), None);
    }

    #[test]
    fn thirty_motion_and_sixty_vis_make_two_cores_of_three() {
        let (mut held, mut vis, mut crafts) = (30, 60, 0);
        while let Some(left) = infuse(Some(Some(vis)), false, &[held]) {
            vis = left.unwrap();
            held -= 12;
            crafts += 1;
        }
        assert_eq!((crafts, held, vis), (2, 6, 20));
        assert_eq!(infuse(Some(Some(vis)), false, &[12]), Some(Some(0)));
    }
}
