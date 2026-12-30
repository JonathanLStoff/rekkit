//! The wizard's offers (`VillageManager#manipulateTradesForVillager`): what each kind asks and gives, and which
//! one he gains next.

const EMERALD: &str = "minecraft:emerald";
const FRAGMENT: &str = "thaumrust_3:knowledge_fragment";
const NUGGET: &str = "thaumrust_3:chicken_nugget";
/// How often a new offer can be used before a refill, as every offer of the original's game.
pub const MAX_USES: i32 = 7;

/// How long after a trade of his last offer he refills them, in ticks, not counting those of an open trade.
pub const REFILL_AFTER: u32 = 40;

/// What an offer wants and what it gives, by item id: two that agree are the same offer, whatever the amounts.
pub type Items = (String, String);

/// Whether these trades make him refill his offers: only one of the last offer of his list does.
pub fn refills(held: &[Items], traded: &[Items]) -> bool {
    held.last().is_some_and(|last| traded.contains(last))
}

/// How many more uses a refill gives an offer with `uses` of `max_uses` used, of a wizard with `offers` of them.
/// `None` when it stays as it is: it can still be used, or it is his only one.
pub fn more_uses(
    offers: usize,
    uses: i32,
    max_uses: i32,
    mut below: impl FnMut(u32) -> u32,
) -> Option<i32> {
    (offers > 1 && uses >= max_uses).then(|| (below(6) + below(6) + 2).cast_signed())
}

/// One line of the original's list.
struct Kind {
    wants: &'static str,
    /// The least and the most of it, each amount as likely.
    asked: [u32; 2],
    /// One of these, each as likely.
    gives: &'static [&'static str],
    given: [u32; 2],
}

const fn kind(
    wants: &'static str,
    asked: [u32; 2],
    gives: &'static [&'static str],
    given: [u32; 2],
) -> Kind {
    Kind {
        wants,
        asked,
        gives,
        given,
    }
}

const SHARDS: &[&str] = &[
    "thaumrust_3:air_shard",
    "thaumrust_3:fire_shard",
    "thaumrust_3:water_shard",
    "thaumrust_3:earth_shard",
    "thaumrust_3:vis_shard",
];

/// In the original's order. The nuggets stand twice, so they are twice as likely.
#[rustfmt::skip]
const KINDS: [Kind; 10] = [
    kind(EMERALD, [1, 1], &[FRAGMENT], [1, 1]),
    kind("thaumrust_3:quicksilver", [4, 6], &[EMERALD], [1, 1]),
    kind(EMERALD, [1, 1], &["thaumrust_3:alumentum"], [1, 1]),
    kind("thaumrust_3:amber", [4, 6], &[EMERALD], [1, 1]),
    kind(EMERALD, [1, 1], &["thaumrust_3:nitor"], [1, 1]),
    kind(NUGGET, [24, 31], &[EMERALD], [1, 1]),
    kind("minecraft:bookshelf", [2, 3], &[FRAGMENT], [1, 1]),
    kind(NUGGET, [24, 31], &[EMERALD], [1, 1]),
    kind(EMERALD, [1, 1], SHARDS, [2, 3]),
    kind("thaumrust_3:wand_of_the_adept", [1, 1], &[FRAGMENT], [2, 3]),
];

/// An offer with its amounts settled: item and count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offer {
    pub wants: (&'static str, u32),
    pub gives: (&'static str, u32),
}

/// Every item of the offers. Some come more than once.
pub fn items() -> impl Iterator<Item = &'static str> {
    KINDS
        .iter()
        .flat_map(|kind| kind.gives.iter().copied().chain([kind.wants]))
}

