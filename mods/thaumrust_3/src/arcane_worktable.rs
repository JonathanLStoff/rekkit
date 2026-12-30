//! Arcane worktable (`TileArcaneWorkbench`, `TileMagicWorkbench`, `ContainerArcaneWorkbench`): its slots, which
//! result it shows, where a shift-click goes and how the wand on it charges.

use std::ops::Range;

use crate::items::wand_vis::{self, CastingWand, Charge, Payment};

pub const BLOCK: &str = "thaumrust_3:arcane_worktable";
/// The plain table, which a casting wand turns into a worktable.
pub const TABLE: &str = "thaumrust_3:table";

/// The block's slots, in the order of the menu (the original's tile has the grid first).
pub const SLOTS: usize = 11;
pub const OUTPUT: usize = 0;
pub const WAND: usize = 1;
pub const GRID: Range<usize> = 2..SLOTS;

/// The screen: its size, and where the player's inventory starts.
pub const SCREEN: [f32; 2] = [176.0, 176.0];
pub const INVENTORY: [f32; 2] = [8.0, 94.0];

/// The sound of a wand put on a table: its name, volume and pitch.
pub const WAND_SOUND: (&str, f32, f32) = ("minecraft:block.lever.click", 0.15, 0.5);

/// Where the slots are on the screen, in index order.
pub fn places() -> Vec<[f32; 2]> {
    let grid = (0u8..3).flat_map(|row| (0u8..3).map(move |col| [col, row]));
    let grid = grid.map(|[col, row]| [30.0 + 18.0 * f32::from(col), 17.0 + 18.0 * f32::from(row)]);
    [[124.0, 29.0], [124.0, 61.0]]
        .into_iter()
        .chain(grid)
        .collect()
}

/// Whether a player may put the item into one of the block's slots.
pub fn accepts(slot: usize, item: &str) -> bool {
    match slot {
        OUTPUT => false,
        WAND => CastingWand::from_id(item).is_some(),
        slot => slot < SLOTS,
    }
}

/// A result the table offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer<T> {
    pub made: T,
    /// The vis on the wand after the craft; None if the craft leaves the wand alone.
    pub wand_left: Option<i32>,
}

/// The result: what vanilla makes of the grid, else the arcane one if a wand lies there that can pay it.
///
/// `wand` is None without a casting wand, else its vis entry. `arcane` gives the arcane result and its cost for
/// this player, discounts taken off.
pub fn choose<T>(
    vanilla: Option<T>,
    wand: Option<Option<i32>>,
    creative: bool,
    arcane: impl FnOnce() -> Option<(T, i32)>,
) -> Option<Offer<T>> {
    if let Some(made) = vanilla {
        return Some(Offer {
            made,
            wand_left: None,
        });
    }
    let vis = wand?;
    let (made, cost) = arcane()?;
    match wand_vis::pay(vis, cost, creative) {
        Payment::Paid(left) => Some(Offer {
            made,
            wand_left: Some(left),
        }),
        Payment::Refused { .. } => None,
    }
}

/// Where a shift-click on a slot of the menu moves its stack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    /// Craft as long as the same result comes and all of it fits into these slots of the player, in this order.
    Craft(Vec<u32>),
    /// Into these slots of the player, in this order.
    Player(Vec<u32>),
    /// Onto the wand's slot, if that is empty.
    Wand,
}

/// `ContainerArcaneWorkbench#b`. `slot` counts the block's slots, the main inventory, then the hotbar. A wand goes to
/// its slot from the main inventory only.
pub fn route(slot: usize, is_wand: bool) -> Option<Route> {
    const MAIN: Range<u32> = 9..36;
    const HOTBAR: Range<u32> = 0..9;
    match (slot, player_slot(slot)) {
        (OUTPUT, _) => Some(Route::Craft(MAIN.chain(HOTBAR).rev().collect())),
        (WAND..SLOTS, _) => Some(Route::Player(MAIN.chain(HOTBAR).collect())),
        (_, Some(own)) if HOTBAR.contains(&own) => Some(Route::Player(MAIN.collect())),
        (_, Some(_)) if is_wand => Some(Route::Wand),
        (_, Some(_)) => Some(Route::Player(HOTBAR.collect())),
        (_, None) => None,
    }
}

/// The player's own number of a menu slot; None for the block's slots and past the end.
pub fn player_slot(slot: usize) -> Option<u32> {
    let own = match slot {
        11..38 => slot - 11 + 9,
        38..47 => slot - 38,
        _ => return None,
    };
    u32::try_from(own).ok()
}

/// One tick of a wand with `vis` on the table (`TileMagicWorkbench#g`), at the wand's own interval.
pub fn charge(wand: CastingWand, vis: Option<i32>, time: i64) -> Charge {
    // Every interval divides 70, so the wrap is not noticed.
    let age = i32::try_from(time.rem_euclid(70)).unwrap_or(0);
    wand.charge(vis, age)
}

/// The players who look into one table, the last to open it at the end: the result is made for that one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Viewers(Vec<u128>);

impl Viewers {
    /// Opened it, now.
    pub fn opened(&mut self, player: u128) {
        self.left(player);
        self.0.push(player);
    }

    /// Still has it open; keeps their place.
    pub fn seen(&mut self, player: u128) {
        if !self.0.contains(&player) {
            self.0.push(player);
        }
    }

    pub fn left(&mut self, player: u128) {
        self.0.retain(|other| *other != player);
    }

