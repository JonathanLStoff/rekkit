use crate::tools::Tool;

pub const GEAR: &[&str] = &[
    "travel_glove",
    "travel_wings",
    "travel_boots",
    "travel_chestplate",
    "travel_helmet",
];

pub const POTION: &str = "minecraft:potion";

pub const LAPIS_MAX: u32 = 450;
pub const LAPIS_ROLL: u32 = 50;

pub fn lapis_next(level: u32, roll: u32) -> u32 {
    if roll == 0 {
        (level + 1).min(LAPIS_MAX)
    } else {
        level
    }
}

pub fn lapis_reached(counter: u32) -> Option<(u8, u32)> {
    match counter {
        450.. => Some((3, 1)),
        350..=449 => Some((3, 1300 - counter)),
        125..=349 => Some((2, 775 - counter)),
        10..=124 => Some((1, 275 - counter)),
        _ => None,
    }
}

pub struct Modifier {
    pub id: &'static str,
    pub items: &'static [(&'static str, u32)],
    pub limit: u32,
    pub once: bool,
    pub gear: &'static [&'static str],
}

pub struct Set {
    pub id: &'static str,
    pub needs: &'static [&'static str],
    pub limit: u32,
    pub once: bool,
    pub gear: &'static [&'static str],
}

pub const SETS: &[Set] = &[
    Set {
        id: "perfect_dodge",
        needs: &[
            "minecraft:ender_eye",
            "minecraft:ender_pearl",
            "minecraft:sugar",
        ],
        limit: 10,
        once: false,
        gear: &["travel_chestplate"],
    },
    Set {
        id: "feather_fall",
        needs: &[
            "minecraft:feather",
            "minecraft:feather",
            "minecraft:feather",
            "minecraft:feather",
            "minecraft:feather",
            "minecraft:feather",
        ],
        limit: 1,
        once: true,
        gear: &["travel_wings"],
    },
    Set {
        id: "stealth",
        needs: &[
            "minecraft:fermented_spider_eye",
            "minecraft:ender_eye",
            "minecraft:potion#minecraft:invisibility",
            "minecraft:gold_nugget",
        ],
        limit: 1,
        once: true,
        gear: &["travel_chestplate"],
    },
    Set {
        id: "night_vision",
        needs: &[
            "minecraft:golden_carrot",
            "minecraft:potion#minecraft:night_vision",
            "minecraft:gold_nugget",
        ],
        limit: 1,
        once: true,
        gear: &["travel_helmet"],
    },
];

pub const MODIFIERS: &[Modifier] = &[
    Modifier {
        id: "luck",
        items: &[("minecraft:lapis_lazuli", 1), ("minecraft:lapis_block", 9)],
        limit: 450,
        once: false,
        gear: &[],
    },
    Modifier {
        id: "sharpness",
        items: &[("minecraft:quartz", 1), ("minecraft:quartz_block", 4)],
        limit: 72,
        once: false,
        gear: &[],
    },
    Modifier {
        id: "redstone",
        items: &[("minecraft:redstone", 1), ("minecraft:redstone_block", 9)],
        limit: 50,
        once: false,
        gear: &[],
    },
    Modifier {
        id: "diamond",
        items: &[("minecraft:diamond", 1)],
        limit: 1,
        once: true,
        gear: &[],
    },
    Modifier {
        id: "emerald",
        items: &[("minecraft:emerald", 1)],
        limit: 1,
        once: true,
        gear: &[],
    },
    Modifier {
        id: "moss",
        items: &[("tconstruct:mossball", 3)],
        limit: 3,
        once: false,
        gear: &[],
    },
    Modifier {
        id: "blaze",
        items: &[("minecraft:blaze_powder", 1)],
        limit: 25,
        once: false,
        gear: &[],
    },
    Modifier {
        id: "lava",
        items: &[("tconstruct:lava_crystal", 1)],
        limit: 1,
        once: true,
        gear: &[],
    },
    Modifier {
        id: "necrotic",
        items: &[("tconstruct:necrotic_bone", 1)],
        limit: 1,
        once: false,
        gear: &[],
    },
    Modifier {
        id: "piston",
        items: &[("minecraft:piston", 1)],
        limit: 10,
        once: false,
        gear: &[],
    },
    Modifier {
        id: "smite",
        items: &[("tconstruct:holy_soil", 1)],
        limit: 36,
        once: false,
        gear: &[],
    },
    Modifier {
        id: "anti_spider",
        items: &[("minecraft:spider_eye", 1)],
        limit: 4,
        once: false,
        gear: &[],
    },
    Modifier {
        id: "beheading",
        items: &[
            ("minecraft:skeleton_skull", 1),
            ("minecraft:zombie_head", 1),
        ],
        limit: 13,
        once: false,
        gear: &[],
    },
    Modifier {
        id: "butter_touch",
        items: &[("tconstruct:silky_jewel", 1)],
        limit: 1,
        once: true,
        gear: &[],
    },
    Modifier {
        id: "feather_fall",
        items: &[
            ("tconstruct:slime_crystal", 1),
            ("tconstruct:blue_slime_crystal", 1),
            ("minecraft:ender_pearl", 1),
        ],
        limit: 1,
        once: true,
        gear: &["travel_wings"],
    },
    Modifier {
        id: "slimy_soles",
        items: &[("tconstruct:slime_pad", 1)],
        limit: 3,
        once: false,
        gear: &["travel_boots"],
    },
    Modifier {
        id: "mining_speed",
        items: &[("minecraft:redstone", 1), ("minecraft:redstone_block", 9)],
        limit: 1,
        once: true,
        gear: &["travel_glove"],
    },
    Modifier {
        id: "double_jump",
        items: &[
            ("minecraft:ghast_tear", 1),
            ("tconstruct:slime_crystal", 1),
            ("tconstruct:blue_slime_crystal", 1),
            ("minecraft:piston", 1),
        ],
        limit: 6,
        once: false,
        gear: &["travel_wings", "travel_boots"],
    },
    Modifier {
        id: "water_walk",
        items: &[("minecraft:lily_pad", 1)],
        limit: 2,
        once: true,
        gear: &["travel_boots"],
    },
    Modifier {
        id: "lead_boots",
        items: &[("minecraft:iron_block", 1)],
        limit: 1,
        once: true,
        gear: &["travel_boots"],
    },
];

