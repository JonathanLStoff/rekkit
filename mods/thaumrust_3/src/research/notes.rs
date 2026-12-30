//! Research notes: which research a table picks, and how presses and crucible
//! crafts add to it. The callers own the items; the results here say what to
//! do with them.

use rekkit_core::util::XorShift64;
use serde::{Deserialize, Serialize};

use super::entry::Entry;
use super::known::Known;
use super::list::ResearchList;
use crate::aspects::aspect::Aspect;

/// How many failed counts a note has, one for each possible aspect id.
pub const FAILED_COUNTS: usize = 64;
/// A failed count at or over this no longer grows.
const FAILED_FULL: u8 = 100;
/// What a success leaves of the chance of the next try.
const AFTER_SUCCESS: f32 = 0.9;

/// The five aspects a table offers, with their amounts.
pub type Offer = [Option<(Aspect, i32)>; 5];

/// The data of written notes. Blank notes have none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "SavedNote", into = "SavedNote")]
pub struct Note {
    key: String,
    counts: Vec<(Aspect, i32)>,
    failed: [u8; FAILED_COUNTS],
}

/// A note as the item keeps it, under the original's names.
#[derive(Serialize, Deserialize)]
struct SavedNote {
    project: String,
    #[serde(default)]
    tags: Vec<Aspect>,
    #[serde(default)]
    progress: Vec<i32>,
    #[serde(default)]
    failed: Vec<u8>,
}

impl From<SavedNote> for Note {
    fn from(saved: SavedNote) -> Self {
        let progress = saved.progress.into_iter().chain(std::iter::repeat(0));
        let mut failed = [0; FAILED_COUNTS];
        for (to, from) in failed.iter_mut().zip(saved.failed) {
            *to = from;
        }
        Self {
            key: saved.project,
            counts: saved.tags.into_iter().zip(progress).collect(),
            failed,
        }
    }
}

impl From<Note> for SavedNote {
    fn from(note: Note) -> Self {
        let (tags, progress) = note.counts.into_iter().unzip();
        Self {
            project: note.key,
            tags,
            progress,
            failed: note.failed.to_vec(),
        }
    }
}

impl Note {
    /// Notes of a research without any progress, `None` for an unknown key.
    pub fn new(list: &ResearchList, key: &str) -> Option<Self> {
        list.get(key).map(Self::of)
    }

