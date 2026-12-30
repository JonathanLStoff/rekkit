//! What research notes held in both hands show at each step of their progress, and where
//! (`HandheldItemRenderer#renderResearchNotes`). The sheet is 128 units square, y down.

use crate::aspects::aspect::Aspect;
use crate::research::list::ResearchList;
use crate::research::notes::Note;

/// The parchment reaches this far beyond the sheet on every side.
pub const MARGIN: f32 = 7.0;
pub const SHEET: f32 = 128.0;
/// The colour of every text.
pub const INK: u32 = 0x68_5E4A;

pub const TITLE_AT: [f32; 2] = [10.0, 10.0];
/// A longer title is shrunk to this.
const TITLE_WIDTH: f32 = 110.0;
/// From here on the title can be read.
const TITLE_READABLE: f32 = 0.2;

/// Half the edge of an icon.
pub const ICON_HALF: f32 = 6.0;
const ICONS_AT: [f32; 2] = [15.0, 28.0];
const ICON_STEP: [f32; 2] = [30.0, 13.0];
const ICONS_IN_ROW: usize = 4;
/// From this progress of its own on an aspect shows what it is.
const ICON_KNOWN: f32 = 0.3;
/// From this progress of its own on an aspect shows its percentage.
const PERCENT_SHOWN: f32 = 0.333_332;
/// The percentage's place from the middle of its icon, and its scale.
pub const PERCENT_AT: [f32; 2] = [13.0 * PERCENT_SCALE, -3.0 * PERCENT_SCALE];
pub const PERCENT_SCALE: f32 = 0.56;

/// From this total on all aspects show, and the text can be read.
const HALF_DONE: f32 = 0.5;
const TEXT_LEFT: f32 = 11.0;
pub const TEXT_SCALE: f32 = 0.63;
/// The text's lines are broken at this, before it is scaled.
pub const TEXT_WRAP: i32 = 180;
/// From one line of the text to the next, before it is scaled.
pub const LINE_HEIGHT: f32 = 9.0;

/// One aspect of the notes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Icon {
    /// The middle of the icon.
    pub at: [f32; 2],
    /// None while the player cannot tell which it is: the unknown icon, untinted.
    pub aspect: Option<Aspect>,
    pub percent: Option<i32>,
}

/// What notes show besides the names, which the client translates.
#[derive(Debug, Clone, PartialEq)]
pub struct NotesView {
    /// The title is in the enchanting table's letters.
    pub secret_title: bool,
    pub icons: Vec<Icon>,
    pub text_at: [f32; 2],
    /// The long text is in the enchanting table's letters.
    pub secret_text: bool,
}

impl NotesView {
    pub fn new(list: &ResearchList, note: &Note) -> Self {
        let total = note.total_progress(list);
        let shown = note
            .counts()
            .iter()
            .filter(|&&(_, count)| count > 0 || total >= HALF_DONE);
        let icons: Vec<Icon> = shown
            .enumerate()
            .map(|(index, &(aspect, _))| {
                let progress = note.aspect_progress(list, aspect);
                let (column, row) = (index % ICONS_IN_ROW, index / ICONS_IN_ROW);
                Icon {
                    at: [
                        ICONS_AT[0] + column as f32 * ICON_STEP[0],
                        ICONS_AT[1] + row as f32 * ICON_STEP[1],
                    ],
                    aspect: (progress >= ICON_KNOWN).then_some(aspect),
                    percent: (progress >= PERCENT_SHOWN).then_some((progress * 100.0) as i32),
                }
            })
            .collect();
        // Room for one row is kept when there is none.
        let rows = icons.len().div_ceil(ICONS_IN_ROW).max(1);
        Self {
            secret_title: total < TITLE_READABLE,
            icons,
            text_at: [TEXT_LEFT, 25.0 + rows as f32 * ICON_STEP[1]],
            secret_text: total < HALF_DONE,
        }
    }
}

