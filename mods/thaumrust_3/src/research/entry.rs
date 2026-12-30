//! A research entry (`ResearchItem`), as the tables `entries_a` to `entries_d`
//! write it:
//!
//! ```ignore
//! pub const ENTRIES: &[Entry] = &[
//!     Entry::new("NITOR", &[(Aspect::Power, 8), (Aspect::Light, 8)], 3, 2, Icon::Item("thaumrust_3:nitor"))
//!         .siblings(&["BALC"]),
//! ];
//! ```
//!
//! The texts are in the lang file, under the keys of [`lang_key`].

use super::book::{english, lang_key};
use crate::aspects::aspect::Aspect;

/// What the map and the popup draw for an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    /// An item, by its full id.
    Item(&'static str),
    /// The original's icon index, for an entry without an item.
    Index(u8),
}

/// A metal of other mods. Its entry exists only if the game has the metal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metal {
    Copper,
    Tin,
    Silver,
    Lead,
}

impl Metal {
    pub const ALL: [Self; 4] = [Self::Copper, Self::Tin, Self::Silver, Self::Lead];
}

/// One research. Links are keys of other entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub key: &'static str,
    /// In the order of the original's table, which settles a tie for the main
    /// aspect. Each aspect comes once.
    pub aspects: &'static [(Aspect, i32)],
    pub column: i32,
    pub row: i32,
    pub icon: Icon,
    pub parents: &'static [&'static str],
    /// The original's `parentsHidden`.
    pub hidden_parents: &'static [&'static str],
    pub siblings: &'static [&'static str],
    pub special: bool,
    pub stub: bool,
    pub alternate: bool,
    pub hidden: bool,
    pub lost: bool,
    pub auto_unlock: bool,
    /// The metal the game must have for this entry to exist.
    pub needs: Option<Metal>,
}

impl Entry {
    /// An entry without links or flags.
    pub const fn new(
        key: &'static str,
        aspects: &'static [(Aspect, i32)],
        column: i32,
        row: i32,
        icon: Icon,
    ) -> Self {
        Self {
            key,
            aspects,
            column,
            row,
            icon,
            parents: &[],
            hidden_parents: &[],
            siblings: &[],
            special: false,
            stub: false,
            alternate: false,
            hidden: false,
            lost: false,
            auto_unlock: false,
            needs: None,
        }
    }