    fn of(entry: &Entry) -> Self {
        Self {
            key: entry.key.to_owned(),
            counts: entry.aspects.iter().map(|&(a, _)| (a, 0)).collect(),
            failed: [0; FAILED_COUNTS],
        }
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    /// The progress count of each aspect.
    pub fn counts(&self) -> &[(Aspect, i32)] {
        &self.counts
    }

    fn count(&self, aspect: Aspect) -> Option<i32> {
        self.counts
            .iter()
            .find(|(a, _)| *a == aspect)
            .map(|&(_, count)| count)
    }

    /// The failed count of an aspect: it grows when a table offers the aspect
    /// and the research does not have it.
    pub fn failed(&self, aspect: Aspect) -> u8 {
        self.failed[usize::from(aspect.id())]
    }

    /// Rebuilds a note whose aspects are not those of its research any more.
    /// The aspects still there keep their counts; the failed counts are lost.
    /// Reading a note from an item should always do this. A note of an unknown
    /// research stays as it is.
    pub fn repair(&mut self, list: &ResearchList) {
        let Some(entry) = list.get(&self.key) else {
            return;
        };
        let same = self.counts.len() == entry.aspects.len()
            && entry.aspects.iter().all(|&(a, _)| self.count(a).is_some());
        if !same {
            let mut fresh = Self::of(entry);
            for (aspect, count) in &mut fresh.counts {
                *count = self.count(*aspect).unwrap_or(0);
            }
            *self = fresh;
        }
    }

    /// The counts over the amounts of the research, 0 to 1; 0 if it is unknown.
    pub fn total_progress(&self, list: &ResearchList) -> f32 {
        let (mut done, mut needed) = (0, 0);
        for &(aspect, count) in &self.counts {
            done += count;
            needed += list.amount(&self.key, aspect);
        }
        fraction(done, needed)
    }

    /// The count of one aspect over its amount; 0 if the note does not have it.
    pub fn aspect_progress(&self, list: &ResearchList, aspect: Aspect) -> f32 {
        self.count(aspect)
            .map_or(0.0, |count| fraction(count, list.amount(&self.key, aspect)))
    }

    /// Whether the notes are complete and must become a Discovery.
    pub fn is_finished(&self, list: &ResearchList) -> bool {
        self.total_progress(list) >= 1.0
    }

    /// Adds 1 to an aspect, unless it is at the research's amount.
    fn learn(&mut self, aspect: Aspect, amount: i32) -> bool {
        match self.counts.iter_mut().find(|(a, _)| *a == aspect) {
            Some((_, count)) if *count < amount => {
                *count += 1;
                true
            }
            _ => false,
        }
    }

    fn fail(&mut self, aspect: Aspect, loss: u32, rng: &mut XorShift64) {
        let count = &mut self.failed[usize::from(aspect.id())];
        if *count < FAILED_FULL {
            // A tenth, rounded to the nearest, a half up.
            let step = (2 + rng.below(u64::from(loss)) + 5) / 10;
            *count = count.saturating_add(u8::try_from(step).unwrap_or(u8::MAX));
        }
    }
}

fn fraction(done: i32, needed: i32) -> f32 {
    if needed > 0 {
        done as f32 / needed as f32
    } else {
        0.0
    }
}

/// Whether the player can research this now, at a table (`lost` false) or from
/// blank notes (`lost` true).
fn is_open(list: &ResearchList, known: &Known, entry: &Entry, lost: bool) -> bool {
    !entry.stub
        && !entry.alternate
        && entry.lost == lost
        && !known.contains(entry.key)
        && known.has_requirements(list, entry.key)
}

/// The open research that has the most of the offered aspects. On a tie it is
/// the first in the order of the original's `HashMap`. `None` when no open
/// research has any.
pub fn find_matching(list: &ResearchList, known: &Known, offer: &Offer) -> Option<&'static str> {
    let mut best = None;
    let mut most = 0;
    let open = list.in_hash_order();
    for entry in open.filter(|e| is_open(list, known, e, false)) {
        let shared = offer
            .iter()
            .flatten()
            .filter(|&&(aspect, amount)| amount > 0 && entry.amount(aspect) > 0)
            .count();
        if shared > most {
            most = shared;
            best = Some(entry.key);
        }
    }
    best
}

/// A random open lost research, `None` when there is none left.
pub fn find_lost(list: &ResearchList, known: &Known, rng: &mut XorShift64) -> Option<&'static str> {
    let open: Vec<_> = list
        .iter()
        .filter(|e| is_open(list, known, e, true))
        .map(|e| e.key)
        .collect();
    let pick = rng.below(open.len() as u64) as usize;
    open.get(pick).copied()
}

/// What a press at the table does to the notes in it.
#[derive(Debug, Clone, PartialEq)]
pub enum Press {
    /// The slot holds these notes now. Finished ones become a Discovery.
    Notes {
        note: Note,
        progressed: bool,
        finished: bool,
    },
    /// The slot holds this many knowledge fragments now, 7 to 9.
    Fragments(u8),
}

/// The tries an offered amount gives.
fn tries(amount: i32) -> i32 {
    1 + amount.max(0) / 2
}

