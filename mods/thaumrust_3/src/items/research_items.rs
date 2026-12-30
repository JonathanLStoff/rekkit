//! The rules of the research notes, the Discovery, the Thaumonomicon and the Scribing Tools (`ItemResearchNotes`,
//! `ItemThaumonomicon`, `ResearchManager#consumeInk`). A Discovery is a finished note under another item id.

use crate::aspects::aspect::Aspect;
use crate::research::known::Known;
use crate::research::list::ResearchList;
use crate::research::notes::Note;

pub const NOTES: &str = "thaumrust_3:research_notes";
pub const DISCOVERY: &str = "thaumrust_3:discovery";
pub const THAUMONOMICON: &str = "thaumrust_3:thaumonomicon";
pub const TOOLS: &str = "thaumrust_3:scribing_tools";

/// The entry of a Thaumonomicon's custom data that makes it the cheat sheet.
pub const CHEAT_SHEET: &str = "cheat_sheet";
pub const CHEAT_SHEET_LINE: &str = "Cheat Sheet";

/// Name, volume and pitch.
pub const LEARN_SOUND: (&str, f32, f32) = ("thaumrust_3:learn", 0.75, 1.0);
pub const PAGE_SOUND: (&str, f32, f32) = ("thaumrust_3:page", 1.0, 1.0);

pub const NOT_UNDERSTOOD: &str = "You do not have all the knowledge required to understand this.";
const UNKNOWN_THEORY: &str = "Unknown theory";
/// The notes name their research from here on.
const NAMED_FROM: f32 = 0.2;
/// Above this they tell how far they are.
const PERCENT_ABOVE: f32 = 0.333_332;

/// The damage of empty Scribing Tools, which stay in the pack.
const EMPTY_AT: u32 = 50;

/// The tooltip's lines. `note` is `None` for blank notes.
pub fn tooltip(list: &ResearchList, note: Option<&Note>, discovery: bool) -> Vec<String> {
    let progress = note.map_or(0.0, |note| note.total_progress(list));
    let name = note
        .filter(|_| progress >= NAMED_FROM)
        .map_or(UNKNOWN_THEORY, |note| list.name(note.key()));
    let mut lines = vec![name.to_owned()];
    if !discovery && progress > PERCENT_ABOVE {
        lines.push(format!("{}% complete", (progress * 100.0) as i32));
    }
    lines
}

/// The colour of the overlay sprite: the main aspect's, from the moment the notes are made. `None` leaves it white, as
/// notes of the aspect with id 0 are; their Discovery has that aspect's colour.
///
/// The original keeps the aspect's id as the item's damage. Blank notes have damage 0 and keep it when a lost research
/// is written on them, so with `from_blank` the aspect is the one with id 0, whatever the research is.
pub fn overlay_colour(
    list: &ResearchList,
    note: &Note,
    discovery: bool,
    from_blank: bool,
) -> Option<u32> {
    let entry = list.get(note.key()).filter(|_| !from_blank);
    let aspect = entry
        .and_then(|entry| entry.main_aspect())
        .unwrap_or(Aspect::Wind);
    (discovery || aspect.id() != 0).then(|| aspect.color())
}

/// What a right click with notes or a Discovery does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Use {
    /// Unfinished, or known already.
    Nothing,
    /// The item is kept and the player is told [`NOT_UNDERSTOOD`].
    Missing,
    /// These are learnt, in this order, and the item is used up.
    Learn(Vec<&'static str>),
}

pub fn right_click(list: &ResearchList, known: &Known, note: Option<&Note>) -> Use {
    let entry = note
        .filter(|note| note.is_finished(list))
        .and_then(|note| list.get(note.key()));
    let Some(entry) = entry.filter(|entry| !known.contains(entry.key)) else {
        return Use::Nothing;
    };
    if !known.has_requirements(list, entry.key) {
        return Use::Missing;
    }
    let mut after = known.clone();
    after.complete(entry.key);
    let mut learnt = vec![entry.key];
    for sibling in entry.siblings {
        if after.has_requirements(list, sibling) && after.complete(sibling) {
            learnt.push(sibling);
        }
    }
    Use::Learn(learnt)
}

/// The damage of Scribing Tools after one more note; `None` if they are empty.
pub fn use_ink(damage: u32) -> Option<u32> {
    (damage < EMPTY_AT).then_some(damage + 1)
}

