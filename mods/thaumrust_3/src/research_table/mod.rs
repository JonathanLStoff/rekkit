//! The research table (`TileResearchTable`): its slots, the five aspects it offers, a press of its button, and what
//! the screen is told. The research itself is in `research::notes`, the bonuses are in [`bonus`].

pub mod bonus;
pub mod structure;

use std::cmp::Reverse;
use std::ops::Range;

use rekkit_core::util::XorShift64;

use crate::aspects::aspect::Aspect;
use crate::aspects::list::AspectList;
use crate::config::Config;
use crate::items::research_items::NOTES;
use crate::research::known::Known;
use crate::research::list::ResearchList;
use crate::research::notes::{self, Note, Press};

pub const PAPER: &str = "minecraft:paper";
pub const KNOWLEDGE_FRAGMENT: &str = "thaumrust_3:knowledge_fragment";

pub const SLOTS: usize = 7;
/// The slots whose items are researched.
pub const ITEMS: Range<usize> = 0..5;
pub const NOTES_SLOT: usize = 5;
pub const PAPER_SLOT: usize = 6;

/// Whether a slot takes an item. A Discovery is another item than unfinished notes.
pub fn accepts(slot: usize, item: &str) -> bool {
    match slot {
        NOTES_SLOT => item == NOTES,
        PAPER_SLOT => item == PAPER,
        _ => ITEMS.contains(&slot),
    }
}

/// How far from the table's centre a player's feet may be.
const REACH: f64 = 8.0;

pub fn in_reach(table: [i32; 3], player: [f64; 3]) -> bool {
    let away = |axis: usize| player[axis] - (f64::from(table[axis]) + 0.5);
    let squares = [0, 1, 2].map(|axis| away(axis) * away(axis));
    squares.iter().sum::<f64>() <= REACH * REACH
}

/// Width and height of the screen.
pub const SCREEN: [f32; 2] = [240.0, 242.0];
/// The first of the player's own slots.
pub const INVENTORY: [f32; 2] = [40.0, 160.0];

pub fn places() -> [[f32; 2]; SLOTS] {
    std::array::from_fn(|slot| match slot {
        NOTES_SLOT => [75.0, 65.0],
        PAPER_SLOT => [75.0, 97.0],
        item => [15.0, 16.0 + 24.0 * item as f32],
    })
}

/// A sound at the table, with volume and pitch.
pub type Sound = (&'static str, f32, f32);

/// For how long a press of the research button stops both buttons.
pub const PAUSE_MS: u64 = 150;

/// The screen's buttons, by the numbers the server is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Research = 0,
    Switch = 1,
}

impl Button {
    const ALL: [Self; 2] = [Self::Research, Self::Switch];

    pub fn from_id(id: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|&button| button as i32 == id)
    }

    /// Left, top, width and height.
    pub const fn area(self) -> [f32; 4] {
        match self {
            Self::Research => [76.0, 40.0, 15.0, 15.0],
            Self::Switch => [51.0, 130.0, 29.0, 7.0],
        }
    }

    pub const fn sound(self) -> Sound {
        match self {
            Self::Research => ("minecraft:ui.button.click", 0.15, 0.8),
            Self::Switch => ("minecraft:block.wood.step", 0.3, 1.2),
        }
    }

    /// The button under the mouse. The research button counts only while it is [`usable`].
    pub fn at([x, y]: [f32; 2], usable: bool) -> Option<Self> {
        Self::ALL.into_iter().find(|&button| {
            let [left, top, width, height] = button.area();
            (left..left + width).contains(&x)
                && (top..top + height).contains(&y)
                && (button == Self::Switch || usable)
        })
    }
}

/// How many aspects a table offers.
pub const OFFERS: usize = 5;

/// One aspect the table offers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Offer {
    pub aspect: Aspect,
    pub amount: i32,
    /// What the table's surroundings add, not rounded.
    pub bonus: f32,
}

/// The offered aspects, the strongest first and without gaps.
pub type Offered = [Option<Offer>; OFFERS];