/// One press at the table. `note` is `None` for blank notes, which first become
/// a lost research. `chance` is in percent; `loss` is the loss chance.
pub fn press(
    list: &ResearchList,
    known: &Known,
    note: Option<Note>,
    offer: &Offer,
    chance: u32,
    loss: u32,
    rng: &mut XorShift64,
) -> Press {
    let note = note.or_else(|| Note::new(list, find_lost(list, known, rng)?));
    let written = note.and_then(|note| Some((list.get(&note.key)?, note)));
    let Some((entry, mut note)) = written else {
        return Press::Fragments(7 + rng.below(3) as u8);
    };
    note.repair(list);

    for &(aspect, _) in offer.iter().flatten() {
        if !entry.aspects.iter().any(|&(a, _)| a == aspect) {
            note.fail(aspect, loss, rng);
        }
    }

    let mut progressed = false;
    for &(aspect, needed) in entry.aspects {
        let offered = offer.iter().flatten().find(|(a, _)| *a == aspect);
        let Some(&(_, amount)) = offered else {
            continue;
        };
        let mut chance = chance as f32 / 100.0;
        for _ in 0..tries(amount) {
            if rng.unit() <= chance && note.learn(aspect, needed) {
                chance *= AFTER_SUCCESS;
                progressed = true;
            }
        }
    }
    let finished = note.is_finished(list);
    Press::Notes {
        note,
        progressed,
        finished,
    }
}

/// What a crucible may do with a recipe's research.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Craft {
    /// Finished, or no research at all: always gives the item.
    Known,
    /// Needs notes, then [`experiment`] says how likely the item is.
    Experiment,
    /// Requirements are missing: no notes and no item.
    Refused,
}

pub fn crucible_craft(list: &ResearchList, known: &Known, key: &str) -> Craft {
    if known.is_complete(list, key) {
        Craft::Known
    } else if known.has_requirements(list, key) {
        Craft::Experiment
    } else {
        Craft::Refused
    }
}

/// Whether new notes can be written in the pack: it costs one use of scribing
/// tools and one paper. Notes of the same research in the pack are used
/// instead, for nothing.
pub fn can_write(ink_uses: u32, paper: u32) -> bool {
    ink_uses > 0 && paper > 0
}

/// The percent an experiment starts at, for a recipe that makes `count` items.
pub fn experiment_chance(base: u32, count: u32) -> u32 {
    base.saturating_add(count.saturating_mul(8).isqrt())
}

fn after_experiment_success(chance: u32) -> u32 {
    (chance as f32 * AFTER_SUCCESS) as u32
}

/// What a crucible craft of an unfinished research did to its notes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Experiment {
    pub progressed: bool,
    /// The notes become a Discovery now.
    pub finished: bool,
    /// How likely the craft gives its item, 0 to 1; 0 if nothing was learnt.
    pub item_chance: f32,
}

impl Experiment {
    /// Rolls whether the craft gives its item.
    pub fn gives_item(&self, rng: &mut XorShift64) -> bool {
        rng.unit() < self.item_chance
    }
}

/// One craft: a try for each aspect of the research, starting at `chance`
/// (see [`experiment_chance`]).
pub fn experiment(
    list: &ResearchList,
    note: &mut Note,
    mut chance: u32,
    rng: &mut XorShift64,
) -> Experiment {
    note.repair(list);
    let mut progressed = false;
    for &(aspect, needed) in list.aspects(&note.key).unwrap_or_default() {
        if rng.below(100) <= u64::from(chance) && note.learn(aspect, needed) {
            progressed = true;
            chance = after_experiment_success(chance);
        }
    }
    Experiment {
        progressed,
        finished: progressed && note.is_finished(list),
        item_chance: if progressed {
            note.total_progress(list)
        } else {
            0.0
        },
    }
}

#[cfg(test)]
mod tests {
    use super::super::entry::Icon;
    use super::*;
    use Aspect::{Cloth, Earth, Fire, Flesh, Light, Magic, Metal, Power, Unknown};
    use std::collections::HashSet;

