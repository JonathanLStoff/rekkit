//! The pranks with names and looks: a history for an item, a hero's name for a mob and another
//! wool for a sheep (`LoreFlimFlam`, `RenameFlimFlam`, `SheepDyeFlimFlam`).

/// The list of lines in the item's own data. The original keeps it beside the game's lore.
pub const SILLY_LORE: &str = "SillyLore";
const LINE: usize = 30;
const NAME: usize = 64;

/// How far a mob or a sheep may be on each side of the player.
pub const REACH: f64 = 20.0;

const SHEEP_COLOURS: i32 = 16;
/// What is added to a sheep's colour is below this, so it can stay the same.
pub const DYES: i32 = 15;

/// What the history calls an item of one of these tags.
const TAGS: [(&str, &str); 7] = [
    ("minecraft:enchantable/head_armor", "helmet"),
    ("minecraft:enchantable/chest_armor", "chestplate"),
    ("minecraft:enchantable/leg_armor", "leggings"),
    ("minecraft:enchantable/foot_armor", "boots"),
    ("minecraft:pickaxes", "pickaxe"),
    ("minecraft:axes", "axe"),
    ("minecraft:shovels", "shovel"),
];

/// Items that place a block and were no block items in the original's game.
const PLACERS: [&str; 13] = [
    "redstone",
    "string",
    "nether_wart",
    "carrot",
    "potato",
    "cocoa_beans",
    "sugar_cane",
    "cake",
    "repeater",
    "comparator",
    "cauldron",
    "brewing_stand",
    "flower_pot",
];
const PLACERS_END: [&str; 6] = ["_door", "_sign", "_bed", "_seeds", "_skull", "_head"];

/// What the history calls an item.
pub fn kind(id: &str, in_tag: impl Fn(&str) -> bool, has_block: bool) -> &'static str {
    let name = id.split_once(':').map_or(id, |(_, name)| name);
    if id.starts_with("openblocks:") && name.ends_with("glasses") {
        return "helmet";
    }
    if let Some((_, kind)) = TAGS.iter().find(|(tag, _)| in_tag(tag)) {
        return kind;
    }
    let placer = PLACERS.contains(&name) || PLACERS_END.iter().any(|end| name.ends_with(end));
    if name == "shears" {
        "shears"
    } else if has_block && !placer {
        "block"
    } else if name.ends_with("bucket") && name != "milk_bucket" {
        "bucket"
    } else {
        "gizmo"
    }
}

/// The history in lines of 30 letters at most; a longer word has its own.
pub fn lines(history: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in history.split(' ').filter(|word| !word.is_empty()) {
        let long = word.chars().count();
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + long <= LINE => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    lines
}

/// A name of 64 letters at most: of a longer one the end is dots.
pub fn short_name(name: String) -> String {
    if name.chars().count() <= NAME {
        return name;
    }
    let mut short: String = name.chars().take(NAME - 3).collect();
    short.push_str("...");
    short
}

/// A sheep's new colour, for a number from 0 to under `DYES`.
pub fn dyed(colour: i8, drawn: i32) -> i8 {
    (i32::from(colour) + drawn).rem_euclid(SHEEP_COLOURS) as i8
}

/// What a tooltip shows of the lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    Nothing,
    /// Only that there is something.
    Hint,
    Lines,
}

/// `display` is the setting `sillyLoreDisplay`.
pub fn shown(display: i32, has_lore: bool, alt: bool) -> Shown {
    if display <= 0 || has_lore {
        Shown::Nothing
    } else if display == 1 && !alt {
        Shown::Hint
    } else {
        Shown::Lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_item_has_the_word_of_its_kind() {
        let none = |_: &str| false;
        let tag = |wanted: &'static str| move |tag: &str| tag == wanted;
        let helmet = tag("minecraft:enchantable/head_armor");
        assert_eq!(kind("minecraft:iron_helmet", helmet, false), "helmet");
        let axe = tag("minecraft:axes");
        assert_eq!(kind("minecraft:iron_axe", axe, false), "axe");
        assert_eq!(kind("openblocks:sonicglasses", none, false), "helmet");
        assert_eq!(kind("minecraft:shears", none, false), "shears");
        assert_eq!(kind("minecraft:stone", none, true), "block");
        assert_eq!(kind("minecraft:oak_trapdoor", none, true), "block");
        assert_eq!(kind("minecraft:oak_door", none, true), "gizmo");
        assert_eq!(kind("minecraft:redstone", none, true), "gizmo");
        assert_eq!(kind("minecraft:water_bucket", none, false), "bucket");
        assert_eq!(kind("minecraft:bucket", none, false), "bucket");
        assert_eq!(kind("minecraft:milk_bucket", none, false), "gizmo");
        assert_eq!(kind("minecraft:stick", none, false), "gizmo");
    }

    #[test]
    fn lines_have_thirty_letters_at_most() {
        let word = "abcdefghi";
        let text = format!("{word} {word} {word}  z  {word}");
        // 29 letters, then "z" would make 31.
        let first = format!("{word} {word} {word}");
        assert_eq!(lines(&text), [first, format!("z {word}")]);
        assert_eq!(lines(&format!("{word} {word} {word}j")).len(), 1);
        assert_eq!(lines(&format!("{word} {word} {word}jk")).len(), 2);
        let long = "x".repeat(31);
        assert_eq!(lines(&format!("a {long} b")), ["a", long.as_str(), "b"]);
        assert!(lines("").is_empty());
    }

    #[test]
    fn a_name_ends_in_dots_when_it_is_too_long() {
        assert_eq!(short_name("a".repeat(64)), "a".repeat(64));
        assert_eq!(short_name("a".repeat(65)), "a".repeat(61) + "...");
    }

    #[test]
    fn a_colour_stays_one_of_sixteen() {
        assert_eq!(dyed(0, 0), 0);
        assert_eq!(dyed(1, 14), 15);
        assert_eq!(dyed(15, 14), 13);
    }

    #[test]
    fn the_setting_hides_the_lines() {
        assert_eq!(shown(0, false, true), Shown::Nothing);
        assert_eq!(shown(1, false, false), Shown::Hint);
        assert_eq!(shown(1, false, true), Shown::Lines);
        assert_eq!(shown(2, false, false), Shown::Lines);
        assert_eq!(shown(2, true, true), Shown::Nothing);
    }
}
