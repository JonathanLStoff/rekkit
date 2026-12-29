//! What the ores drop when mined.
//!
//! The loot tables give the five vanilla materials. An ore whose material is another mod's has a
//! table that drops the ore block, and `block_drops` swaps the item in when that mod is here.

use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use mod_api::*;
use rekkit_hooks::game::{known_key, remember};

/// An ore with a drop item (`Ores`: its drop item, drop count and experience).
struct Ore {
    name: &'static str,
    /// The items it may drop, first choice first. Empty when no ported mod has one.
    items: &'static [&'static str],
    drop_count: i32,
    exp: i32,
}

const fn ore(name: &'static str, items: &'static [&'static str], drop_count: i32, exp: i32) -> Ore {
    Ore {
        name,
        items,
        drop_count,
        exp,
    }
}

const ORES: [Ore; 16] = [
    ore("coal", &["minecraft:coal"], 2, 1),
    ore("diamond", &["minecraft:diamond"], 2, 3),
    ore("lapis", &["minecraft:lapis_lazuli"], 16, 2),
    ore("redstone", &["minecraft:redstone"], 6, 2),
    ore("emerald", &["minecraft:emerald"], 2, 3),
    ore("uranium", &["inrustrialcraft_2:refined_uranium"], 1, 0),
    ore("nikolite", &["rustpower_2:nikolite"], 7, 2),
    ore("ruby", &["rustpower_2:ruby"], 2, 3),
    ore("peridot", &["rustpower_2:green_sapphire"], 2, 3),
    ore("sapphire", &["rustpower_2:sapphire"], 2, 3),
    ore("iridium", &[], 1, 0),
    ore(
        "sulfur",
        &["railcraft:sulfur", "thermal_expansion:sulfur_dust"],
        8,
        1,
    ),
    ore("amber", &[], 2, 2),
    ore("salt", &[], 4, 1),
    ore(
        "saltpeter",
        &["railcraft:saltpeter", "thermal_expansion:niter_dust"],
        3,
        1,
    ),
    ore("magnesium", &[], 1, 0),
];

impl Ore {
    fn block(&self) -> String {
        format!("{}:nether_{}_ore", nether::MOD_ID, self.name)
    }

    /// The first of its items whose mod is loaded (`Ores#setDropItem`).
    fn item(&self, loaded: impl Fn(&str) -> bool) -> Option<&'static str> {
        self.items.iter().copied().find(|id| loaded(namespace(id)))
    }

    /// Whether the loot table already drops the item.
    fn in_loot_table(&self) -> bool {
        self.items.iter().any(|id| namespace(id) == "minecraft")
    }
}

fn namespace(id: &str) -> &str {
    id.split_once(':').map_or("minecraft", |(mod_id, _)| mod_id)
}

/// `BlockNetherOres#quantityDropped`. `next(n)` draws 0 to n - 1.
fn quantity(drop_count: i32, fortune: i32, mut next: impl FnMut(i32) -> i32) -> i32 {
    if drop_count <= 1 {
        return 1;
    }
    let rolls = if fortune > 0 {
        next(fortune + 1) + 1
    } else {
        1
    };
    next(drop_count * rolls) + rolls
}

/// `BlockNetherOres#getExpDrop`, for an ore whose drop is an item. `next(n)` draws 0 to n - 1.
fn experience(drop_count: i32, exp: i32, mut next: impl FnMut(i32) -> i32) -> i32 {
    if drop_count <= 1 {
        return 0;
    }
    // From `exp` to twice it and one more, both included.
    let base = next(exp + 2) + exp;
    base + if exp > 1 { next(exp) } else { 0 }
}

/// The ores' own random: both hooks get a level they can only read, without its random.
static RANDOM: Mutex<Option<LegacyRandom>> = Mutex::new(None);

fn with_random<T>(draw: impl FnOnce(&mut dyn FnMut(i32) -> i32) -> T) -> T {
    let mut random = RANDOM
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let random = random.get_or_insert_with(|| {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        LegacyRandom::new(now.map_or(0, |time| time.as_nanos() as i64))
    });
    draw(&mut |bound| random.next_int_bound(bound).unwrap_or(0))
}

/// The experience of an ore whose drop is an item. The engine gives none with Silk Touch.
struct Experience {
    drop_count: i32,
    exp: i32,
}

#[mod_api::horizon_part]
impl BlockPart for Experience {
    fn exp_drop(&self, _level: &dyn LevelHost, _event: &mut ExpDropEvent<'_>) -> Option<i32> {
        Some(with_random(|next| {
            experience(self.drop_count, self.exp, next)
        }))
    }
}

pub fn register(r: &mut dyn Registrar, ctx: &RegistrationContext) {
    for ore in &ORES {
        // A key asked for an item no mod has would refuse this whole mod, so ask by loaded mod.
        let Some(item) = ore.item(|id| id == "minecraft" || ctx.mods().get(id).is_some()) else {
            continue;
        };
        let block = ore.block();
        if !ore.in_loot_table() {
            remember(item, r.item_key(item));
            remember(&block, r.item_key(&block));
        }
        if ore.drop_count > 1 {
            let key = r.block_key(&block);
            r.block_part(
                key,
                Experience {
                    drop_count: ore.drop_count,
                    exp: ore.exp,
                },
            );
        }
    }
}