pub const CREATIVE: &str = "tconstruct:creative_modifier";
pub const TARGET_KEY: &str = "tconstruct_target";

pub fn ids() -> impl Iterator<Item = &'static str> {
    let singles = MODIFIERS.iter().flat_map(|modifier| modifier.items);
    let sets = SETS.iter().flat_map(|set| set.needs);
    singles
        .map(|(id, _)| *id)
        .chain(sets.copied())
        .chain([CREATIVE, POTION])
        .filter(|id| !id.contains('#'))
}

pub fn known(item: &str) -> bool {
    item == CREATIVE
        || MODIFIERS
            .iter()
            .any(|modifier| modifier.items.iter().any(|(id, _)| *id == item))
        || item == POTION
        || SETS.iter().any(|set| set.needs.contains(&item))
}

pub fn apply_creative(tool: &mut Tool, target: &str, count: u32) -> u32 {
    if !target.is_empty() && target != tool.kind.as_str() {
        return 0;
    }
    let used = count.min(u32::from(u8::MAX - tool.free_modifiers));
    tool.free_modifiers += used as u8;
    used
}

fn fits(modifier: &Modifier, kind: &str) -> bool {
    if modifier.gear.is_empty() {
        !GEAR.contains(&kind)
    } else {
        modifier.gear.contains(&kind)
    }
}

pub fn find_item(item: &str, kind: &str) -> Option<(&'static Modifier, u32)> {
    MODIFIERS
        .iter()
        .filter(|modifier| fits(modifier, kind))
        .find_map(|modifier| {
            modifier
                .items
                .iter()
                .find(|(id, _)| *id == item)
                .map(|(_, levels)| (modifier, *levels))
        })
}

fn clashes(tool: &Tool, modifier: &Modifier) -> bool {
    let has = |id: &str| tool.modifiers.iter().any(|(held, _)| held.as_str() == id);
    match modifier.id {
        "butter_touch" => has("lava") || has("luck"),
        "lava" | "luck" => has("butter_touch"),
        _ => false,
    }
}

pub fn apply(tool: &mut Tool, item: &str, count: u32) -> u32 {
    let Some((modifier, levels)) = find_item(item, &tool.kind) else {
        return 0;
    };
    if clashes(tool, modifier) {
        return 0;
    }
    let per_block = modifier.limit.div_ceil(levels);
    if modifier.once && count < per_block {
        return 0;
    }
    match tool
        .modifiers
        .iter()
        .position(|(id, _)| id.as_str() == modifier.id)
    {
        Some(index) => {
            let level = tool.modifiers[index].1;
            if modifier.once {
                return 0;
            }
            if level < modifier.limit {
                let used = count.min((modifier.limit - level).div_ceil(levels));
                tool.modifiers[index].1 = (level + used * levels).min(modifier.limit);
                used
            } else {
                if tool.free_modifiers == 0 {
                    return 0;
                }
                tool.free_modifiers -= 1;
                let used = count.min(per_block);
                tool.modifiers[index].1 = level + used * levels;
                used
            }
        }
        None => {
            if tool.free_modifiers == 0 {
                return 0;
            }
            tool.free_modifiers -= 1;
            let used = count.min(per_block);
            tool.modifiers
                .push((modifier.id.to_owned(), (used * levels).min(modifier.limit)));
            used
        }
    }
}

pub fn apply_set(tool: &mut Tool, filled: &[(&str, u32)]) -> bool {
    let Some(set) = SETS.iter().find(|set| {
        set.gear.contains(&tool.kind.as_str())
            && filled.iter().map(|(_, count)| count).sum::<u32>() == set.needs.len() as u32
            && set
                .needs
                .iter()
                .all(|need| filled.iter().any(|(id, _)| id == need))
            && filled.iter().all(|(id, _)| set.needs.contains(id))
    }) else {
        return false;
    };
    match tool
        .modifiers
        .iter()
        .position(|(id, _)| id.as_str() == set.id)
    {
        Some(index) => {
            if set.once {
                return false;
            }
            if tool.modifiers[index].1 >= set.limit {
                if tool.free_modifiers == 0 {
                    return false;
                }
                tool.free_modifiers -= 1;
            }
            tool.modifiers[index].1 += 1;
        }
        None => {
            if tool.free_modifiers == 0 {
                return false;
            }
            tool.free_modifiers -= 1;
            tool.modifiers.push((set.id.to_owned(), 1));
        }
    }
    true
}

pub const PIG_IRON: &str = "pig_iron";
pub const BACON_ITEM: &str = "tconstruct:strange_food_bacon";

pub fn bacon_chance(parts: usize) -> u32 {
    parts as u32 * 100
}

pub fn bacon_drops(materials: &[String], roll: u32) -> bool {
    let pig_iron = materials.iter().filter(|m| m.as_str() == PIG_IRON).count() as u32;
    roll < pig_iron
}