/// Whether a right click with this book teaches everything first.
pub fn teaches_all(cheat_sheet: bool, allowed: bool) -> bool {
    cheat_sheet && allowed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aspects::aspect::Aspect::{Fire, Light, Magic, Power, Wind};
    use crate::research::entry::{Entry, Icon, Metal};
    use crate::research::research_list;
    use serde_json::json;

    const ICON: Icon = Icon::Index(0);
    const TABLE: &[Entry] = &[
        Entry::new("ROOT", &[(Fire, 2)], 0, 0, ICON),
        Entry::new("MAIN", &[(Power, 4), (Light, 6)], 0, 0, ICON)
            .parents(&["ROOT"])
            .siblings(&["NOW", "LATER", "AFTER_NOW"]),
        Entry::new("NOW", &[], 0, 0, ICON).parents(&["MAIN"]),
        Entry::new("LATER", &[], 0, 0, ICON).hidden_parents(&["OTHER"]),
        Entry::new("AFTER_NOW", &[], 0, 0, ICON).parents(&["NOW"]),
        Entry::new("OTHER", &[(Magic, 1)], 0, 0, ICON),
        Entry::new("AIR", &[(Wind, 2)], 0, 0, ICON),
    ];

    fn list() -> ResearchList {
        ResearchList::build(&[TABLE], &[]).unwrap()
    }

    fn note(key: &str, counts: &[(Aspect, i32)]) -> Note {
        let tags: Vec<Aspect> = counts.iter().map(|&(aspect, _)| aspect).collect();
        let progress: Vec<i32> = counts.iter().map(|&(_, count)| count).collect();
        serde_json::from_value(json!({"project": key, "tags": tags, "progress": progress})).unwrap()
    }

    fn main(power: i32, light: i32) -> Note {
        note("MAIN", &[(Power, power), (Light, light)])
    }

    fn known(keys: &[&str]) -> Known {
        let keys: Vec<String> = keys.iter().map(|key| (*key).to_owned()).collect();
        keys.into()
    }

    /// Basic Transmutation has 29 points: metal 16, valuable 8, exchange 5.
    fn transmutation(metal: i32, valuable: i32, exchange: i32) -> Note {
        let counts = [
            (Aspect::Metal, metal),
            (Aspect::Valuable, valuable),
            (Aspect::Exchange, exchange),
        ];
        note("BASTRANS", &counts)
    }

    #[test]
    fn the_name_comes_at_a_fifth_and_the_percentage_above_a_third() {
        let list = research_list(&Metal::ALL);
        let name = list.name("BASTRANS");
        let lines = |points| tooltip(&list, Some(&transmutation(points, 0, 0)), false);
        assert_eq!(lines(0), [UNKNOWN_THEORY]);
        assert_eq!(lines(5), [UNKNOWN_THEORY]);
        assert_eq!(lines(6), [name]);
        assert_eq!(lines(9), [name]);
        assert_eq!(lines(10), [name, "34% complete"]);
        assert_eq!(lines(15), [name, "51% complete"]);
        assert_eq!(tooltip(&list, None, false), [UNKNOWN_THEORY]);
    }

    #[test]
    fn a_discovery_has_its_name_and_no_percentage() {
        let list = research_list(&Metal::ALL);
        let done = transmutation(16, 8, 5);
        let name = list.name("BASTRANS");
        assert_eq!(tooltip(&list, Some(&done), true), [name]);
        assert_eq!(tooltip(&list, Some(&done), false), [name, "100% complete"]);
    }

    #[test]
    fn the_overlay_has_the_main_aspects_colour_from_the_start() {
        let list = list();
        let light = Some(Light.color());
        for (note, discovery) in [
            (Note::new(&list, "MAIN").unwrap(), false),
            (main(1, 0), false),
            (main(4, 6), true),
        ] {
            assert_eq!(overlay_colour(&list, &note, discovery, false), light);
        }
    }

    #[test]
    fn only_notes_of_the_aspect_with_id_0_are_white() {
        assert_eq!(Wind.id(), 0);
        let list = list();
        let air = note("AIR", &[(Wind, 1)]);
        assert_eq!(overlay_colour(&list, &air, false, false), None);
        let wind = Some(Wind.color());
        assert_eq!(overlay_colour(&list, &air, true, false), wind);
    }

    #[test]
    fn notes_written_on_blank_ones_are_coloured_as_the_aspect_with_id_0() {
        let list = list();
        for note in [main(0, 0), main(1, 0)] {
            assert_eq!(overlay_colour(&list, &note, false, true), None);
        }
        let wind = Some(Wind.color());
        assert_eq!(overlay_colour(&list, &main(4, 6), true, true), wind);
    }

    #[test]
    fn only_finished_unknown_research_is_learnt() {
        let list = list();
        let root = known(&["ROOT"]);
        for note in [None, Some(main(4, 5)), Some(note("GONE", &[(Fire, 9)]))] {
            assert_eq!(right_click(&list, &root, note.as_ref()), Use::Nothing);
        }
        let done = main(4, 6);
        let again = right_click(&list, &known(&["ROOT", "MAIN"]), Some(&done));
        assert_eq!(again, Use::Nothing);
        let early = right_click(&list, &Known::default(), Some(&done));
        assert_eq!(early, Use::Missing);
    }

    #[test]
    fn siblings_are_learnt_in_order_when_their_requirements_are_met() {
        let list = list();
        for (before, learnt) in [
            (&["ROOT"][..], &["MAIN", "NOW", "AFTER_NOW"][..]),
            (&["ROOT", "OTHER"], &["MAIN", "NOW", "LATER", "AFTER_NOW"]),
            (&["ROOT", "NOW"], &["MAIN", "AFTER_NOW"]),
        ] {
            let used = right_click(&list, &known(before), Some(&main(4, 6)));
            assert_eq!(used, Use::Learn(learnt.to_vec()));
        }
    }

    #[test]
    fn the_tools_write_fifty_notes_and_stay_empty() {
        let mut damage = 0;
        let mut notes = 0;
        while let Some(after) = use_ink(damage) {
            damage = after;
            notes += 1;
        }
        assert_eq!((notes, damage), (50, 50));
    }

    #[test]
    fn only_an_allowed_cheat_sheet_teaches_all() {
        assert!(teaches_all(true, true));
        assert!(!teaches_all(true, false));
        assert!(!teaches_all(false, true));
    }

    #[test]
    fn the_sounds_are_as_loud_as_the_originals() {
        assert_eq!(LEARN_SOUND, ("thaumrust_3:learn", 0.75, 1.0));
        assert_eq!(PAGE_SOUND, ("thaumrust_3:page", 1.0, 1.0));
    }
}
