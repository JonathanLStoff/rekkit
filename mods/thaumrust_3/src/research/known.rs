//! The research a player knows.

use serde::{Deserialize, Serialize};

use super::list::ResearchList;

/// The finished research of one player, in the order it was finished. Saved as
/// the list of keys; a key the game no longer has stays in it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "Vec<String>", from = "Vec<String>")]
pub struct Known {
    keys: Vec<String>,
}

impl Known {
    /// Whether the player finished this key. Unlike [`Self::is_complete`], an
    /// unknown key is not special.
    pub fn contains(&self, key: &str) -> bool {
        self.keys.iter().any(|k| k == key)
    }

    /// Whether the research is no obstacle: finished, or not in the list.
    pub fn is_complete(&self, list: &ResearchList, key: &str) -> bool {
        list.get(key).is_none() || self.contains(key)
    }

    /// Finishes a research. False, and no change, if it already was.
    pub fn complete(&mut self, key: &str) -> bool {
        let new = !self.contains(key);
        if new {
            self.keys.push(key.to_owned());
        }
        new
    }

    /// Whether all parents and all hidden parents are finished. False for an
    /// unknown key, which cannot be researched (the original crashes on it).
    pub fn has_requirements(&self, list: &ResearchList, key: &str) -> bool {
        list.get(key).is_some_and(|entry| {
            let mut needed = entry.parents.iter().chain(entry.hidden_parents);
            needed.all(|parent| self.contains(parent))
        })
    }

    /// Adds the entries everyone has, as each login does. Gives the new ones.
    pub fn unlock_auto(&mut self, list: &ResearchList) -> Vec<&'static str> {
        list.iter()
            .filter(|entry| entry.auto_unlock)
            .map(|entry| entry.key)
            .filter(|key| self.complete(key))
            .collect()
    }

    /// The finished keys, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.keys.iter().map(String::as_str)
    }
}

impl From<Vec<String>> for Known {
    /// Reads a saved list; a key listed twice counts once.
    fn from(saved: Vec<String>) -> Self {
        let mut known = Self::default();
        for key in &saved {
            known.complete(key);
        }
        known
    }
}

impl From<Known> for Vec<String> {
    fn from(known: Known) -> Self {
        known.keys
    }
}

#[cfg(test)]
mod tests {
    use super::super::entry::{Entry, Icon};
    use super::*;

    const ICON: Icon = Icon::Index(0);
    const TABLE: &[Entry] = &[
        Entry::new("ASPECT", &[], 0, 0, ICON).auto_unlock(),
        Entry::new("NITOR", &[], 1, 0, ICON),
        Entry::new("AURA", &[], 2, 0, ICON).auto_unlock(),
        Entry::new("BOTH", &[], 3, 0, ICON).parents(&["ASPECT", "NITOR"]),
        Entry::new("SECRET", &[], 4, 0, ICON).hidden_parents(&["NITOR", "AURA"]),
        Entry::new("MIXED", &[], 5, 0, ICON)
            .parents(&["NITOR"])
            .hidden_parents(&["AURA"])
            .siblings(&["BOTH"]),
    ];

    fn list() -> ResearchList {
        ResearchList::build(&[TABLE], &[]).unwrap()
    }

    fn known(keys: &[&str]) -> Known {
        keys.iter()
            .map(|k| k.to_string())
            .collect::<Vec<_>>()
            .into()
    }

    #[test]
    fn finishing_says_whether_it_was_new() {
        let mut player = Known::default();
        assert!(!player.is_complete(&list(), "NITOR"));
        assert!(player.complete("NITOR"));
        assert!(player.is_complete(&list(), "NITOR"));
        assert!(!player.complete("NITOR"));
        assert_eq!(player, known(&["NITOR"]));
    }

    #[test]
    fn one_player_does_not_finish_it_for_another() {
        let (mut first, second) = (Known::default(), Known::default());
        first.complete("NITOR");
        assert!(!second.is_complete(&list(), "NITOR"));
    }

    #[test]
    fn an_unknown_key_counts_as_finished() {
        let mut player = Known::default();
        assert!(player.is_complete(&list(), "NOPE"));
        assert!(player.is_complete(&list(), "nitor"));
        assert!(!player.contains("NOPE"));
        assert!(player.complete("NOPE"));
        assert!(!player.has_requirements(&list(), "NOPE"));
    }

    #[test]
    fn requirements_are_all_parents_and_all_hidden_parents() {
        let has = |keys: &[&str], key| known(keys).has_requirements(&list(), key);
        assert!(has(&[], "NITOR"));
        for (key, a, b) in [
            ("BOTH", "ASPECT", "NITOR"),
            ("SECRET", "NITOR", "AURA"),
            ("MIXED", "NITOR", "AURA"),
        ] {
            assert!(!has(&[], key), "{key}");
            assert!(!has(&[a], key), "{key}");
            assert!(!has(&[b], key), "{key}");
            assert!(has(&[a, b], key), "{key}");
        }
    }

    #[test]
    fn a_login_adds_the_auto_unlocked_once() {
        let mut player = known(&["NITOR", "AURA"]);
        assert_eq!(player.unlock_auto(&list()), ["ASPECT"]);
        assert!(player.unlock_auto(&list()).is_empty());
        assert_eq!(player, known(&["NITOR", "AURA", "ASPECT"]));

        let mut new = Known::default();
        assert_eq!(new.unlock_auto(&list()), ["ASPECT", "AURA"]);
        assert!(new.iter().eq(["ASPECT", "AURA"]));
    }

    #[test]
    fn saved_as_the_list_of_keys() {
        let player = known(&["NITOR", "GONE", "ASPECT"]);
        let json = serde_json::to_string(&player).unwrap();
        assert_eq!(json, r#"["NITOR","GONE","ASPECT"]"#);
        assert_eq!(serde_json::from_str::<Known>(&json).unwrap(), player);
        let twice: Known = serde_json::from_str(r#"["NITOR","AURA","NITOR"]"#).unwrap();
        assert_eq!(twice, known(&["NITOR", "AURA"]));
        assert_eq!(
            serde_json::from_str::<Known>("[]").unwrap(),
            Known::default()
        );
    }
}
