//! Aspect lists (`ObjectTags`): an amount for each aspect in them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::aspect::Aspect;

/// Aspects with their amounts. An amount can be negative: see
/// [`remove`](Self::remove).
///
/// Saves and packets hold it as `[id, amount]` pairs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "Vec<(u8, i32)>", from = "Vec<(u8, i32)>")]
pub struct AspectList {
    amounts: BTreeMap<Aspect, i32>,
}

impl AspectList {
    pub fn new() -> Self {
        Self::default()
    }

    /// How many different aspects there are.
    pub fn len(&self) -> usize {
        self.amounts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.amounts.is_empty()
    }

    /// The amount of an aspect, 0 if it is not in the list.
    pub fn amount(&self, aspect: Aspect) -> i32 {
        self.amounts.get(&aspect).copied().unwrap_or(0)
    }

    /// Aspects and amounts in id order.
    pub fn iter(&self) -> impl Iterator<Item = (Aspect, i32)> + '_ {
        self.amounts
            .iter()
            .map(|(&aspect, &amount)| (aspect, amount))
    }

    /// Aspects and amounts by player-facing name, the order they are shown in.
    pub fn sorted_by_name(&self) -> Vec<(Aspect, i32)> {
        let mut entries: Vec<_> = self.iter().collect();
        entries.sort_by_key(|(aspect, _)| aspect.name());
        entries
    }

    /// Adds to what is there. Working off a negative amount can leave an entry
    /// of 0, as in the original.
    pub fn add(&mut self, aspect: Aspect, amount: i32) -> &mut Self {
        let sum = self.amount(aspect).wrapping_add(amount);
        self.amounts.insert(aspect, sum);
        self
    }

    /// Keeps the larger of the amount there and this one.
    pub fn merge(&mut self, aspect: Aspect, amount: i32) -> &mut Self {
        self.amounts
            .entry(aspect)
            .and_modify(|old| *old = amount.max(*old))
            .or_insert(amount);
        self
    }

    /// Takes an amount away; false, and no change, if there is too little.
    /// An aspect that reaches 0 leaves the list.
    pub fn reduce(&mut self, aspect: Aspect, amount: i32) -> bool {
        let present = self.amount(aspect);
        if present < amount {
            return false;
        }
        let left = present.wrapping_sub(amount);
        if left <= 0 {
            self.amounts.remove(&aspect);
        } else {
            self.amounts.insert(aspect, left);
        }
        true
    }

    /// Like [`reduce`](Self::reduce), but with none of the aspect there it
    /// stores the amount as a negative one, which a later `add` works off.
    /// With some but too little nothing changes.
    pub fn remove(&mut self, aspect: Aspect, amount: i32) -> &mut Self {
        if !self.reduce(aspect, amount) && self.amount(aspect) == 0 {
            self.amounts.insert(aspect, amount.wrapping_neg());
        }
        self
    }
}

impl From<AspectList> for Vec<(u8, i32)> {
    fn from(list: AspectList) -> Self {
        list.iter().map(|(a, amount)| (a.id(), amount)).collect()
    }
}

impl From<Vec<(u8, i32)>> for AspectList {
    fn from(pairs: Vec<(u8, i32)>) -> Self {
        pairs
            .into_iter()
            .map(|(id, amount)| (Aspect::from_id(id), amount))
            .collect()
    }
}

/// Amounts of an aspect that comes more than once add up.
impl FromIterator<(Aspect, i32)> for AspectList {
    fn from_iter<I: IntoIterator<Item = (Aspect, i32)>>(iter: I) -> Self {
        let mut list = Self::new();
        for (aspect, amount) in iter {
            list.add(aspect, amount);
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Aspect::*;

    fn list(entries: &[(Aspect, i32)]) -> AspectList {
        entries.iter().copied().collect()
    }

    #[test]
    fn add_sums() {
        let mut l = AspectList::new();
        assert!(l.is_empty());
        l.add(Rock, 2).add(Rock, 3).add(Fire, 1);
        assert_eq!((l.amount(Rock), l.amount(Fire), l.amount(Water)), (5, 1, 0));
        assert_eq!(l.len(), 2);
    }

    #[test]
    fn merge_keeps_the_larger() {
        let mut l = list(&[(Magic, 4)]);
        l.merge(Magic, 2).merge(Knowledge, 8);
        assert_eq!((l.amount(Magic), l.amount(Knowledge)), (4, 8));
        l.merge(Magic, 6);
        assert_eq!(l.amount(Magic), 6);
    }

    #[test]
    fn reduce_fails_without_a_change() {
        let mut l = list(&[(Metal, 3)]);
        assert!(!l.reduce(Metal, 4));
        assert!(!l.reduce(Wood, 1));
        assert_eq!(l, list(&[(Metal, 3)]));
        assert!(l.reduce(Metal, 1));
        assert_eq!(l.amount(Metal), 2);
        assert!(l.reduce(Metal, 2));
        assert!(l.is_empty());
    }

    #[test]
    fn remove_takes_away_and_ignores_too_little() {
        let mut l = list(&[(Metal, 3)]);
        l.remove(Metal, 4);
        assert_eq!(l.amount(Metal), 3);
        l.remove(Metal, 1);
        assert_eq!(l.amount(Metal), 2);
        l.remove(Metal, 2);
        assert!(l.is_empty());
    }

    #[test]
    fn remove_from_none_is_worked_off_by_add() {
        let mut l = AspectList::new();
        l.remove(Wood, 3);
        assert_eq!((l.amount(Wood), l.len()), (-3, 1));
        // Below 0 is neither enough nor none: a second remove does nothing.
        l.remove(Wood, 2);
        assert_eq!(l.amount(Wood), -3);
        l.add(Wood, 3);
        assert_eq!((l.amount(Wood), l.len()), (0, 1));
        l.add(Wood, 5);
        assert_eq!(l.amount(Wood), 5);
    }

    #[test]
    fn sorted_by_player_facing_name() {
        let l = list(&[
            (Wind, 1),
            (Insect, 2),
            (Water, 3),
            (Beast, 4),
            (Eldritch, 5),
        ]);
        assert_eq!(
            l.sorted_by_name(),
            [
                (Eldritch, 5),
                (Water, 3),
                (Wind, 1),
                (Beast, 4),
                (Insect, 2)
            ]
        );
    }

    #[test]
    fn saved_by_id() {
        let mut l: AspectList = Aspect::ALL
            .iter()
            .map(|&a| (a, i32::from(a.id()) + 1))
            .collect();
        l.reduce(Fire, 7);
        l.remove(Fire, 300);
        let json = serde_json::to_string(&l).unwrap();
        assert_eq!(serde_json::from_str::<AspectList>(&json).unwrap(), l);
        assert_eq!(
            serde_json::to_string(&list(&[(Unknown, 1), (Metal, 9)])).unwrap(),
            "[[12,9],[63,1]]"
        );
        let unknown_id: AspectList = serde_json::from_str("[[13,2]]").unwrap();
        assert_eq!(unknown_id, list(&[(Flux, 2)]));
    }
}
