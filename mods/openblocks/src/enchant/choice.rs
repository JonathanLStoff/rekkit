//! The pranks there are, which of them may run, and in which order they are tried
//! (`OpenBlocks.postInit`, `FlimFlamRegistry`, `FlimFlamEnchantmentsHandler.deliverKarma`). What a
//! prank does is in the hooks crate.

#[derive(Debug, PartialEq, Eq)]
pub struct Prank {
    pub key: &'static str,
    /// Taken off the luck after it: below 0, so the luck rises.
    pub cost: i32,
    pub weight: i32,
    /// It runs only at this luck or worse.
    pub luck: i32,
    /// It kills nobody, or very rarely.
    pub safe: bool,
    /// The player is not told.
    pub silent: bool,
}

const fn prank(key: &'static str, cost: i32, weight: i32) -> Prank {
    Prank {
        key,
        cost,
        weight,
        luck: cost,
        safe: false,
        silent: false,
    }
}

const fn safe(key: &'static str, cost: i32, weight: i32) -> Prank {
    Prank {
        safe: true,
        ..prank(key, cost, weight)
    }
}

pub const PRANKS: [Prank; 17] = [
    safe("inventory-shuffle", -50, 100),
    safe("useless-tool", -125, 50),
    safe("bane", -125, 100),
    safe("epic-lore", -10, 100),
    safe("living-rename", -10, 100),
    safe("squid", -75, 50),
    safe("sheep-dye", -5, 50),
    safe("invisible-mobs", -25, 10),
    Prank {
        silent: true,
        ..safe("sound", -5, 150)
    },
    prank("snowballs", -50, 50),
    prank("teleport", -100, 30),
    prank("mount", -150, 25),
    Prank {
        luck: -300,
        ..prank("encase", -50, 50)
    },
    prank("creepers", -60, 50),
    prank("disarm", -50, 50),
    prank("effect", -75, 75),
    Prank {
        luck: -400,
        ..prank("skyblock", -100, 150)
    },
];

pub fn named(key: &str) -> Option<&'static Prank> {
    PRANKS.iter().find(|prank| prank.key == key)
}

/// The settings that forbid pranks.
#[derive(Clone, Copy, Debug)]
pub struct Rules<'a> {
    pub safe_only: bool,
    pub list: &'a [String],
    /// Only what is on the list may run, instead of all else.
    pub reversed: bool,
}

impl Rules<'_> {
    pub fn allow(&self, prank: &Prank) -> bool {
        let listed = self.list.iter().any(|name| name == prank.key);
        (prank.safe || !self.safe_only) && listed == self.reversed
    }
}

/// The names of a list that no prank has.
pub fn unknown(list: &[String]) -> impl Iterator<Item = &str> {
    let names = list.iter().map(String::as_str);
    names.filter(|name| named(name).is_none())
}