    pub fn last(&self) -> Option<u128> {
        self.0.last().copied()
    }

    pub fn iter(&self) -> impl Iterator<Item = u128> + '_ {
        self.0.iter().copied()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slots_are_where_the_original_draws_them() {
        let places = places();
        assert_eq!(places.len(), SLOTS);
        assert_eq!(places[OUTPUT], [124.0, 29.0]);
        assert_eq!(places[WAND], [124.0, 61.0]);
        assert_eq!(places[GRID.start], [30.0, 17.0]);
        assert_eq!(places[GRID.start + 5], [66.0, 35.0]);
        assert_eq!(places[10], [66.0, 53.0]);
    }

    #[test]
    fn only_casting_wands_fit_the_wand_slot_and_nothing_the_output() {
        for wand in CastingWand::ALL {
            assert!(accepts(WAND, wand.id()));
            assert!(!accepts(OUTPUT, wand.id()));
            assert!(accepts(5, wand.id()));
        }
        assert!(!accepts(WAND, "thaumrust_3:wand_of_fire"));
        assert!(!accepts(WAND, "minecraft:stick"));
        assert!(!accepts(SLOTS, "minecraft:stick"));
    }

    #[test]
    fn a_vanilla_result_comes_first_and_leaves_the_wand_alone() {
        let offer = choose(Some("planks"), Some(Some(50)), false, || {
            panic!("the arcane recipes are not asked")
        });
        let expected = Offer {
            made: "planks",
            wand_left: None,
        };
        assert_eq!(offer, Some(expected.clone()));
        assert_eq!(choose(Some("planks"), None, false, || None), Some(expected));
    }

    #[test]
    fn an_arcane_result_needs_a_wand_that_can_pay() {
        let left = |wand, creative| {
            choose(None, wand, creative, || Some(("fabric", 5))).map(|offer| offer.wand_left)
        };
        assert_eq!(left(Some(Some(14)), false), Some(Some(9)));
        assert_eq!(left(Some(Some(5)), false), Some(Some(0)));
        assert_eq!(left(Some(Some(4)), false), None);
        // A wand that never had vis, and no wand.
        assert_eq!(left(Some(None), false), None);
        assert_eq!(left(None, false), None);
        // A creative player needs the vis but keeps it.
        assert_eq!(left(Some(Some(5)), true), Some(Some(5)));
        assert_eq!(left(Some(Some(4)), true), None);
        assert_eq!(choose::<()>(None, Some(Some(50)), false, || None), None);
    }

    #[test]
    fn fourteen_vis_pay_for_two_crafts_of_five() {
        let mut vis = 14;
        let mut crafts = 0;
        while let Some(offer) = choose(None, Some(Some(vis)), false, || Some(((), 5))) {
            vis = offer.wand_left.unwrap();
            crafts += 1;
        }
        assert_eq!((crafts, vis), (2, 4));
    }

    #[test]
    fn shift_click_goes_where_the_original_sends_it() {
        let Some(Route::Craft(order)) = route(OUTPUT, false) else {
            panic!("the output crafts");
        };
        assert_eq!(order.len(), 36);
        assert_eq!((order[0], order[8], order[9], order[35]), (8, 0, 35, 9));

        for slot in [WAND, 2, 10] {
            let Some(Route::Player(order)) = route(slot, slot == WAND) else {
                panic!("slot {slot} empties into the player");
            };
            assert_eq!((order[0], order[26], order[27], order[35]), (9, 35, 0, 8));
        }

        assert_eq!(route(11, true), Some(Route::Wand));
        assert_eq!(route(37, false), Some(Route::Player((0..9).collect())));
        for is_wand in [false, true] {
            let main = Some(Route::Player((9..36).collect()));
            assert_eq!(route(38, is_wand), main);
            assert_eq!(route(46, is_wand), main);
        }
        assert_eq!(route(47, false), None);
    }

    #[test]
    fn menu_slots_are_the_players_slots() {
        let own = [10, 11, 37, 38, 46, 47].map(player_slot);
        assert_eq!(own, [None, Some(9), Some(35), Some(0), Some(8), None]);
    }

    #[test]
    fn a_wand_charges_at_its_own_interval() {
        for wand in CastingWand::ALL {
            let draws = (0..70).filter(|&time| charge(wand, Some(3), time) == Charge::Draw(4));
            assert_eq!(draws.count(), 70 / wand.recharge_interval() as usize);
            assert_eq!(charge(wand, Some(wand.max_vis()), 0), Charge::Nothing);
            assert_eq!(70 % wand.recharge_interval(), 0);
        }
        let late = 70 * 1_000_000_000_000;
        assert_eq!(
            charge(CastingWand::Adept, Some(0), late + 7),
            Charge::Draw(1)
        );
        assert_eq!(
            charge(CastingWand::Adept, Some(0), late + 8),
            Charge::Nothing
        );
    }

    #[test]
    fn the_result_is_for_the_last_who_opened() {
        let mut viewers = Viewers::default();
        viewers.opened(1);
        viewers.opened(2);
        viewers.seen(1);
        assert_eq!(viewers.last(), Some(2));
        viewers.opened(1);
        assert_eq!(viewers.last(), Some(1));
        viewers.left(1);
        assert_eq!(viewers.iter().collect::<Vec<_>>(), [2]);
        viewers.left(2);
        assert!(viewers.is_empty());
        viewers.seen(3);
        assert_eq!(viewers.last(), Some(3));
    }
}
