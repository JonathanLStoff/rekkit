//! The soul shard: the mob it holds, its souls and its tier.

/// A full shard's souls, and the item's `max_damage`.
pub const MAX_SOULS: u32 = 1024;
/// What a shard gains from absorbing a spawner.
pub const SPAWNER_SOULS: u32 = 200;
/// The inventory slots a kill searches: the hotbar and the first slot above it.
pub const SEARCHED_SLOTS: usize = 10;
/// From this tier a shard fills a cage in every dimension.
pub const ANYWHERE_TIER: u32 = 4;

const SKELETON: &str = "minecraft:skeleton";
const WITHER_SKELETON: &str = "minecraft:wither_skeleton";
const ZOMBIE: &str = "minecraft:zombie";
const ZOMBIE_VILLAGER: &str = "minecraft:zombie_villager";

/// The mob a shard holds. The wither skeleton and the zombie villager are their base mob with
/// the `special` flag.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Soul {
    /// The entity type with its namespace.
    pub mob: String,
    pub special: bool,
}

impl Soul {
    /// The soul a killed mob of type `kind` gives.
    pub fn of_kill(kind: &str) -> Self {
        let (mob, special) = match kind {
            WITHER_SKELETON => (SKELETON, true),
            ZOMBIE_VILLAGER => (ZOMBIE, true),
            other => (other, false),
        };
        Self {
            mob: mob.to_owned(),
            special,
        }
    }

    /// The entity type this soul came from. The flag means nothing on a mob without a special form.
    pub fn kind(&self) -> &str {
        match (self.mob.as_str(), self.special) {
            (SKELETON, true) => WITHER_SKELETON,
            (ZOMBIE, true) => ZOMBIE_VILLAGER,
            (mob, _) => mob,
        }
    }
}

/// The souls in a shard with this damage value.
pub fn souls(damage: i32) -> u32 {
    MAX_SOULS - (damage.max(0) as u32).min(MAX_SOULS)
}

/// The damage value of a shard with this many souls.
pub fn damage(souls: u32) -> i32 {
    (MAX_SOULS - souls.min(MAX_SOULS)) as i32
}

/// `floor(log2(souls)) - 5`, at least 0.
pub fn tier(souls: u32) -> u32 {
    souls.checked_ilog2().unwrap_or(0).saturating_sub(5)
}

/// The damage value after `gained` more souls; a full shard stays full.
pub fn add(damage_now: i32, gained: u32) -> i32 {
    damage(souls(damage_now).saturating_add(gained))
}

/// Where a mob's shard may fill a cage below [`ANYWHERE_TIER`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Home {
    Nether,
    End,
    /// Every dimension but the Nether and the End.
    Elsewhere,
    /// The mob is on no list.
    None,
}

/// Whether a shard of this tier may fill a cage in `dimension` (its id, `minecraft:the_nether`).
pub fn may_fill(tier: u32, home: Home, dimension: &str) -> bool {
    if tier == 0 {
        return false;
    }
    if tier >= ANYWHERE_TIER {
        return true;
    }
    let here = match dimension {
        "minecraft:the_nether" => Home::Nether,
        "minecraft:the_end" => Home::End,
        _ => Home::Elsewhere,
    };
    home == here
}

/// What an inventory slot holds, as far as a kill cares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Slot {
    /// Nothing, or an item that is no shard.
    Other,
    /// Blank soul shards.
    Blank,
    /// A soul shard, `None` while it is untyped.
    Shard(Option<Soul>),
}

/// How the picked slot takes the kill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    /// One blank shard is used up for a new soul shard.
    Blank,
    /// The shard takes the mob's type and the souls.
    Untyped,
    /// The shard gains the souls.
    Same,
}

/// The first of slots 0 to 9 that takes a kill of `soul`. A full shard takes it too.
pub fn pick(slots: &[Slot], soul: &Soul) -> Option<(usize, Pick)> {
    slots
        .iter()
        .take(SEARCHED_SLOTS)
        .enumerate()
        .find_map(|(index, slot)| {
            let pick = match slot {
                Slot::Blank => Pick::Blank,
                Slot::Shard(None) => Pick::Untyped,
                Slot::Shard(Some(held)) if held == soul => Pick::Same,
                Slot::Shard(Some(_)) | Slot::Other => return None,
            };
            Some((index, pick))
        })
}