/// The next offer of a wizard who holds `held` (what each wants and gives), of a kind he does not hold; shards of
/// any element are one kind. `below` draws a number from 0 up to its argument. `None` when he holds every kind.
pub fn next_offer(held: &[Items], mut below: impl FnMut(u32) -> u32) -> Option<Offer> {
    let has = |kind: &Kind| {
        held.iter()
            .any(|(wants, gives)| wants == kind.wants && kind.gives.contains(&gives.as_str()))
    };
    let open: Vec<&Kind> = KINDS.iter().filter(|kind| !has(kind)).collect();
    if open.is_empty() {
        return None;
    }
    let kind = open[below(open.len() as u32) as usize];
    let mut amount = |[least, most]: [u32; 2]| least + below(most - least + 1);
    let wants = (kind.wants, amount(kind.asked));
    let count = amount(kind.given);
    let item = kind.gives[below(kind.gives.len() as u32) as usize];
    Some(Offer {
        wants,
        gives: (item, count),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rekkit_core::util::XorShift64;
    use std::collections::HashMap;

    fn first_offers(count: usize) -> Vec<Offer> {
        let mut rng = XorShift64::new(11);
        let mut draw = |bound: u32| rng.below(u64::from(bound)) as u32;
        (0..count)
            .map(|_| next_offer(&[], &mut draw).unwrap())
            .collect()
    }

    #[test]
    fn nuggets_are_twice_as_likely_as_any_other_kind() {
        let offers = first_offers(50_000);
        let mut kinds: HashMap<_, i32> = HashMap::new();
        for offer in &offers {
            let shard = SHARDS.contains(&offer.gives.0);
            let gives = if shard { SHARDS[0] } else { offer.gives.0 };
            *kinds.entry((offer.wants.0, gives)).or_default() += 1;
        }
        assert_eq!(kinds.len(), 9);
        for ((wants, gives), count) in kinds {
            let expected = if wants == NUGGET { 10_000 } else { 5_000 };
            assert!((count - expected).abs() < 500, "{wants} {gives}: {count}");
        }
    }

    #[test]
    fn shards_are_two_or_three_of_each_element() {
        let mut seen: HashMap<_, i32> = HashMap::new();
        for offer in first_offers(50_000) {
            if SHARDS.contains(&offer.gives.0) {
                assert_eq!(offer.wants, (EMERALD, 1));
                *seen.entry(offer.gives).or_default() += 1;
            }
        }
        assert_eq!(seen.len(), 10);
        for ((item, count), times) in seen {
            assert!((2..=3).contains(&count), "{count} {item}");
            assert!((times - 500).abs() < 150, "{count} {item}: {times}");
        }
    }

    #[test]
    fn every_amount_of_the_original_comes_and_no_other() {
        let mut asked: HashMap<_, Vec<u32>> = HashMap::new();
        let mut fragments = Vec::new();
        for offer in first_offers(50_000) {
            asked.entry(offer.wants.0).or_default().push(offer.wants.1);
            if offer.wants.0 == "thaumrust_3:wand_of_the_adept" {
                fragments.push(offer.gives.1);
            }
        }
        for (item, amounts) in [
            (EMERALD, 1..=1),
            ("thaumrust_3:quicksilver", 4..=6),
            ("thaumrust_3:amber", 4..=6),
            (NUGGET, 24..=31),
            ("minecraft:bookshelf", 2..=3),
            ("thaumrust_3:wand_of_the_adept", 1..=1),
        ] {
            let mut found = asked.remove(item).unwrap();
            found.sort_unstable();
            found.dedup();
            assert_eq!(found, amounts.collect::<Vec<_>>(), "{item}");
        }
        assert!(asked.is_empty());
        assert!(fragments.contains(&2) && fragments.contains(&3));
        assert!(fragments.iter().all(|count| (2..=3).contains(count)));
    }

    #[test]
    fn only_a_trade_of_the_last_offer_refills() {
        let offer = |wants: &str, gives: &str| (wants.to_owned(), gives.to_owned());
        let held = [offer(NUGGET, EMERALD), offer(EMERALD, FRAGMENT)];
        assert!(refills(&held, &held[1..]));
        assert!(refills(&held, &held));
        assert!(!refills(&held, &held[..1]));
        assert!(!refills(&held, &[]));
        assert!(!refills(&[], &held));
    }

    #[test]
    fn a_refill_gives_a_used_up_offer_two_to_twelve_more_uses() {
        let mut rng = XorShift64::new(3);
        let mut draw = |bound: u32| rng.below(u64::from(bound)) as u32;
        let mut seen: Vec<i32> = (0..5_000)
            .map(|_| more_uses(2, 7, MAX_USES, &mut draw).unwrap())
            .collect();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen, (2..=12).collect::<Vec<_>>());
        assert_eq!(more_uses(2, 6, MAX_USES, &mut draw), None);
        assert_eq!(more_uses(1, 7, MAX_USES, &mut draw), None);
    }

    /// Uses up the last offer again and again, as a player would.
    #[test]
    fn trading_the_last_offer_brings_every_kind_and_every_used_up_offer_back() {
        let mut rng = XorShift64::new(8);
        let mut draw = |bound: u32| rng.below(u64::from(bound)) as u32;
        let mut held: Vec<Items> = Vec::new();
        let mut left: Vec<(i32, i32)> = Vec::new();
        for _ in 0..10 {
            if let Some(offer) = next_offer(&held, &mut draw) {
                held.push((offer.wants.0.into(), offer.gives.0.into()));
                left.push((0, MAX_USES));
            }
            let last = left.last_mut().unwrap();
            last.0 = last.1;
            assert!(refills(&held, &held[held.len() - 1..]));
            let offers = left.len();
            for (uses, max_uses) in &mut left {
                *max_uses += more_uses(offers, *uses, *max_uses, &mut draw).unwrap_or(0);
            }
            assert!(offers == 1 || left.iter().all(|(uses, max_uses)| uses < max_uses));
        }
        assert_eq!(held.len(), 9);
    }

    #[test]
    fn a_wizard_gains_nine_kinds_and_none_twice() {
        let mut rng = XorShift64::new(5);
        for _ in 0..200 {
            let mut held: Vec<(String, String)> = Vec::new();
            while let Some(offer) = next_offer(&held, |bound| rng.below(u64::from(bound)) as u32) {
                held.push((offer.wants.0.into(), offer.gives.0.into()));
                assert!(held.len() <= 9, "{held:?}");
            }
            assert_eq!(held.len(), 9);
            let shards = held
                .iter()
                .filter(|(_, gives)| SHARDS.contains(&gives.as_str()));
            assert_eq!(shards.count(), 1);
        }
    }
}
