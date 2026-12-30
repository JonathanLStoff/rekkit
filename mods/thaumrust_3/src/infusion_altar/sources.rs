//! Where the infusion altar gets its aspects (`TileInfusionWorkbench`, `InfuserObjectTags`): for each aspect the one
//! crucible, alembic or warded jar near it that holds most. Amounts are never added together.

use serde::{Deserialize, Serialize};

use crate::aspects::aspect::Aspect;
use crate::aspects::list::AspectList;

type Pos = [i32; 3];

/// How far to the sides and how far up and down it looks, from the north-west part.
pub const SIDEWAYS: i32 = 12;
pub const UPRIGHT: i32 = 5;
/// The ticks between two searches while the altar is in use.
pub const EVERY: i64 = 20;
/// The entry of the altar's block entity with its [`Sources`], which clients draw from.
pub const KEY: &str = "sources";

/// The places it looks at, in the original's order: of two sources that hold the same, the first one counts.
pub fn places([x, y, z]: Pos) -> impl Iterator<Item = Pos> {
    let sides = -SIDEWAYS..=SIDEWAYS;
    sides.clone().flat_map(move |dx| {
        sides
            .clone()
            .flat_map(move |dz| (-UPRIGHT..=UPRIGHT).map(move |dy| [x + dx, y + dy, z + dz]))
    })
}

/// Whether the altar looks for sources at all: it needs a wand and something in the grid.
pub fn in_use<T>(wand: Option<&T>, grid: &[Option<T>]) -> bool {
    wand.is_some() && grid.iter().any(Option::is_some)
}

/// Whether the search that comes round every [`EVERY`] ticks is due.
pub fn is_due(time: i64) -> bool {
    time.rem_euclid(EVERY) == 0
}

/// The best source of one aspect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub aspect: Aspect,
    pub amount: i32,
    pub pos: Pos,
}

/// An aspect a recipe asks for, as the screen shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Need {
    pub aspect: Aspect,
    pub amount: i32,
    /// Whether one source holds enough; the screen draws a missing one faint.
    pub found: bool,
}

/// The best source of each aspect in reach.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sources(Vec<Source>);

impl Sources {
    /// Counts what the source at `pos` holds, where it holds more than those before it.
    pub fn offer(&mut self, pos: Pos, held: &AspectList) {
        for (aspect, amount) in held.iter().filter(|(_, amount)| *amount > 0) {
            let new = Source {
                aspect,
                amount,
                pos,
            };
            match self.0.iter_mut().find(|best| best.aspect == aspect) {
                Some(best) if amount > best.amount => *best = new,
                Some(_) => {}
                None => self.0.push(new),
            }
        }
    }

    pub fn get(&self, aspect: Aspect) -> Option<&Source> {
        self.0.iter().find(|source| source.aspect == aspect)
    }

    /// The source that can pay `amount` of `aspect` by itself.
    fn payer(&self, aspect: Aspect, amount: i32) -> Option<&Source> {
        self.get(aspect).filter(|source| source.amount >= amount)
    }

    /// What a recipe needs, by name as the screen shows it, and whether it is there.
    pub fn needs(&self, required: &AspectList) -> Vec<Need> {
        let required = required.sorted_by_name().into_iter();
        required
            .map(|(aspect, amount)| Need {
                aspect,
                amount,
                found: self.payer(aspect, amount).is_some(),
            })
            .collect()
    }

    /// Whether every aspect has a source with enough of it. A recipe without aspects is always satisfied.
    pub fn satisfy(&self, required: &AspectList) -> bool {
        required
            .iter()
            .all(|(aspect, amount)| self.payer(aspect, amount).is_some())
    }

    /// The sources a recipe draws from, also while others are still missing: a stream runs from each to the altar.
    pub fn used(&self, required: &AspectList) -> Vec<Source> {
        required
            .iter()
            .filter_map(|(aspect, amount)| self.payer(aspect, amount).copied())
            .collect()
    }