/// The strongest aspects of the items: one of each stack counts, and of an aspect in several of them the larger
/// amount. Equal amounts stay in the order of the aspects' ids (the original's order there is a hash map's).
pub fn strongest(items: impl IntoIterator<Item = AspectList>) -> Vec<(Aspect, i32)> {
    let mut merged = AspectList::new();
    for list in items {
        for (aspect, amount) in list.iter() {
            merged.merge(aspect, amount);
        }
    }
    let mut sorted: Vec<_> = merged.iter().collect();
    sorted.sort_by_key(|&(_, amount)| Reverse(amount));
    sorted.truncate(OFFERS);
    sorted
}

/// Joins the aspects of [`strongest`] with their bonuses, in the same order. A missing bonus is 0.
pub fn offered(strongest: &[(Aspect, i32)], bonuses: &[f32]) -> Offered {
    std::array::from_fn(|i| {
        let &(aspect, amount) = strongest.get(i)?;
        let bonus = bonuses.get(i).copied().unwrap_or(0.0);
        Some(Offer {
            aspect,
            amount,
            bonus,
        })
    })
}

/// What research works with: the amounts with their bonuses, rounded to the nearest, a half up.
fn researched(offered: &Offered) -> notes::Offer {
    offered.map(|offer| {
        let offer = offer?;
        let bonus = (offer.bonus + 0.5).floor() as i32;
        Some((offer.aspect, offer.amount + bonus))
    })
}

/// Success and loss chance, in percent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chances {
    pub success: u32,
    pub loss: u32,
}

/// The chances of a table whose switch is at "Thorough", or at "Cursory".
pub fn chances(config: &Config, thorough: bool) -> Chances {
    let (success, loss) = if thorough {
        (config.base_thorough_chance, config.base_thorough_loss)
    } else {
        (config.base_safe_chance, config.base_safe_loss)
    };
    let percent = |n: i32| u32::try_from(n).unwrap_or(0);
    Chances {
        success: percent(success),
        loss: percent(loss),
    }
}

/// What is in the notes slot.
#[derive(Debug, Clone, PartialEq)]
pub enum InSlot<N> {
    Empty,
    /// Unfinished notes.
    Notes(N),
    /// A Discovery, or anything else.
    Other,
}

/// Whether the research button does anything (`GuiResearchTable:355-361`).
pub fn usable<N>(offered: &Offered, notes: &InSlot<N>, paper: bool) -> bool {
    offered[0].is_some()
        && match notes {
            InSlot::Empty => paper,
            InSlot::Notes(_) => true,
            InSlot::Other => false,
        }
}

/// What a press changed.
#[derive(Debug, Clone, PartialEq)]
pub struct Pressed {
    /// Takes one paper for new notes.
    pub uses_paper: bool,
    /// What the notes slot holds now; `None` when no research matched the aspects.
    pub notes: Option<Press>,
    /// The item slots that lose one.
    pub losses: [bool; ITEMS.end],
}

/// A press by a player who knows `known`; `None` when the button is not [`usable`]. The notes in the slot are
/// `None` for blank ones. Items are lost whatever comes of the research.
pub fn press(
    list: &ResearchList,
    known: &Known,
    slot: InSlot<Option<Note>>,
    paper: bool,
    offered: &Offered,
    chances: Chances,
    rng: &mut XorShift64,
) -> Option<Pressed> {
    if !usable(offered, &slot, paper) {
        return None;
    }
    let offer = researched(offered);
    let new = slot == InSlot::Empty;
    let note = match slot {
        InSlot::Empty => notes::find_matching(list, known, &offer)
            .and_then(|key| Note::new(list, key))
            .map(Some),
        InSlot::Notes(note) => Some(note),
        InSlot::Other => None,
    };
    let Chances { success, loss } = chances;
    let notes = note.map(|note| notes::press(list, known, note, &offer, success, loss, rng));
    Some(Pressed {
        uses_paper: new && notes.is_some(),
        notes,
        losses: std::array::from_fn(|_| rng.below(100) < u64::from(loss)),
    })
}

/// How many numbers the open screen gets: `data_slots` of the menu's file.
pub const DATA: usize = 1 + 2 * OFFERS;

/// What the screen shows of the table besides its slots.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Shown {
    pub thorough: bool,
    pub offered: Offered,
}

