//! The research list (`ResearchList`): every entry by key, and the map's bounds.

use std::collections::{HashMap, HashSet};
use std::fmt;

use super::entry::{Entry, Metal};
use super::hash_order::hash_order;
use crate::aspects::aspect::Aspect;

/// The columns and rows the map spans. It always holds column 0, row 0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Bounds {
    pub min_column: i32,
    pub min_row: i32,
    pub max_column: i32,
    pub max_row: i32,
}

impl Bounds {
    fn grow(&mut self, column: i32, row: i32) {
        self.min_column = self.min_column.min(column);
        self.min_row = self.min_row.min(row);
        self.max_column = self.max_column.max(column);
        self.max_row = self.max_row.max(row);
    }
}

/// A mistake in the tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableError {
    DuplicateKey(&'static str),
    UnknownLink {
        from: &'static str,
        to: &'static str,
    },
    RepeatedAspect {
        key: &'static str,
        aspect: Aspect,
    },
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateKey(key) => write!(f, "research {key} is listed twice"),
            Self::UnknownLink { from, to } => {
                write!(f, "research {from} links to {to}, which is not listed")
            }
            Self::RepeatedAspect { key, aspect } => {
                write!(f, "research {key} lists the aspect {} twice", aspect.key())
            }
        }
    }
}

impl std::error::Error for TableError {}

/// The entries of this game, in the order of the tables.
#[derive(Debug, Clone, Default)]
pub struct ResearchList {
    entries: Vec<&'static Entry>,
    /// The same in the order of the original's `HashMap`.
    hashed: Vec<&'static Entry>,
    by_key: HashMap<&'static str, usize>,
    bounds: Bounds,
}

impl ResearchList {
    /// Builds the list from the tables. An entry that needs a metal the game
    /// does not have is left out. Links may point forward and across tables.
    pub fn build(tables: &[&'static [Entry]], found: &[Metal]) -> Result<Self, TableError> {
        let mut list = Self::default();
        for entry in tables.iter().copied().flatten() {
            if entry.needs.is_some_and(|metal| !found.contains(&metal)) {
                continue;
            }
            let mut seen = HashSet::new();
            if let Some(&(aspect, _)) = entry.aspects.iter().find(|(a, _)| !seen.insert(*a)) {
                return Err(TableError::RepeatedAspect {
                    key: entry.key,
                    aspect,
                });
            }
            if list.by_key.insert(entry.key, list.entries.len()).is_some() {
                return Err(TableError::DuplicateKey(entry.key));
            }
            list.entries.push(entry);
            list.bounds.grow(entry.column, entry.row);
        }
        for entry in &list.entries {
            if let Some(to) = entry.links().find(|key| !list.by_key.contains_key(key)) {
                return Err(TableError::UnknownLink {
                    from: entry.key,
                    to,
                });
            }
        }
        let hashed = hash_order(list.entries.iter().map(|entry| entry.key));
        list.hashed = hashed.into_iter().filter_map(|key| list.get(key)).collect();
        Ok(list)
    }

    pub fn get(&self, key: &str) -> Option<&'static Entry> {
        self.by_key.get(key).map(|&i| self.entries[i])
    }

    pub fn iter(&self) -> impl Iterator<Item = &'static Entry> + '_ {
        self.entries.iter().copied()
    }

    /// The entries as the original walks them ([`hash_order`]).
    pub fn in_hash_order(&self) -> impl Iterator<Item = &'static Entry> + '_ {
        self.hashed.iter().copied()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn bounds(&self) -> Bounds {
        self.bounds
    }

    /// The English name ([`Entry::name`]), "" for an unknown key.
    pub fn name(&self, key: &str) -> &'static str {
        self.get(key).map_or("", Entry::name)
    }

    /// The aspects in listed order, `None` for an unknown key.
    pub fn aspects(&self, key: &str) -> Option<&'static [(Aspect, i32)]> {
        self.get(key).map(|e| e.aspects)
    }

    /// The id of the main aspect; 0 for an unknown key or an entry without
    /// aspects, as in the original (0 is also the id of `Aspect::Wind`).
    pub fn main_aspect_id(&self, key: &str) -> u8 {
        self.get(key)
            .and_then(Entry::main_aspect)
            .map_or(0, Aspect::id)
    }

    /// How much of an aspect the research has, 0 for an unknown key.
    pub fn amount(&self, key: &str, aspect: Aspect) -> i32 {
        self.get(key).map_or(0, |e| e.amount(aspect))
    }
}

#[cfg(test)]
mod tests {
    use super::super::entry::Icon;
    use super::*;
    use Aspect::{Fire, Flesh, Light, Power, Wind};

