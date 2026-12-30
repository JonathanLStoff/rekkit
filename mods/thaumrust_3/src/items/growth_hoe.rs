//! The Hoe of Growth: the 3x3 it tills, and what it grows for how much wear (`ItemElementalHoe`).

use crate::magical_saplings::Sapling;

pub const HOE: &str = "thaumrust_3:hoe_of_growth";

/// The uses of the hoe.
pub const USES: u32 = 1500;

/// The wear of a click that works as bone meal.
pub const BONE_MEAL_WEAR: i32 = 5;

/// The colour of the sparkles on what it tilled or grew.
pub const SPARKLE: i8 = 0;
/// How many, on each block tilled and on a sapling grown.
pub const SPARKLES: i8 = 2;
/// How many, on what it grew as bone meal does.
pub const BONE_MEAL_SPARKLES: i8 = 3;
/// Of growing; tilling has the sound of any hoe.
pub const VOLUME: f32 = 0.75;

/// `roll` is in 0..1.
pub fn pitch(roll: f32) -> f32 {
    0.9 + roll * 0.2
}

/// The places tilled by a click on `middle`, in the original's order.
pub fn tilled([x, y, z]: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    (-1..=1).flat_map(move |xx| (-1..=1).map(move |zz| [x + xx, y, z + zz]))
}

/// The most bone meals that one use stands for.
const MEALS: usize = 64;

/// Whether one use grows that block whole (`Utils#useBonemealAtLoc`: crops, stems, saplings and cocoa). Anything
/// else gets a single bone meal.
pub fn grows_whole(block: &str, in_tag: impl Fn(&str) -> bool) -> bool {
    block == "minecraft:cocoa" || in_tag("minecraft:crops") || in_tag("minecraft:saplings")
}

/// Feeds a plant for one use. `meal` gives one bone meal: `None` if it was refused, else whether the same plant
/// is still there. Returns whether any was taken.
pub fn feed(whole: bool, mut meal: impl FnMut() -> Option<bool>) -> bool {
    let mut fed = false;
    for _ in 0..if whole { MEALS } else { 1 } {
        let Some(same) = meal() else {
            break;
        };
        fed = true;
        if !same {
            break;
        }
    }
    fed
}

/// The wear of growing the sapling, paid also where no tree fits.
pub fn sapling_wear(sapling: Sapling) -> i32 {
    match sapling {
        Sapling::Greatwood => 20,
        Sapling::Silverwood => 150,
    }
}

/// The sapling that block is, if a hoe with this much wear has enough left to grow it.
pub fn grows(block: &str, damage: u32) -> Option<Sapling> {
    let sapling = Sapling::ALL.into_iter().find(|kind| kind.id() == block)?;
    let left = USES.saturating_sub(damage);
    (sapling_wear(sapling).cast_unsigned() <= left).then_some(sapling)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_tills_the_flat_3x3() {
        let places: Vec<_> = tilled([10, 64, -5]).collect();
        assert_eq!(places.len(), 9);
        assert_eq!(places[0], [9, 64, -6]);
        assert_eq!(places[4], [10, 64, -5]);
        assert_eq!(places[8], [11, 64, -4]);
    }

    #[test]
    fn a_sapling_grows_with_the_last_of_its_wear_and_not_one_short() {
        let great = Sapling::Greatwood.id();
        let silver = Sapling::Silverwood.id();
        assert_eq!(grows(great, 1480), Some(Sapling::Greatwood));
        assert_eq!(grows(great, 1481), None);
        assert_eq!(grows(silver, 1350), Some(Sapling::Silverwood));
        assert_eq!(grows(silver, 1351), None);
        assert_eq!(grows("minecraft:oak_sapling", 0), None);
    }

    #[test]
    fn crops_saplings_and_cocoa_grow_whole_and_grass_does_not() {
        assert!(grows_whole("minecraft:wheat", |tag| tag == "minecraft:crops"));
        assert!(grows_whole("minecraft:oak_sapling", |tag| tag == "minecraft:saplings"));
        assert!(grows_whole("minecraft:cocoa", |_| false));
        assert!(!grows_whole("minecraft:grass_block", |tag| tag == "minecraft:dirt"));
    }

    #[test]
    fn one_use_feeds_a_crop_until_it_is_ripe() {
        let mut age = 0;
        let mut grow = |whole| {
            let fed = feed(whole, || {
                (age < 7).then(|| {
                    age += 1;
                    true
                })
            });
            (fed, age)
        };
        assert_eq!(grow(false), (true, 1));
        assert_eq!(grow(true), (true, 7));
        assert_eq!(grow(true), (false, 7));
    }

    #[test]
    fn feeding_ends_with_the_tree_or_after_64_where_none_fits() {
        let mut meals = 0;
        assert!(feed(true, || {
            meals += 1;
            Some(meals < 5)
        }));
        assert_eq!(meals, 5);
        meals = 0;
        assert!(feed(true, || {
            meals += 1;
            Some(true)
        }));
        assert_eq!(meals, 64);
    }

    #[test]
    fn the_pitch_is_around_one() {
        assert!((pitch(0.0) - 0.9).abs() < 1e-6);
        assert!((pitch(1.0) - 1.1).abs() < 1e-6);
    }
}