    /// Charges one craft (`SlotCraftingInfusionWorkbench#a:34-39`): asks the linked source of each aspect for its
    /// price, whatever the search saw in it. `take` may refuse, as a source can go or run low after the search;
    /// the others pay all the same.
    pub fn charge(&self, required: &AspectList, mut take: impl FnMut(Source)) {
        for (aspect, amount) in required.iter() {
            if let Some(&Source { pos, .. }) = self.get(aspect) {
                take(Source {
                    aspect,
                    amount,
                    pos,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crucible::Crucible;
    use crate::warded_jar::Jar;

    const HERE: Pos = [100, 64, -30];

    fn list(held: &[(Aspect, i32)]) -> AspectList {
        held.iter().copied().collect()
    }

    fn sources(held: &[(Pos, Aspect, i32)]) -> Sources {
        let mut sources = Sources::default();
        for &(pos, aspect, amount) in held {
            sources.offer(pos, &list(&[(aspect, amount)]));
        }
        sources
    }

    fn charged(sources: &Sources, required: &AspectList) -> Vec<Source> {
        let mut parts = Vec::new();
        sources.charge(required, |part| parts.push(part));
        parts
    }

    #[test]
    fn it_looks_12_to_the_sides_and_5_up_and_down() {
        let all: Vec<Pos> = places(HERE).collect();
        assert_eq!(all.len(), 25 * 25 * 11);
        let has = |[x, y, z]: Pos| all.contains(&[HERE[0] + x, HERE[1] + y, HERE[2] + z]);
        for inside in [[12, 5, 12], [-12, -5, -12], [0, 5, 0], [0, 0, 12]] {
            assert!(has(inside), "{inside:?}");
        }
        for outside in [[13, 0, 0], [0, 0, -13], [0, 6, 0], [0, -6, 0]] {
            assert!(!has(outside), "{outside:?}");
        }
        // Up first, then south, then east.
        assert_eq!(all[1], [88, 60, -42]);
        assert_eq!(all[11], [88, 59, -41]);
    }

    #[test]
    fn it_looks_only_with_a_wand_and_something_in_the_grid() {
        assert!(in_use(Some(&1), &[None, Some(2)]));
        assert!(!in_use(None, &[None, Some(2)]));
        assert!(!in_use(Some(&1), &[None, None]));
        let due: Vec<i64> = (0..=40).filter(|time| is_due(*time)).collect();
        assert_eq!(due, [0, 20, 40]);
    }

    #[test]
    fn two_sources_never_add_up() {
        let two = sources(&[([0; 3], Aspect::Motion, 8), ([1; 3], Aspect::Motion, 8)]);
        let core = list(&[(Aspect::Motion, 12)]);
        assert!(!two.satisfy(&core));
        assert!(two.used(&core).is_empty());
        // The first of two equal ones.
        assert_eq!(two.get(Aspect::Motion).map(|s| s.pos), Some([0; 3]));
    }

    #[test]
    fn the_fullest_pays_the_price_only() {
        let core = list(&[(Aspect::Motion, 12)]);
        for held in [
            [([0; 3], Aspect::Motion, 20), ([1; 3], Aspect::Motion, 30)],
            [([1; 3], Aspect::Motion, 30), ([0; 3], Aspect::Motion, 20)],
        ] {
            let paid = charged(&sources(&held), &core);
            let expected = Source {
                aspect: Aspect::Motion,
                amount: 12,
                pos: [1; 3],
            };
            assert_eq!(paid, [expected]);
        }
        assert!(sources(&[([0; 3], Aspect::Motion, 12)]).satisfy(&core));
        assert!(!sources(&[([0; 3], Aspect::Motion, 11)]).satisfy(&core));
    }

    #[test]
    fn a_missing_aspect_is_shown_and_blocks_the_others() {
        let glass = list(&[(Aspect::Vision, 4), (Aspect::Crystal, 4)]);
        let half = sources(&[([2; 3], Aspect::Crystal, 9), ([3; 3], Aspect::Vision, 3)]);
        let mut found: Vec<_> = half.needs(&glass);
        found.retain(|need| need.found);
        assert_eq!(half.needs(&glass).len(), 2);
        assert_eq!(
            found,
            [Need {
                aspect: Aspect::Crystal,
                amount: 4,
                found: true
            }]
        );
        assert!(!half.satisfy(&glass));
        let used: Vec<Pos> = half.used(&glass).iter().map(|s| s.pos).collect();
        assert_eq!(used, [[2; 3]]);
    }

    #[test]
    fn one_source_can_pay_several_aspects() {
        let mut crucible = Sources::default();
        crucible.offer([5; 3], &list(&[(Aspect::Vision, 4), (Aspect::Crystal, 6)]));
        let glass = list(&[(Aspect::Vision, 4), (Aspect::Crystal, 4)]);
        let paid = charged(&crucible, &glass);
        assert!(paid.len() == 2 && paid.iter().all(|s| s.pos == [5; 3] && s.amount == 4));
    }

    #[test]
    fn a_recipe_without_aspects_needs_no_source() {
        let none = Sources::default();
        assert!(none.satisfy(&AspectList::new()));
        assert!(charged(&none, &AspectList::new()).is_empty());
    }

    const CRUCIBLE: Pos = [1; 3];
    const JAR: Pos = [2; 3];

    /// A crucible with Vision and a jar with Crystal, as the altar's search saw them, and what a craft takes.
    fn linked() -> (Crucible, Jar, Sources, AspectList) {
        let mut crucible = Crucible::default();
        crucible.add(Aspect::Vision, 10);
        let jar = Jar::holding(Aspect::Crystal, 9);
        let mut found = Sources::default();
        found.offer(CRUCIBLE, crucible.aspects());
        found.offer(JAR, &jar.aspects());
        let glass = list(&[(Aspect::Vision, 4), (Aspect::Crystal, 4)]);
        assert!(found.satisfy(&glass));
        (crucible, jar, found, glass)
    }

    #[test]
    fn a_source_that_vanished_does_not_spare_the_others() {
        // Whichever of the two went: the order of the aspects must not matter.
        let (mut crucible, _, found, glass) = linked();
        let mut paid = Vec::new();
        found.charge(&glass, |part| {
            paid.push(part.pos == CRUCIBLE && crucible.take(part.aspect, part.amount));
        });
        paid.sort_unstable();
        assert_eq!(paid, [false, true]);
        assert_eq!(crucible.aspects().amount(Aspect::Vision), 6);
        assert!(crucible.spills_next());

        let (_, mut jar, found, glass) = linked();
        found.charge(&glass, |part| {
            let _ = part.pos == JAR && jar.take(part.aspect, part.amount);
        });
        assert_eq!(jar.contents(), Some((Aspect::Crystal, 5)));
    }

    #[test]
    fn a_source_that_ran_low_keeps_its_rest_and_the_others_pay() {
        let (mut crucible, mut jar, found, glass) = linked();
        assert!(jar.take(Aspect::Crystal, 6));
        found.charge(&glass, |part| {
            let _ = match part.pos {
                CRUCIBLE => crucible.take(part.aspect, part.amount),
                _ => jar.take(part.aspect, part.amount),
            };
        });
        assert_eq!(jar.contents(), Some((Aspect::Crystal, 3)));
        assert_eq!(crucible.aspects().amount(Aspect::Vision), 6);
    }

    #[test]
    fn the_link_counts_and_not_the_amount_the_search_saw() {
        // Filled up since: the search saw too little.
        let core = list(&[(Aspect::Motion, 12)]);
        let low = sources(&[([4; 3], Aspect::Motion, 11)]);
        let parts = charged(&low, &core);
        assert!(parts.len() == 1 && parts[0].pos == [4; 3] && parts[0].amount == 12);
        // An aspect without a link is not charged, the other is.
        let both = list(&[(Aspect::Motion, 12), (Aspect::Vision, 4)]);
        assert_eq!(charged(&low, &both), parts);
    }
}