    const ICON: Icon = Icon::Index(0);
    const A: &[Entry] = &[
        Entry::new("NITOR", &[(Power, 8), (Fire, 8), (Light, 4)], 3, 2, ICON).siblings(&["BALC"]),
        Entry::new("COPPER", &[], 2, -5, ICON)
            .parents(&["NITOR"])
            .needs(Metal::Copper),
    ];
    const B: &[Entry] = &[
        Entry::new("BALC", &[], 1, 0, ICON)
            .parents(&["NITOR"])
            .stub(),
        Entry::new("TALLOW", &[(Flesh, 5), (Fire, 2)], 7, 3, ICON).hidden(),
    ];

    fn list(found: &[Metal]) -> ResearchList {
        ResearchList::build(&[A, B], found).unwrap()
    }

    fn error(table: &'static [Entry]) -> TableError {
        ResearchList::build(&[A, B, table], &[]).unwrap_err()
    }

    #[test]
    fn look_ups_of_a_known_key() {
        let list = list(&[]);
        assert_eq!(list.get("BALC"), Some(&B[0]));
        assert_eq!(list.name("NITOR"), "Nitor");
        assert_eq!(list.aspects("TALLOW"), Some(&[(Flesh, 5), (Fire, 2)][..]));
        assert_eq!(list.amount("TALLOW", Fire), 2);
        assert_eq!(list.amount("TALLOW", Wind), 0);
        assert_eq!(list.main_aspect_id("TALLOW"), Flesh.id());
        assert_eq!(list.main_aspect_id("NITOR"), Power.id());
        assert_eq!(list.main_aspect_id("BALC"), 0);
        let keys: Vec<_> = list.iter().map(|e| e.key).collect();
        assert_eq!(keys, ["NITOR", "BALC", "TALLOW"]);
    }

    #[test]
    fn an_unknown_key_gives_nothing() {
        let list = list(&[]);
        assert_eq!(list.get("nitor"), None);
        assert_eq!(list.name("NOPE"), "");
        assert_eq!(list.aspects("NOPE"), None);
        assert_eq!(list.amount("NOPE", Fire), 0);
        assert_eq!(list.main_aspect_id("NOPE"), 0);
    }

    #[test]
    fn bounds_grow_from_the_middle_with_each_entry() {
        const LEFT: &[Entry] = &[Entry::new("ASPECT", &[], -6, -8, ICON)];
        let bounds = |min_column, min_row, max_column, max_row| Bounds {
            min_column,
            min_row,
            max_column,
            max_row,
        };
        let empty = ResearchList::build(&[], &[]).unwrap();
        assert!(empty.is_empty());
        assert_eq!(empty.bounds(), bounds(0, 0, 0, 0));
        assert_eq!(list(&[]).bounds(), bounds(0, 0, 7, 3));
        assert_eq!(list(&[Metal::Copper]).bounds(), bounds(0, -5, 7, 3));
        let left = ResearchList::build(&[LEFT], &[]).unwrap();
        assert_eq!(left.bounds(), bounds(-6, -8, 0, 0));
    }

    #[test]
    fn a_metal_entry_needs_its_metal() {
        assert!(list(&[Metal::Tin]).get("COPPER").is_none());
        let with = list(&[Metal::Tin, Metal::Copper]);
        assert_eq!(with.get("COPPER"), Some(&A[1]));
        assert_eq!(with.len(), 4);
    }

    #[test]
    fn every_kind_of_link_to_an_unknown_key_is_rejected() {
        const PARENT: &[Entry] = &[Entry::new("X", &[], 0, 0, ICON).parents(&["NITOR", "NOPE"])];
        const HIDDEN: &[Entry] = &[Entry::new("X", &[], 0, 0, ICON).hidden_parents(&["NOPE"])];
        const SIBLING: &[Entry] = &[Entry::new("X", &[], 0, 0, ICON).siblings(&["NOPE"])];
        for table in [PARENT, HIDDEN, SIBLING] {
            assert_eq!(
                error(table),
                TableError::UnknownLink {
                    from: "X",
                    to: "NOPE"
                }
            );
        }
    }

    #[test]
    fn repeated_keys_and_aspects_are_rejected() {
        const KEY: &[Entry] = &[Entry::new("BALC", &[], 0, 0, ICON)];
        const ASPECT: &[Entry] = &[Entry::new("X", &[(Fire, 1), (Fire, 2)], 0, 0, ICON)];
        assert_eq!(error(KEY), TableError::DuplicateKey("BALC"));
        assert_eq!(
            error(ASPECT),
            TableError::RepeatedAspect {
                key: "X",
                aspect: Fire
            }
        );
    }
}