    const ICON: Icon = Icon::Index(0);
    const TABLE: &[Entry] = &[
        Entry::new("STUB", &[(Fire, 9), (Light, 9), (Power, 9)], 0, 0, ICON).stub(),
        Entry::new("ALT", &[(Fire, 9), (Light, 9), (Power, 9)], 0, 0, ICON).alternate(),
        Entry::new("NITOR", &[(Power, 4), (Fire, 4), (Light, 6)], 0, 0, ICON),
        Entry::new(
            "ALUMENTUM",
            &[(Power, 5), (Fire, 5), (Earth, 3)],
            0,
            0,
            ICON,
        ),
        Entry::new("TALLOW", &[(Flesh, 4), (Magic, 2)], 0, 0, ICON),
        Entry::new("THAUMIUM", &[(Metal, 8)], 0, 0, ICON).parents(&["NITOR"]),
        Entry::new("SECRET", &[(Metal, 8)], 0, 0, ICON).hidden_parents(&["TALLOW"]),
        Entry::new("HAT", &[(Cloth, 2)], 0, 0, ICON).lost(),
        Entry::new("FEZ", &[(Cloth, 2)], 0, 0, ICON).lost(),
        Entry::new("BOWTIE", &[(Cloth, 2)], 0, 0, ICON)
            .lost()
            .parents(&["NITOR"]),
        Entry::new("BIG", &[(Fire, 1000)], 0, 0, ICON),
    ];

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
        XorShift64::new(0x5EED_1234_ABCD)
    }

    fn offer(aspects: &[(Aspect, i32)]) -> Offer {
        let mut offer = [None; 5];
        for (slot, &aspect) in offer.iter_mut().zip(aspects) {
            *slot = Some(aspect);
        }
        offer
    }

    fn note(key: &str) -> Note {
        Note::new(&list(), key).unwrap()
    }

    fn with_counts(key: &str, counts: &[(Aspect, i32)]) -> Note {
        Note {
            counts: counts.to_vec(),
            ..note(key)
        }
    }

    /// A press that must leave notes: them, whether they progressed, whether
    /// they are finished.
    fn pressed(
        note: Note,
        aspects: &[(Aspect, i32)],
        chance: u32,
        loss: u32,
        rng: &mut XorShift64,
    ) -> (Note, bool, bool) {
        let (list, known, offer) = (list(), Known::default(), offer(aspects));
        match press(&list, &known, Some(note), &offer, chance, loss, rng) {
            Press::Notes {
                note,
                progressed,
                finished,
            } => (note, progressed, finished),
            other => panic!("{other:?}"),
        }
    }

    fn matching(known_keys: &[&str], aspects: &[(Aspect, i32)]) -> Option<&'static str> {
        find_matching(&list(), &known(known_keys), &offer(aspects))
    }

    #[test]
    fn the_most_shared_aspects_win_and_the_first_of_the_hash_map_on_a_tie() {
        assert_eq!(matching(&[], &[(Fire, 1), (Light, 1)]), Some("NITOR"));
        assert_eq!(matching(&[], &[(Earth, 1), (Fire, 1)]), Some("ALUMENTUM"));
        // Of these eleven keys ALUMENTUM comes first, then NITOR, then BIG.
        assert_eq!(matching(&[], &[(Power, 2), (Fire, 2)]), Some("ALUMENTUM"));
        assert_eq!(matching(&["ALUMENTUM"], &[(Fire, 2)]), Some("NITOR"));
    }

    #[test]
    fn a_tie_of_the_real_research_goes_to_nitor_not_to_alumentum() {
        let list = super::super::research_list(&[]);
        let find =
            |keys: &[&str]| find_matching(&list, &known(keys), &offer(&[(Power, 1), (Fire, 1)]));
        assert_eq!(find(&[]), Some("NITOR"), "ALUMENTUM is listed first");
        assert_eq!(find(&["NITOR"]), Some("ALUMENTUM"));
    }

    #[test]
    fn nothing_matches_without_a_shared_aspect_in_an_open_research() {
        assert_eq!(matching(&[], &[]), None);
        assert_eq!(matching(&[], &[(Fire, 0)]), None);
        assert_eq!(matching(&[], &[(Cloth, 9)]), None, "only lost ones have it");
        assert_eq!(matching(&[], &[(Metal, 9)]), None, "requirements not met");
        assert_eq!(matching(&["NITOR"], &[(Metal, 9)]), Some("THAUMIUM"));
        assert_eq!(matching(&["TALLOW"], &[(Metal, 9)]), Some("SECRET"));
    }

    #[test]
    fn a_lost_research_is_drawn_from_all_the_open_ones() {
        let (list, mut rng) = (list(), rng());
        let mut draw = |keys: &[&str]| -> HashSet<_> {
            let known = known(keys);
            (0..100)
                .map(|_| find_lost(&list, &known, &mut rng))
                .collect()
        };
        assert_eq!(draw(&[]), HashSet::from([Some("HAT"), Some("FEZ")]));
        assert_eq!(
            draw(&["HAT", "NITOR"]),
            HashSet::from([Some("FEZ"), Some("BOWTIE")])
        );
        assert_eq!(draw(&["HAT"]), HashSet::from([Some("FEZ")]));
        assert_eq!(draw(&["HAT", "FEZ"]), HashSet::from([None]));
    }

    #[test]
    fn blank_notes_become_a_lost_research_and_progress_in_the_same_press() {
        let known = known(&["HAT"]);
        let cloth = offer(&[(Cloth, 1)]);
        let Press::Notes {
            note, progressed, ..
        } = press(&list(), &known, None, &cloth, 100, 1, &mut rng())
        else {
            panic!("a lost research was left");
        };
        assert_eq!(note.key(), "FEZ");
        assert_eq!(note.counts(), [(Cloth, 1)]);
        assert!(progressed);
    }

    #[test]
    fn blank_notes_turn_into_7_to_9_fragments_when_none_is_left() {
        let (list, known, mut rng) = (list(), known(&["HAT", "FEZ"]), rng());
        let mut counts = HashSet::new();
        for _ in 0..100 {
            match press(&list, &known, None, &offer(&[]), 100, 1, &mut rng) {
                Press::Fragments(n) => counts.insert(n),
                other => panic!("{other:?}"),
            };
        }
        assert_eq!(counts, HashSet::from([7, 8, 9]));
    }

    #[test]
    fn notes_of_a_research_the_game_no_longer_has_turn_into_fragments() {
        let (list, known) = (list(), Known::default());
        let mut gone = note("NITOR");
        gone.key = "GONE".into();
        gone.repair(&list);
        assert_eq!(gone.total_progress(&list), 0.0);
        assert_eq!(gone.aspect_progress(&list, Fire), 0.0);
        let out = press(&list, &known, Some(gone), &offer(&[]), 100, 1, &mut rng());
        assert!(matches!(out, Press::Fragments(7..=9)));
    }

    #[test]
    fn an_amount_gives_one_try_and_one_for_every_two() {
        assert_eq!([0, 1, 2, 3, 4, 13].map(tries), [1, 1, 2, 2, 3, 7]);
    }

    #[test]
    fn a_press_adds_up_to_the_amount_and_then_finishes() {
        let mut rng = rng();
        // At 90% or less after the first success, 100 tries are always enough.
        let all = [(Flesh, 200), (Magic, 200)];
        let (half, progressed, finished) = pressed(note("TALLOW"), &all[..1], 100, 1, &mut rng);
        assert_eq!(half.counts(), [(Flesh, 4), (Magic, 0)]);
        assert!(progressed && !finished);
        let (same, progressed, _) = pressed(half.clone(), &all[..1], 100, 1, &mut rng);
        assert_eq!(same, half);
        assert!(!progressed);
        let (done, _, finished) = pressed(half, &all, 100, 1, &mut rng);
        assert_eq!(done.counts(), [(Flesh, 4), (Magic, 2)]);
        assert!(finished);
    }

    #[test]
    fn the_table_chance_drops_to_nine_tenths_after_a_success() {
        let mut rng = rng();
        let runs = 40_000;
        let mut seen = [0; 3];
        for _ in 0..runs {
            let (note, ..) = pressed(note("BIG"), &[(Fire, 2)], 50, 1, &mut rng);
            seen[note.counts()[0].1 as usize] += 1;
        }
        // Two successes: 0.5 x 0.45. None: 0.5 x 0.5, as a failure changes nothing.
        let rate = |n: usize| f64::from(seen[n]) / f64::from(runs);
        assert!((rate(2) - 0.225).abs() < 0.01, "{}", rate(2));
        assert!((rate(0) - 0.25).abs() < 0.01, "{}", rate(0));
    }

    #[test]
    fn only_offered_aspects_the_research_lacks_count_as_failed() {
        let mut rng = rng();
        let mut note = note("TALLOW");
        for _ in 0..50 {
            note = pressed(note, &[(Flesh, 1), (Fire, 1)], 0, 75, &mut rng).0;
        }
        assert_eq!(note.failed(Flesh), 0);
        assert_eq!(note.failed(Light), 0);
        assert!(note.failed(Fire) > 0);
    }

    #[test]
    fn a_failed_step_is_a_tenth_rounded_to_the_nearest() {
        let mut rng = rng();
        let mut steps = |loss| -> HashSet<u8> {
            (0..2000)
                .map(|_| pressed(note("TALLOW"), &[(Fire, 1)], 0, loss, &mut rng))
                .map(|(note, ..)| note.failed(Fire))
                .collect()
        };
        assert_eq!(steps(1), HashSet::from([0]), "2 / 10");
        assert_eq!(steps(3), HashSet::from([0]), "up to 4 / 10");
        assert_eq!(steps(4), HashSet::from([0, 1]), "5 / 10 rounds up");
        assert_eq!(steps(25), HashSet::from([0, 1, 2, 3]));
        assert_eq!(steps(75), (0..=8).collect());
    }

    #[test]
    fn a_failed_count_stops_once_it_reaches_100() {
        let mut rng = rng();
        let mut note = note("TALLOW");
        for _ in 0..500 {
            note = pressed(note, &[(Fire, 1)], 0, 75, &mut rng).0;
        }
        // The last step starts below 100 and is 8 at most.
        assert!((100..=107).contains(&note.failed(Fire)));
        let full = note.clone();
        assert_eq!(pressed(note, &[(Fire, 1)], 0, 75, &mut rng).0, full);
    }

    #[test]
    fn progress_is_counts_over_amounts() {
        let list = list();
        let note = with_counts("NITOR", &[(Power, 4), (Fire, 0), (Light, 3)]);
        assert_eq!(note.total_progress(&list), 0.5);
        assert_eq!(note.aspect_progress(&list, Light), 0.5);
        assert_eq!(note.aspect_progress(&list, Power), 1.0);
        assert_eq!(note.aspect_progress(&list, Earth), 0.0);
    }

    #[test]
    fn a_note_with_other_aspects_is_rebuilt_with_the_counts_still_valid() {
        let rebuilt = [(Power, 3), (Fire, 0), (Light, 2)];
        for old in [
            &[(Light, 2), (Power, 3)][..],
            &[(Light, 2), (Unknown, 5), (Power, 3)],
            &[(Light, 2), (Earth, 5), (Power, 3)],
            &[(Light, 2), (Earth, 5), (Power, 3), (Flesh, 1)],
        ] {
            let mut note = with_counts("NITOR", old);
            note.failed[0] = 7;
            note.repair(&list());
            assert_eq!(note.counts(), rebuilt);
            assert_eq!(note.failed, [0; FAILED_COUNTS]);
        }
        let mut good = with_counts("NITOR", &rebuilt);
        good.failed[0] = 7;
        let before = good.clone();
        good.repair(&list());
        assert_eq!(good, before);
    }

    #[test]
    fn a_note_is_saved_under_the_original_names() {
        let mut note = with_counts("TALLOW", &[(Flesh, 3), (Magic, 1)]);
        note.failed[6] = 9;
        let json = serde_json::to_value(&note).unwrap();
        assert_eq!(json["project"], "TALLOW");
        assert_eq!(json["tags"], serde_json::json!([54, 40]));
        assert_eq!(json["progress"], serde_json::json!([3, 1]));
        assert_eq!(json["failed"].as_array().unwrap().len(), FAILED_COUNTS);
        assert_eq!(serde_json::from_value::<Note>(json).unwrap(), note);

        let short = serde_json::json!({"project": "TALLOW", "tags": [54, 40], "progress": [3]});
        let short: Note = serde_json::from_value(short).unwrap();
        assert_eq!(short.counts(), [(Flesh, 3), (Magic, 0)]);
    }

    #[test]
    fn a_crucible_needs_finished_research_or_met_requirements() {
        let craft = |keys: &[&str], key| crucible_craft(&list(), &known(keys), key);
        assert_eq!(craft(&["NITOR"], "NITOR"), Craft::Known);
        assert_eq!(craft(&[], "NITOR"), Craft::Experiment);
        assert_eq!(craft(&[], "THAUMIUM"), Craft::Refused);
        assert_eq!(craft(&[], "SECRET"), Craft::Refused, "a hidden parent");
        assert_eq!(craft(&[], "NO_SUCH_KEY"), Craft::Known);
    }

    #[test]
    fn new_notes_need_ink_and_paper() {
        assert!(can_write(1, 1));
        assert!(!can_write(0, 1));
        assert!(!can_write(1, 0));
    }

    #[test]
    fn an_experiment_starts_higher_for_more_items() {
        // The roots are 2.8, 4 and 22.6.
        assert_eq!([1, 2, 64].map(|n| experiment_chance(33, n)), [35, 37, 55]);
    }

    #[test]
    fn the_experiment_chance_is_rounded_down_after_a_success() {
        assert_eq!(
            [99, 35, 31, 1].map(after_experiment_success),
            [89, 31, 27, 0]
        );
    }

    #[test]
    fn an_experiment_rolls_at_most_the_chance_with_less_after_each_success() {
        let (list, mut rng) = (list(), rng());
        let runs = 40_000;
        let mut rates = |chance| {
            let mut sums = [0; 3];
            for _ in 0..runs {
                let mut note = note("NITOR");
                experiment(&list, &mut note, chance, &mut rng);
                for (sum, (_, count)) in sums.iter_mut().zip(note.counts()) {
                    *sum += count;
                }
            }
            sums.map(|sum| f64::from(sum) / f64::from(runs))
        };
        // The roll is 0 to 99: 99 never fails, then the chance is 89, then 80
        // after a success or still 89.
        let [first, second, third] = rates(99);
        assert_eq!(first, 1.0);
        assert!((second - 0.90).abs() < 0.01, "{second}");
        assert!((third - 0.819).abs() < 0.01, "{third}");
        // Chance 0 still succeeds on a 0.
        let [first, ..] = rates(0);
        assert!((first - 0.01).abs() < 0.003, "{first}");
    }

    #[test]
    fn the_item_is_as_likely_as_the_notes_are_complete() {
        let (list, mut rng) = (list(), rng());
        let mut note = with_counts("TALLOW", &[(Flesh, 3), (Magic, 2)]);
        let last = experiment(&list, &mut note, 100, &mut rng);
        assert!(last.progressed && last.finished);
        assert_eq!(last.item_chance, 1.0);
        assert!((0..1000).all(|_| last.gives_item(&mut rng)));

        // Full notes learn nothing more, so they give no item.
        let none = experiment(&list, &mut note, 100, &mut rng);
        assert!(!none.progressed && !none.finished);
        assert!((0..1000).all(|_| !none.gives_item(&mut rng)));

        let mut note = with_counts("TALLOW", &[(Flesh, 2), (Magic, 2)]);
        let part = experiment(&list, &mut note, 100, &mut rng);
        assert_eq!(part.item_chance, 5.0 / 6.0);
        assert!(!part.finished);
        let given = (0..40_000).filter(|_| part.gives_item(&mut rng)).count();
        assert!((given as f64 / 40_000.0 - 5.0 / 6.0).abs() < 0.01);
    }
}