impl Shown {
    /// The switch, then the aspect and amount of each offer, then their bonuses.
    pub fn to_data(self) -> Vec<i32> {
        let kinds = self.offered.iter().map(|offer| {
            offer.map_or(0, |offer| {
                (offer.amount << 8) | (i32::from(offer.aspect.id()) + 1)
            })
        });
        let bonuses = self.offered.iter().map(|offer| {
            let bonus = offer.map_or(0.0, |offer| offer.bonus);
            bonus.to_bits() as i32
        });
        let switch = i32::from(self.thorough);
        std::iter::once(switch)
            .chain(kinds)
            .chain(bonuses)
            .collect()
    }

    /// Nothing is offered until the first numbers have come.
    pub fn from_data(data: &[i32]) -> Self {
        let number = |i: usize| data.get(i).copied().unwrap_or(0);
        Self {
            thorough: number(0) != 0,
            offered: std::array::from_fn(|i| {
                let kind = number(1 + i);
                let id = u8::try_from(kind & 0xFF).ok()?.checked_sub(1)?;
                Some(Offer {
                    aspect: Aspect::from_id(id),
                    amount: kind >> 8,
                    bonus: f32::from_bits(number(1 + OFFERS + i) as u32),
                })
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::research_items::DISCOVERY;
    use crate::research::entry::{Entry, Icon};
    use Aspect::{Cloth, Earth, Fire, Flesh, Light, Magic, Metal};

    const ICON: Icon = Icon::Index(0);
    const TABLE: &[Entry] = &[
        Entry::new("SMALL", &[(Flesh, 1), (Magic, 1)], 0, 0, ICON),
        Entry::new("OTHER", &[(Flesh, 9)], 0, 0, ICON),
        Entry::new("BIG", &[(Metal, 1000)], 0, 0, ICON),
        Entry::new("HAT", &[(Cloth, 9)], 0, 0, ICON).lost(),
    ];
    /// So high that five successes in a row leave it over 100.
    const SURE: Chances = Chances {
        success: 1000,
        loss: 1,
    };
    const LOSE_ALL: Chances = Chances {
        success: 100,
        loss: 100,
    };

    fn list() -> ResearchList {
        ResearchList::build(&[TABLE], &[]).unwrap()
    }

    fn known(keys: &[&str]) -> Known {
        let mut known = Known::default();
        for key in keys {
            known.complete(key);
        }
        known
    }

    fn rng() -> XorShift64 {
        XorShift64::new(0x7AB1_E5EE_D000)
    }

    fn aspects(entries: &[(Aspect, i32)]) -> AspectList {
        let mut list = AspectList::new();
        for &(aspect, amount) in entries {
            list.add(aspect, amount);
        }
        list
    }

    fn offers(entries: &[(Aspect, i32)]) -> Offered {
        offered(entries, &[])
    }

    fn pressed(
        knows: &[&str],
        slot: InSlot<Option<Note>>,
        paper: bool,
        offered: &Offered,
        chances: Chances,
    ) -> Option<Pressed> {
        let (list, known) = (list(), known(knows));
        press(&list, &known, slot, paper, offered, chances, &mut rng())
    }

    fn note(pressed: Option<Pressed>) -> (Note, bool) {
        match pressed.and_then(|pressed| pressed.notes) {
            Some(Press::Notes { note, finished, .. }) => (note, finished),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn five_slots_take_anything_and_two_only_their_own() {
        for slot in ITEMS {
            for item in [NOTES, DISCOVERY, PAPER, "minecraft:dirt"] {
                assert!(accepts(slot, item));
            }
        }
        assert!(accepts(NOTES_SLOT, NOTES));
        assert!(!accepts(NOTES_SLOT, DISCOVERY));
        assert!(!accepts(NOTES_SLOT, PAPER));
        assert!(accepts(PAPER_SLOT, PAPER));
        assert!(!accepts(PAPER_SLOT, NOTES));
        assert!(!accepts(SLOTS, "minecraft:dirt"));
    }

    #[test]
    fn the_reach_is_eight_blocks_from_the_centre() {
        assert!(in_reach([0, 0, 0], [8.5, 0.5, 0.5]));
        assert!(!in_reach([0, 0, 0], [8.6, 0.5, 0.5]));
        assert!(in_reach([-10, 60, 5], [-9.5, 52.5, 5.5]));
        assert!(!in_reach([0, 0, 0], [6.5, 6.5, 0.5]));
    }

    #[test]
    fn slots_stand_where_the_original_has_them() {
        let places = places();
        assert_eq!(places[0], [15.0, 16.0]);
        assert_eq!(places[4], [15.0, 112.0]);
        assert_eq!(places[5..], [[75.0, 65.0], [75.0, 97.0]]);
    }

    #[test]
    fn buttons_cover_their_picture_and_an_unusable_one_is_dead() {
        let at = |x, y| Button::at([x, y], true);
        assert_eq!(at(76.0, 40.0), Some(Button::Research));
        assert_eq!(at(90.9, 54.9), Some(Button::Research));
        assert_eq!(at(91.0, 40.0), None);
        assert_eq!(at(75.9, 40.0), None);
        assert_eq!(at(51.0, 130.0), Some(Button::Switch));
        assert_eq!(at(79.9, 136.9), Some(Button::Switch));
        assert_eq!(at(80.0, 130.0), None);
        assert_eq!(Button::at([80.0, 45.0], false), None);
        assert_eq!(Button::at([60.0, 133.0], false), Some(Button::Switch));
    }

    #[test]
    fn button_numbers_and_sounds() {
        assert_eq!(Button::from_id(0), Some(Button::Research));
        assert_eq!(Button::from_id(1), Some(Button::Switch));
        assert_eq!(Button::from_id(2), None);
        let [click, wood] = Button::ALL.map(Button::sound);
        assert_eq!(click, ("minecraft:ui.button.click", 0.15, 0.8));
        assert_eq!(wood, ("minecraft:block.wood.step", 0.3, 1.2));
    }

    #[test]
    fn an_aspect_of_two_items_counts_once_at_the_larger_amount() {
        let items = [
            aspects(&[(Metal, 4), (Fire, 1)]),
            aspects(&[(Metal, 8)]),
            aspects(&[(Metal, 2), (Fire, 3)]),
        ];
        assert_eq!(strongest(items), [(Metal, 8), (Fire, 3)]);
        assert_eq!(strongest([]), []);
    }

    #[test]
    fn the_five_largest_are_offered_and_equal_ones_by_their_id() {
        let mut same = [Metal, Fire, Magic, Light, Earth];
        let mut items = same.map(|aspect| aspects(&[(aspect, 2)])).to_vec();
        items.push(aspects(&[(Flesh, 3)]));
        same.sort_by_key(|aspect| aspect.id());
        let best = strongest(items);
        assert_eq!(best[0], (Flesh, 3));
        let rest: Vec<Aspect> = best[1..].iter().map(|&(aspect, _)| aspect).collect();
        assert_eq!(rest, same[..4]);
    }

    #[test]
    fn bonuses_are_rounded_a_half_up() {
        let bonuses = [0.0, 0.49, 0.5, 1.5, 5.0];
        let best = [Metal, Fire, Magic, Light, Earth].map(|aspect| (aspect, 2));
        let amounts = researched(&offered(&best, &bonuses)).map(|offer| offer.unwrap().1);
        assert_eq!(amounts, [2, 2, 3, 4, 7]);
    }

    #[test]
    fn the_switch_picks_the_chances() {
        let config = Config::default();
        let cursory = chances(&config, false);
        let thorough = chances(&config, true);
        assert_eq!((cursory.success, cursory.loss), (15, 25));
        assert_eq!((thorough.success, thorough.loss), (55, 75));
        let odd = Config {
            base_safe_loss: -5,
            ..config
        };
        assert_eq!(chances(&odd, false).loss, 0);
    }

    #[test]
    fn the_button_needs_an_aspect_and_paper_or_unfinished_notes() {
        let (some, none) = (offers(&[(Metal, 2)]), offers(&[]));
        let [empty, notes, other] = [InSlot::Empty, InSlot::Notes(()), InSlot::Other];
        assert!(usable(&some, &empty, true));
        assert!(!usable(&some, &empty, false));
        assert!(usable(&some, &notes, false));
        assert!(!usable(&some, &other, true));
        assert!(!usable(&none, &empty, true));
        assert!(!usable(&none, &notes, true));
    }

    #[test]
    fn a_dead_button_changes_nothing() {
        let some = offers(&[(Metal, 2)]);
        assert_eq!(pressed(&[], InSlot::Other, true, &some, LOSE_ALL), None);
        assert_eq!(pressed(&[], InSlot::Empty, false, &some, LOSE_ALL), None);
    }

    #[test]
    fn new_notes_take_a_paper_and_progress_in_the_same_press() {
        let metal = offers(&[(Metal, 1)]);
        let first = pressed(&[], InSlot::Empty, true, &metal, SURE).unwrap();
        assert!(first.uses_paper);
        let (made, finished) = note(Some(first));
        assert_eq!(made.key(), "BIG");
        assert_eq!(made.counts(), [(Metal, 1)]);
        assert!(!finished);

        let again = pressed(&[], InSlot::Notes(Some(made)), true, &metal, SURE).unwrap();
        assert!(!again.uses_paper);
        assert_eq!(note(Some(again)).0.counts(), [(Metal, 2)]);
    }

    #[test]
    fn notes_can_finish_in_the_press_that_makes_them() {
        let both = offers(&[(Flesh, 2), (Magic, 2)]);
        let (made, finished) = note(pressed(&[], InSlot::Empty, true, &both, SURE));
        assert_eq!(made.key(), "SMALL");
        assert!(finished);
    }

    #[test]
    fn a_bonus_gives_more_tries() {
        let near = offered(&[(Metal, 1)], &[4.5]);
        let (made, _) = note(pressed(&[], InSlot::Empty, true, &near, SURE));
        assert_eq!(made.counts(), [(Metal, 4)], "1 + (1 + 5) / 2 tries");
    }

    #[test]
    fn without_a_match_the_paper_stays_but_items_are_lost() {
        let cloth = offers(&[(Cloth, 9)]);
        let out = pressed(&[], InSlot::Empty, true, &cloth, LOSE_ALL).unwrap();
        assert!(!out.uses_paper);
        assert_eq!(out.notes, None);
        assert_eq!(out.losses, [true; 5]);
    }

    #[test]
    fn two_players_at_one_table_each_research_by_what_they_know() {
        let flesh = offers(&[(Flesh, 1)]);
        let by = |keys: &[&str]| note(pressed(keys, InSlot::Empty, true, &flesh, SURE)).0;
        assert_eq!(by(&[]).key(), "SMALL");
        assert_eq!(by(&["SMALL"]).key(), "OTHER");
    }

    #[test]
    fn blank_notes_become_a_lost_research_or_fragments() {
        let cloth = offers(&[(Cloth, 1)]);
        let (found, _) = note(pressed(&[], InSlot::Notes(None), false, &cloth, SURE));
        assert_eq!(found.key(), "HAT");
        let none = pressed(&["HAT"], InSlot::Notes(None), false, &cloth, SURE).unwrap();
        assert!(matches!(none.notes, Some(Press::Fragments(7..=9))));
        assert!(!none.uses_paper);
    }

    #[test]
    fn each_stack_is_lost_by_the_loss_chance_on_its_own() {
        const RUNS: u32 = 20_000;
        let (list, known, metal) = (list(), known(&[]), offers(&[(Metal, 1)]));
        let mut rng = rng();
        let mut rates = |loss| {
            let chances = Chances { success: 0, loss };
            let mut lost = [0; 5];
            for _ in 0..RUNS {
                let slot = InSlot::Empty;
                let out = press(&list, &known, slot, true, &metal, chances, &mut rng).unwrap();
                for (sum, gone) in lost.iter_mut().zip(out.losses) {
                    *sum += u32::from(gone);
                }
            }
            lost.map(|sum| f64::from(sum) / f64::from(RUNS))
        };
        assert_eq!(rates(0), [0.0; 5]);
        assert_eq!(rates(100), [1.0; 5]);
        assert!(rates(25).iter().all(|rate| (rate - 0.25).abs() < 0.02));
        assert!(rates(75).iter().all(|rate| (rate - 0.75).abs() < 0.02));
    }

    #[test]
    fn the_screen_reads_what_the_table_wrote() {
        let best = [(Metal, 16), (Aspect::from_id(0), 3)];
        let shown = Shown {
            thorough: true,
            offered: offered(&best, &[4.75, 0.5]),
        };
        let data = shown.to_data();
        assert_eq!(data.len(), DATA);
        assert_eq!(Shown::from_data(&data), shown);
        assert_eq!(Shown::from_data(&[]), Shown::default());
    }
}