/// Swaps the ore block for its item (`BlockNetherOres#getDrops`).
///
/// An explosion comes here with no tool and without its power. The loot table has already kept
/// the ore with a chance of 1 / power, so its items survive or go together, where the original
/// rolled for each.
pub fn block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
    let Some(ore) = level
        .state_block(event.state)
        .and_then(|id| id.strip_prefix("rusty_nether_ores:nether_"))
        .and_then(|id| id.strip_suffix("_ore"))
        .and_then(|name| ORES.iter().find(|ore| ore.name == name))
    else {
        return Flow::Continue;
    };
    if ore.in_loot_table() {
        return Flow::Continue;
    }
    // Only items whose mod is loaded were remembered.
    let item = ore.items.iter().find_map(|id| known_key(id));
    let (Some(item), Some(block)) = (item, known_key(&ore.block())) else {
        return Flow::Continue;
    };
    let enchantments = event.tool.map(ItemStack::enchantments).unwrap_or_default();
    let enchanted = |id: &str| {
        enchantments
            .iter()
            .find(|(name, _)| name == id)
            .map_or(0, |(_, level)| *level as i32)
    };
    if enchanted("minecraft:silk_touch") > 0 {
        return Flow::Continue;
    }
    let fortune = enchanted("minecraft:fortune");
    for drop in event.drops.iter_mut() {
        if drop.stack.item() != block {
            continue;
        }
        let count = with_random(|next| quantity(ore.drop_count, fortune, next));
        if let Some(stack) = ItemStack::new(item, count as u32) {
            drop.stack = stack;
        }
    }
    Flow::Continue
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str) -> &'static Ore {
        ORES.iter().find(|ore| ore.name == name).unwrap()
    }

    /// Every result `roll` can give: it is run again for each value of each draw.
    fn outcomes(roll: impl Fn(&mut dyn FnMut(i32) -> i32) -> i32) -> Vec<i32> {
        let mut found = Vec::new();
        let mut pending = vec![Vec::new()];
        while let Some(script) = pending.pop() {
            let mut at = 0;
            let mut open = None;
            let result = roll(&mut |bound| {
                let drawn = script.get(at).copied();
                at += 1;
                drawn.unwrap_or_else(|| {
                    open.get_or_insert(bound);
                    0
                })
            });
            match open {
                Some(bound) => pending.extend((0..bound).map(|value| {
                    let mut next: Vec<i32> = script.clone();
                    next.push(value);
                    next
                })),
                None => found.push(result),
            }
        }
        found.sort_unstable();
        found.dedup();
        found
    }

    #[test]
    fn counts_match_the_original() {
        for ore in &ORES {
            for fortune in 0..=3 {
                let counts = outcomes(|next| quantity(ore.drop_count, fortune, next));
                let most = match ore.drop_count {
                    1 => 1,
                    d => (fortune + 1) * d + fortune,
                };
                let all: Vec<i32> = (1..=most).collect();
                assert_eq!(counts, all, "{} with Fortune {fortune}", ore.name);
            }
        }
    }

    #[test]
    fn known_counts() {
        let most = |name: &str, fortune| {
            let counts = outcomes(|next| quantity(named(name).drop_count, fortune, next));
            *counts.last().unwrap()
        };
        assert_eq!([most("coal", 0), most("coal", 3)], [2, 11]);
        assert_eq!([most("lapis", 0), most("lapis", 3)], [16, 67]);
        assert_eq!([most("redstone", 0), most("redstone", 3)], [6, 27]);
        assert_eq!([most("sulfur", 0), most("sulfur", 3)], [8, 35]);
        assert_eq!([most("uranium", 0), most("uranium", 3)], [1, 1]);
    }

    #[test]
    fn experience_matches_the_original() {
        for ore in &ORES {
            let points = outcomes(|next| experience(ore.drop_count, ore.exp, next));
            let range = match (ore.drop_count, ore.exp) {
                (1, _) => 0..=0,
                (_, 1) => 1..=3,
                (_, 2) => 2..=6,
                (_, 3) => 3..=9,
                other => panic!("{}: {other:?}", ore.name),
            };
            assert_eq!(points, range.collect::<Vec<_>>(), "{}", ore.name);
        }
    }

    #[test]
    fn the_first_loaded_mod_gives_the_item() {
        let with = |name: &str, mods: &[&str]| named(name).item(|id| mods.contains(&id));
        let both = ["thermal_expansion", "railcraft"];
        assert_eq!(with("saltpeter", &both), Some("railcraft:saltpeter"));
        assert_eq!(
            with("saltpeter", &["thermal_expansion"]),
            Some("thermal_expansion:niter_dust")
        );
        assert_eq!(with("sulfur", &both), Some("railcraft:sulfur"));
        assert_eq!(with("sulfur", &["rustpower_2"]), None);
        assert_eq!(with("ruby", &["rustpower_2"]), Some("rustpower_2:ruby"));
    }

    #[test]
    fn without_another_mod_only_vanilla_materials_have_an_item() {
        for ore in &ORES {
            let item = ore.item(|id| id == "minecraft");
            assert_eq!(item.is_some(), ore.in_loot_table(), "{}", ore.name);
        }
        for name in ["iridium", "magnesium", "amber", "salt"] {
            assert_eq!(named(name).item(|_| true), None, "{name}");
        }
    }

    #[test]
    fn the_random_stays_in_bounds() {
        for _ in 0..1000 {
            assert!((1..=11).contains(&with_random(|next| quantity(2, 3, next))));
            assert!((3..=9).contains(&with_random(|next| experience(2, 3, next))));
        }
    }
}