/// Whether a shard of `soul` absorbs a spawner of `spawner_kind`. The original compares the base
/// mob only, so a wither skeleton shard absorbs a skeleton spawner.
pub fn absorbs(soul: &Soul, spawner_kind: &str) -> bool {
    !spawner_kind.is_empty() && soul.mob == spawner_kind
}

/// The tooltip's lines: the mob if typed, the tier, and the souls if there are any.
pub fn tooltip(soul: Option<&Soul>, souls: u32) -> Vec<String> {
    let mut lines = Vec::with_capacity(3);
    if let Some(soul) = soul {
        lines.push(mob_name(soul.kind()));
    }
    lines.push(format!("Tier: {}", tier(souls)));
    if souls > 0 {
        lines.push(format!("Killed: {souls}"));
    }
    lines
}

/// The English name of an entity type, from its id: `minecraft:cave_spider` is "Cave Spider".
fn mob_name(kind: &str) -> String {
    let path = kind.split_once(':').map_or(kind, |(_, path)| path);
    path.split('_')
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut letters = word.chars();
            letters.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(letters).collect()
            })
        })
        .collect::<Vec<String>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";
    const END: &str = "minecraft:the_end";

    fn held(kind: &str) -> Slot {
        Slot::Shard(Some(Soul::of_kill(kind)))
    }

    #[test]
    fn special_forms_are_their_base_with_the_flag() {
        for (kind, mob, special) in [
            (WITHER_SKELETON, SKELETON, true),
            (ZOMBIE_VILLAGER, ZOMBIE, true),
            (SKELETON, SKELETON, false),
            (ZOMBIE, ZOMBIE, false),
            ("minecraft:pig", "minecraft:pig", false),
        ] {
            let soul = Soul::of_kill(kind);
            assert_eq!((soul.mob.as_str(), soul.special), (mob, special));
            assert_eq!(soul.kind(), kind);
        }
    }

    #[test]
    fn souls_are_1024_minus_the_damage() {
        for (d, s) in [(0, 1024), (1, 1023), (768, 256), (1024, 0)] {
            assert_eq!(souls(d), s);
            assert_eq!(damage(s), d);
        }
        assert_eq!(souls(-1), 1024);
        assert_eq!(souls(2000), 0);
        assert_eq!(damage(2000), 0);
    }

    #[test]
    fn each_tier_begins_at_its_first_soul() {
        assert_eq!(tier(0), 0);
        assert_eq!(tier(1), 0);
        for (first, begins) in [(64, 1), (128, 2), (256, 3), (512, 4), (1024, 5)] {
            assert_eq!(tier(first), begins, "{first} souls");
            assert_eq!(tier(first - 1), begins - 1, "{} souls", first - 1);
        }
    }

    #[test]
    fn a_shard_never_passes_1024_souls() {
        assert_eq!(add(1024, 1), 1023);
        assert_eq!(add(1000, 1), 999);
        assert_eq!(add(1, 1), 0);
        assert_eq!(add(0, 1), 0);
        assert_eq!(add(2, 6), 0);
        assert_eq!(add(200, SPAWNER_SOULS), 0);
        assert_eq!(add(199, SPAWNER_SOULS), 0);
        assert_eq!(add(201, SPAWNER_SOULS), 1);
        assert_eq!(add(500, u32::MAX), 0);
    }

    #[test]
    fn below_tier_4_a_shard_fills_a_cage_at_home_only() {
        for (home, at_home) in [
            (Home::Nether, [false, true, false, false]),
            (Home::End, [false, false, true, false]),
            (Home::Elsewhere, [true, false, false, true]),
            (Home::None, [false; 4]),
        ] {
            for (dimension, allowed) in [OVERWORLD, NETHER, END, "other:place"].iter().zip(at_home)
            {
                assert!(!may_fill(0, home, dimension));
                for low in 1..=3 {
                    assert_eq!(
                        may_fill(low, home, dimension),
                        allowed,
                        "tier {low}, {home:?} in {dimension}"
                    );
                }
                assert!(may_fill(4, home, dimension));
                assert!(may_fill(5, home, dimension));
            }
        }
    }

    #[test]
    fn a_blank_shard_goes_before_a_later_fitting_one() {
        let pig = Soul::of_kill("minecraft:pig");
        let slots = [Slot::Blank, held("minecraft:pig")];
        assert_eq!(pick(&slots, &pig), Some((0, Pick::Blank)));
        let slots = [held("minecraft:pig"), Slot::Blank];
        assert_eq!(pick(&slots, &pig), Some((0, Pick::Same)));
    }

    #[test]
    fn the_first_fitting_shard_is_picked_and_others_passed_over() {
        let slots = [
            Slot::Other,
            held("minecraft:cow"),
            held("minecraft:pig"),
            Slot::Shard(None),
            held("minecraft:pig"),
        ];
        assert_eq!(
            pick(&slots, &Soul::of_kill("minecraft:pig")),
            Some((2, Pick::Same))
        );
        assert_eq!(
            pick(&slots, &Soul::of_kill("minecraft:sheep")),
            Some((3, Pick::Untyped))
        );
    }

    #[test]
    fn a_full_shard_takes_the_kill_and_gains_nothing() {
        // The search does not see the souls: the full shard in slot 0 is picked, and stays full.
        let slots = [held("minecraft:pig"), held("minecraft:pig")];
        assert_eq!(
            pick(&slots, &Soul::of_kill("minecraft:pig")),
            Some((0, Pick::Same))
        );
        assert_eq!(souls(add(damage(MAX_SOULS), 1)), MAX_SOULS);
    }

    #[test]
    fn the_flag_must_match() {
        for (plain, special) in [(SKELETON, WITHER_SKELETON), (ZOMBIE, ZOMBIE_VILLAGER)] {
            assert_eq!(pick(&[held(plain)], &Soul::of_kill(special)), None);
            assert_eq!(pick(&[held(special)], &Soul::of_kill(plain)), None);
            assert_eq!(
                pick(&[held(plain), held(special)], &Soul::of_kill(special)),
                Some((1, Pick::Same))
            );
        }
    }

    #[test]
    fn slot_9_counts_and_slot_10_does_not() {
        let pig = Soul::of_kill("minecraft:pig");
        let mut slots = vec![Slot::Other; 36];
        slots[10] = held("minecraft:pig");
        assert_eq!(pick(&slots, &pig), None);
        slots[9] = held("minecraft:pig");
        assert_eq!(pick(&slots, &pig), Some((9, Pick::Same)));
        assert_eq!(pick(&[], &pig), None);
    }

    #[test]
    fn a_shard_absorbs_a_spawner_of_its_base_mob() {
        assert!(absorbs(&Soul::of_kill("minecraft:pig"), "minecraft:pig"));
        assert!(!absorbs(&Soul::of_kill("minecraft:pig"), ZOMBIE));
        assert!(!absorbs(&Soul::of_kill("minecraft:pig"), ""));
        assert!(absorbs(&Soul::of_kill(WITHER_SKELETON), SKELETON));
        assert!(absorbs(&Soul::of_kill(ZOMBIE_VILLAGER), ZOMBIE));
        assert!(!absorbs(&Soul::of_kill(WITHER_SKELETON), ZOMBIE));
    }

    #[test]
    fn the_tooltip_names_the_mob_the_tier_and_the_souls() {
        assert_eq!(tooltip(None, 0), ["Tier: 0"]);
        assert_eq!(tooltip(None, 1024), ["Tier: 5", "Killed: 1024"]);
        for (kind, name) in [
            (WITHER_SKELETON, "Wither Skeleton"),
            (ZOMBIE_VILLAGER, "Zombie Villager"),
            (SKELETON, "Skeleton"),
            ("minecraft:cave_spider", "Cave Spider"),
        ] {
            assert_eq!(
                tooltip(Some(&Soul::of_kill(kind)), 256),
                [name, "Tier: 3", "Killed: 256"]
            );
        }
    }
}
