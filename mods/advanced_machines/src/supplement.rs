//! `TileEntityRotaryMacerator#getSpecialResultFor`: what the item in slot 8 makes of a result.

/// A macerator result changed by a supplement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Special {
    pub item: &'static str,
    pub count: u32,
    /// How many outputs one supplement is good for.
    pub operations: i32,
}

/// `count` of `made` beside `supplement`; `gives_tin` tells whether that macerates to tin dust.
pub fn special(made: &str, count: u32, supplement: &str, gives_tin: bool) -> Option<Special> {
    let (item, count, operations) = match (made, supplement) {
        ("inrustrialcraft_2:iron_dust", "minecraft:coal" | "minecraft:charcoal") => {
            ("advanced_machines:refined_iron_dust", count, 128)
        }
        ("inrustrialcraft_2:copper_dust", _) if gives_tin => {
            ("inrustrialcraft_2:bronze_dust", count, 4)
        }
        ("inrustrialcraft_2:coal_dust", "inrustrialcraft_2:water_cell") => {
            ("inrustrialcraft_2:hydrated_coal_dust", 1, 8)
        }
        _ => return None,
    };
    Some(Special {
        item,
        count,
        operations,
    })
}