/// How much a title of this width is shrunk.
pub fn title_scale(width: f32) -> f32 {
    if width <= TITLE_WIDTH {
        1.0
    } else {
        TITLE_WIDTH / width
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::entry::{Entry, Icon as EntryIcon};

    const TWO: &[(Aspect, i32)] = &[(Aspect::Fire, 50), (Aspect::Water, 50)];
    const SIX: &[(Aspect, i32)] = &[
        (Aspect::Fire, 10),
        (Aspect::Water, 10),
        (Aspect::Earth, 10),
        (Aspect::Wind, 10),
        (Aspect::Magic, 10),
        (Aspect::Evil, 10),
    ];
    const FOUR: &[(Aspect, i32)] = SIX.split_at(4).0;
    const TABLE: &[Entry] = &[
        Entry::new("TWO", TWO, 0, 0, EntryIcon::Item("minecraft:stone")),
        Entry::new("FOUR", FOUR, 1, 0, EntryIcon::Item("minecraft:stone")),
        Entry::new("SIX", SIX, 2, 0, EntryIcon::Item("minecraft:stone")),
    ];

    fn view(key: &str, progress: &[i32]) -> NotesView {
        let list = ResearchList::build(&[TABLE], &[]).unwrap();
        let tags: Vec<u8> = list.aspects(key).map_or(vec![Aspect::Fire.id()], |all| {
            all.iter().map(|(aspect, _)| aspect.id()).collect()
        });
        let saved = serde_json::json!({ "project": key, "tags": tags, "progress": progress });
        NotesView::new(&list, &serde_json::from_value(saved).unwrap())
    }

    /// Whether title and text are secret, and what each icon shows.
    type Seen = (bool, bool, Vec<(Option<Aspect>, Option<i32>)>);

    fn seen(progress: [i32; 2]) -> Seen {
        let view = view("TWO", &progress);
        let icons = view.icons.iter().map(|i| (i.aspect, i.percent)).collect();
        (view.secret_title, view.secret_text, icons)
    }

    const FIRE: Option<Aspect> = Some(Aspect::Fire);
    const WATER: Option<Aspect> = Some(Aspect::Water);

    #[test]
    fn fresh_notes_show_only_secret_letters() {
        assert_eq!(seen([0, 0]), (true, true, vec![]));
    }

    #[test]
    fn the_title_can_be_read_from_a_fifth() {
        assert!(seen([10, 9]).0);
        assert_eq!(seen([10, 10]), (false, true, vec![(None, None); 2]));
    }

    #[test]
    fn an_aspect_is_unknown_below_30_percent_of_its_own() {
        assert_eq!(seen([14, 0]).2, [(None, None)]);
        assert_eq!(seen([15, 0]).2, [(FIRE, None)]);
        // 30% of each, 30% in total.
        assert_eq!(
            seen([15, 15]),
            (false, true, vec![(FIRE, None), (WATER, None)])
        );
    }

    #[test]
    fn an_aspect_has_its_percentage_from_a_third_of_its_own() {
        assert_eq!(seen([16, 0]).2, [(FIRE, None)]);
        // 34% of each, 34% in total.
        assert_eq!(
            seen([17, 17]),
            (false, true, vec![(FIRE, Some(34)), (WATER, Some(34))])
        );
    }

    #[test]
    fn from_half_on_all_aspects_show_and_the_text_can_be_read() {
        assert_eq!(seen([49, 0]), (false, true, vec![(FIRE, Some(98))]));
        assert_eq!(
            seen([50, 0]),
            (false, false, vec![(FIRE, Some(100)), (None, None)])
        );
    }

    #[test]
    fn finished_notes_show_everything() {
        let all = vec![(FIRE, Some(100)), (WATER, Some(100))];
        assert_eq!(seen([50, 50]), (false, false, all));
    }

    #[test]
    fn aspects_without_progress_leave_no_gap() {
        let icons = view("SIX", &[0, 1, 0, 1, 0, 0]).icons;
        let places: Vec<_> = icons.iter().map(|icon| icon.at).collect();
        assert_eq!(places, [[15.0, 28.0], [45.0, 28.0]]);
    }

    #[test]
    fn four_aspects_to_a_row_and_the_text_below_them() {
        let six = view("SIX", &[10; 6]);
        assert_eq!(six.icons[3].at, [105.0, 28.0]);
        assert_eq!(six.icons[4].at, [15.0, 41.0]);
        assert_eq!(six.text_at, [11.0, 51.0]);
        assert_eq!(view("FOUR", &[10; 4]).text_at, [11.0, 38.0]);
        assert_eq!(view("SIX", &[0; 6]).text_at, [11.0, 38.0]);
    }

    #[test]
    fn notes_of_a_research_that_is_gone_stay_secret() {
        let gone = view("GONE", &[5]);
        assert!(gone.secret_title && gone.secret_text);
        assert_eq!((gone.icons[0].aspect, gone.icons[0].percent), (None, None));
    }

    #[test]
    fn only_a_title_over_110_wide_is_shrunk() {
        assert_eq!(title_scale(110.0), 1.0);
        assert_eq!(title_scale(220.0), 0.5);
    }
}