/// The pranks for this luck in the order they are tried in, each once; the heavier ones tend to
/// come first. `below` gives a number from 0 to under the one it is asked for.
pub fn order(
    luck: i32,
    rules: Rules<'_>,
    mut below: impl FnMut(i32) -> i32,
) -> Vec<&'static Prank> {
    let fits = |prank: &&Prank| luck <= prank.luck && rules.allow(prank);
    let mut left: Vec<&Prank> = PRANKS.iter().filter(fits).collect();
    for end in (1..left.len()).rev() {
        left.swap(end, below(end as i32 + 1) as usize);
    }
    let mut order = Vec::new();
    while !left.is_empty() {
        let drawn = below(left.iter().map(|prank| prank.weight).sum());
        let mut reached = 0;
        let at = left.iter().position(|prank| {
            reached += prank.weight;
            drawn <= reached
        });
        order.push(left.remove(at.unwrap_or(0)));
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Rules = Rules {
        safe_only: false,
        list: &[],
        reversed: false,
    };

    fn random() -> impl FnMut(i32) -> i32 {
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        move |bound| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            ((state >> 33) % bound as u64) as i32
        }
    }

    fn keys(luck: i32, rules: Rules) -> Vec<&'static str> {
        let mut keys: Vec<_> = order(luck, rules, random())
            .iter()
            .map(|prank| prank.key)
            .collect();
        keys.sort_unstable();
        keys
    }

    #[test]
    fn the_numbers_of_the_original() {
        assert!(PRANKS.iter().all(|prank| prank.cost < 0));
        assert_eq!(PRANKS.iter().filter(|prank| prank.safe).count(), 9);
        let silent: Vec<_> = PRANKS.iter().filter(|prank| prank.silent).collect();
        assert_eq!(silent, [named("sound").unwrap()]);
        assert_eq!(PRANKS.iter().map(|prank| prank.weight).sum::<i32>(), 1190);
        for (at, prank) in PRANKS.iter().enumerate() {
            assert_eq!(named(prank.key), Some(&PRANKS[at]));
        }
    }

    #[test]
    fn each_prank_costs_and_weighs_as_in_the_original() {
        let table = [
            ("inventory-shuffle", -50, 100, -50),
            ("useless-tool", -125, 50, -125),
            ("bane", -125, 100, -125),
            ("epic-lore", -10, 100, -10),
            ("living-rename", -10, 100, -10),
            ("squid", -75, 50, -75),
            ("sheep-dye", -5, 50, -5),
            ("invisible-mobs", -25, 10, -25),
            ("sound", -5, 150, -5),
            ("snowballs", -50, 50, -50),
            ("teleport", -100, 30, -100),
            ("mount", -150, 25, -150),
            ("encase", -50, 50, -300),
            ("creepers", -60, 50, -60),
            ("disarm", -50, 50, -50),
            ("effect", -75, 75, -75),
            ("skyblock", -100, 150, -400),
        ];
        let ours = PRANKS.map(|prank| (prank.key, prank.cost, prank.weight, prank.luck));
        assert_eq!(ours, table);
    }

    #[test]
    fn luck_decides_what_can_come() {
        assert!(keys(-4, ALL).is_empty());
        assert_eq!(keys(-5, ALL), ["sheep-dye", "sound"]);
        assert_eq!(keys(-299, ALL).len(), 15);
        assert_eq!(keys(-300, ALL).len(), 16);
        assert_eq!(keys(-400, ALL).len(), 17);
    }

    #[test]
    fn the_list_forbids_or_allows() {
        let list = ["bane", "teleport", "nonsense"].map(String::from);
        let listed = Rules { list: &list, ..ALL };
        let without = keys(-1000, listed);
        assert_eq!(without.len(), 15);
        assert!(!without.contains(&"bane") && !without.contains(&"teleport"));
        let only = Rules {
            reversed: true,
            ..listed
        };
        assert_eq!(keys(-1000, only), ["bane", "teleport"]);
        let safe = Rules {
            safe_only: true,
            ..only
        };
        assert_eq!(keys(-1000, safe), ["bane"]);
        let safe = Rules {
            safe_only: true,
            ..ALL
        };
        assert_eq!(keys(-1000, safe).len(), 9);
        assert_eq!(unknown(&list).collect::<Vec<_>>(), ["nonsense"]);
    }

    #[test]
    fn heavier_ones_come_first_more_often() {
        let mut random = random();
        const DRAWS: i32 = 100_000;
        let mut first = [0; PRANKS.len()];
        for _ in 0..DRAWS {
            let order = order(-1000, ALL, &mut random);
            let at = PRANKS.iter().position(|prank| prank == order[0]);
            first[at.unwrap()] += 1;
        }
        for (prank, first) in PRANKS.iter().zip(first) {
            let expected = f64::from(prank.weight) / 1190.0;
            let was = f64::from(first) / f64::from(DRAWS);
            assert!((was - expected).abs() < 0.006, "{}: {was}", prank.key);
        }
    }
}