    pub const fn parents(mut self, keys: &'static [&'static str]) -> Self {
        self.parents = keys;
        self
    }

    pub const fn hidden_parents(mut self, keys: &'static [&'static str]) -> Self {
        self.hidden_parents = keys;
        self
    }

    pub const fn siblings(mut self, keys: &'static [&'static str]) -> Self {
        self.siblings = keys;
        self
    }

    pub const fn special(mut self) -> Self {
        self.special = true;
        self
    }

    pub const fn stub(mut self) -> Self {
        self.stub = true;
        self
    }

    pub const fn alternate(mut self) -> Self {
        self.alternate = true;
        self
    }

    pub const fn hidden(mut self) -> Self {
        self.hidden = true;
        self
    }

    pub const fn lost(mut self) -> Self {
        self.lost = true;
        self
    }

    pub const fn auto_unlock(mut self) -> Self {
        self.auto_unlock = true;
        self
    }

    pub const fn needs(mut self, metal: Metal) -> Self {
        self.needs = Some(metal);
        self
    }

    /// The name in English, as `research.xml` has it; "" if it has none for the
    /// key. A client shows the lang key [`lang_key`]`(key, "name")` instead.
    pub fn name(&self) -> &'static str {
        english(&lang_key(self.key, "name"))
    }

    /// The line under the name in the map's popup, as [`Self::name`].
    pub fn popup_text(&self) -> &'static str {
        english(&lang_key(self.key, "popup"))
    }

    /// The long text, as [`Self::name`]. Not every entry has one.
    pub fn long_text(&self) -> &'static str {
        english(&lang_key(self.key, "long"))
    }

    /// Every key this entry links to.
    pub fn links(&self) -> impl Iterator<Item = &'static str> {
        [self.parents, self.hidden_parents, self.siblings]
            .into_iter()
            .flatten()
            .copied()
    }

    /// The amount of an aspect, 0 if the entry has none of it.
    pub fn amount(&self, aspect: Aspect) -> i32 {
        self.aspects
            .iter()
            .find(|(a, _)| *a == aspect)
            .map_or(0, |&(_, amount)| amount)
    }

    /// The aspect with the largest amount, the first listed on a tie; `None`
    /// for an entry without aspects.
    pub fn main_aspect(&self) -> Option<Aspect> {
        let mut main = None;
        let mut largest = 0;
        for &(aspect, amount) in self.aspects {
            if amount > largest {
                main = Some(aspect);
                largest = amount;
            }
        }
        main
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Aspect::{Fire, Flesh, Light, Magic, Power, Wind};

    const PLAIN: Entry = Entry::new("PLAIN", &[], -6, -8, Icon::Index(9));

    fn main_of(aspects: &'static [(Aspect, i32)]) -> Option<Aspect> {
        Entry::new("X", aspects, 0, 0, Icon::Index(0)).main_aspect()
    }

    #[test]
    fn main_aspect_is_the_largest_and_the_first_listed_on_a_tie() {
        assert_eq!(main_of(&[(Flesh, 16), (Magic, 8)]), Some(Flesh));
        assert_eq!(main_of(&[(Power, 4), (Fire, 16), (Light, 8)]), Some(Fire));
        // Fire has the lower id: the listed order counts, not the id.
        assert_eq!(main_of(&[(Power, 8), (Fire, 8)]), Some(Power));
        assert_eq!(main_of(&[(Fire, 8), (Power, 8)]), Some(Fire));
        assert_eq!(main_of(&[]), None);
        assert_eq!(main_of(&[(Fire, 0)]), None);
    }

    #[test]
    fn a_new_entry_has_no_links_or_flags() {
        let e = PLAIN;
        assert_eq!((e.column, e.row, e.icon), (-6, -8, Icon::Index(9)));
        assert_eq!(e.links().count(), 0);
        assert!(!(e.special || e.stub || e.alternate || e.hidden || e.lost || e.auto_unlock));
        assert_eq!(e.needs, None);
    }

    #[test]
    fn the_texts_are_found_by_the_key() {
        let nitor = Entry::new("NITOR", &[], 0, 0, Icon::Index(0));
        assert_eq!(
            (nitor.name(), nitor.popup_text()),
            ("Nitor", "Eternal flame")
        );
        assert!(nitor.long_text().starts_with("This glowing flame"));
        assert_eq!(
            (PLAIN.name(), PLAIN.popup_text(), PLAIN.long_text()),
            ("", "", "")
        );
    }

    #[test]
    fn each_flag_sets_only_itself() {
        let flags = |e: Entry| {
            [
                e.special,
                e.stub,
                e.alternate,
                e.hidden,
                e.lost,
                e.auto_unlock,
            ]
        };
        let set = [
            PLAIN.special(),
            PLAIN.stub(),
            PLAIN.alternate(),
            PLAIN.hidden(),
            PLAIN.lost(),
            PLAIN.auto_unlock(),
        ];
        for (i, entry) in set.into_iter().enumerate() {
            let expected: [bool; 6] = std::array::from_fn(|j| i == j);
            assert_eq!(flags(entry), expected);
        }
    }

    #[test]
    fn links_and_amounts() {
        let e = Entry::new("X", &[(Flesh, 5), (Fire, 2)], 7, 3, Icon::Item("a:b"))
            .parents(&["P", "Q"])
            .hidden_parents(&["H"])
            .siblings(&["S"]);
        assert_eq!(e.links().collect::<Vec<_>>(), ["P", "Q", "H", "S"]);
        assert_eq!((e.amount(Flesh), e.amount(Fire), e.amount(Wind)), (5, 2, 0));
    }
}
