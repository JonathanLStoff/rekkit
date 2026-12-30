//! The aspects (`EnumTag`): 48 of them, and `Unknown`.

use serde::{Deserialize, Serialize};

macro_rules! aspects {
    ($($variant:ident $key:literal $id:literal $name:literal $meaning:literal $element:literal $aggressive:literal $color:literal;)*) => {
        /// One aspect. The discriminant is the original's id, which saves and
        /// packets use.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(into = "u8", from = "u8")]
        #[repr(u8)]
        pub enum Aspect {
            $($variant = $id,)*
        }

        impl Aspect {
            /// Every constant, in the original's order (`Unknown` first).
            pub const ALL: &'static [Aspect] = &[$(Aspect::$variant,)*];

            /// The constant's own name in lower case ("wind"), for commands and data.
            pub const fn key(self) -> &'static str {
                match self { $(Self::$variant => $key,)* }
            }

            /// The name players see ("Aura").
            pub const fn name(self) -> &'static str {
                match self { $(Self::$variant => $name,)* }
            }

            /// What it stands for ("Air, Wind, Breath").
            pub const fn meaning(self) -> &'static str {
                match self { $(Self::$variant => $meaning,)* }
            }

            /// The element number, 1 to 6.
            pub const fn element(self) -> u8 {
                match self { $(Self::$variant => $element,)* }
            }

            pub const fn is_aggressive(self) -> bool {
                match self { $(Self::$variant => $aggressive,)* }
            }

            /// Colour as 0xRRGGBB.
            pub const fn color(self) -> u32 {
                match self { $(Self::$variant => $color,)* }
            }
        }
    };
}

aspects! {
    Unknown "unknown" 63 "Obscurus" "Unknown, Obscured" 1 false 2631720;
    Wind "wind" 0 "Aura" "Air, Wind, Breath" 1 false 12632279;
    Motion "motion" 1 "Motus" "Motion, Movement, Speed" 1 false 13487348;
    Void "void" 2 "Vacuos" "Empty, Void, Insubstantial" 1 true 12632279;
    Vision "vision" 3 "Visum" "Sight, Vision, Appearance" 3 false 14013676;
    Knowledge "knowledge" 4 "Cognitio" "Learning, Knowledge, Inquiry" 1 false 8421614;
    Flight "flight" 5 "Volito" "Flight, Leap" 1 false 15198167;
    Fire "fire" 6 "Ignis" "Fire, Heat, Burn" 2 true 16734721;
    Destruction "destruction" 7 "Fractus" "Destruction, Fragmented, Shattered" 2 true 5267536;
    Light "light" 8 "Lux" "Light, Brightness, Day" 2 false 16774755;
    Power "power" 9 "Potentia" "Power, Energy, Strength" 2 true 12648447;
    Mechanism "mechanism" 10 "Machina" "Mechanism, Machine, Device" 2 false 8421536;
    Rock "rock" 11 "Saxum" "Stone, Rock" 4 false 6047810;
    Metal "metal" 12 "Metallum" "Metal, Mine, Ore" 4 false 14211288;
    Exchange "exchange" 14 "Permutatio" "Exchange, Change, Barter" 4 false 5735255;
    Cloth "cloth" 15 "Pannus" "Cloth, Fabric, Garment, Thread" 3 false 15395522;
    Earth "earth" 16 "Solum" "Earth, Soil, Ground, Foundation" 4 false 7421741;
    Armor "armor" 17 "Tutamen" "Defense, Protection, Security" 4 false 49344;
    Weapon "weapon" 18 "Telum" "Arrow, Sword, Weapon" 2 true 12603472;
    Tool "tool" 19 "Instrumentum" "Instrument, Tool, Implement" 4 false 4210926;
    Crystal "crystal" 20 "Vitreus" "Glass, Crystal, Gem, Transparent" 1 false 8454143;
    Water "water" 21 "Aqua" "Water, Fluid" 3 false 3986684;
    Weather "weather" 22 "Aer" "Weather, Mist, Climate" 3 false 12648447;
    Cold "cold" 23 "Gelum" "Cold, Ice, Frost" 3 true 14811135;
    Sound "sound" 24 "Sonus" "Sound, Noise, Din" 3 false 1100224;
    Heal "heal" 25 "Sano" "Heal, Repair, Make Sound" 3 false 16744836;
    Life "life" 26 "Victus" "Life force, Food, Sustenance" 3 false 14548997;
    Death "death" 27 "Mortuus" "Death, Decay, Undead" 6 true 4210752;
    Trap "trap" 28 "Vinculum" "Bind, Imprison, Trap" 4 true 10125440;
    Poison "poison" 29 "Venenum" "Poison, Drug, Impure" 3 true 9039872;
    Spirit "spirit" 30 "Animus" "Soul, Spirit" 1 false 14737632;
    Valuable "valuable" 31 "Carus" "Expensive, Precious, Valuable" 4 false 15121988;
    Wood "wood" 32 "Lignum" "Wood, Forest, Tree" 4 false 360709;
    Flower "flower" 33 "Flos" "Flower, Bloom, Blossom" 4 false 16777024;
    Fungus "fungus" 34 "Fungus" "Mushroom, Toadstool, Fungi" 4 false 16246215;
    Crop "crop" 35 "Messis" "Crops, Harvest" 4 false 14942080;
    Plant "plant" 36 "Herba" "Herb, Plant, Grass" 4 false 109568;
    Pure "pure" 37 "Purus" "Pure, Clean, Stainless" 3 false 10878973;
    Magic "magic" 40 "Praecantatio" "Magic, Sorcery" 5 false 9896128;
    Time "time" 41 "Tempus" "Time, Moment, Season" 5 false 9466080;
    Control "control" 48 "Imperito" "Control, Command, Dominate" 5 false 10000715;
    Dark "dark" 49 "Tenebris" "Dark, Night, Blindness" 5 true 2434341;
    Craft "craft" 50 "Fabrico" "Create, Construct, Work" 2 false 8428928;
    Beast "beast" 53 "Bestia" "Animal, Beast" 3 true 10445833;
    Flesh "flesh" 54 "Corpus" "Body, Flesh, Physique" 3 false 15615885;
    Insect "insect" 55 "Bestiola" "Spider, Web, Insects" 3 false 8423552;
    Evil "evil" 56 "Malum" "Evil, The Nether, Malice" 5 true 7340032;
    Flux "flux" 57 "Mutatio" "Flux, Chaos" 5 true 12061625;
    Eldritch "eldritch" 58 "Alienis" "Eldritch, The End, Strange, Alien" 5 true 8409216;
}

impl Aspect {
    pub const fn id(self) -> u8 {
        self as u8
    }

    /// The aspect with this id; an id nothing has is `Flux`, as in the original.
    pub fn from_id(id: u8) -> Self {
        Self::ALL
            .iter()
            .copied()
            .find(|a| a.id() == id)
            .unwrap_or(Self::Flux)
    }

    /// The aspect with this [`key`](Self::key). Player-facing names are not keys.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|a| a.key() == key)
    }
}

impl From<Aspect> for u8 {
    fn from(aspect: Aspect) -> u8 {
        aspect.id()
    }
}

impl From<u8> for Aspect {
    fn from(id: u8) -> Self {
        Self::from_id(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_49_constants_are_distinct_and_found_again() {
        assert_eq!(Aspect::ALL.len(), 49);
        let ids: HashSet<_> = Aspect::ALL.iter().map(|a| a.id()).collect();
        let names: HashSet<_> = Aspect::ALL.iter().map(|a| a.name()).collect();
        assert_eq!((ids.len(), names.len()), (49, 49));
        for &a in Aspect::ALL {
            assert_eq!(Aspect::from_id(a.id()), a);
            assert_eq!(Aspect::from_key(a.key()), Some(a));
            assert_eq!(a.key(), format!("{a:?}").to_lowercase());
            assert!(!a.meaning().is_empty());
            assert!((1..=6).contains(&a.element()));
            assert!(a.color() <= 0xFF_FFFF);
        }
    }

    #[test]
    fn ids_have_the_originals_gaps() {
        let ids: Vec<u8> = Aspect::ALL.iter().map(|a| a.id()).collect();
        let expected: Vec<u8> = [63]
            .into_iter()
            .chain(0..=12)
            .chain(14..=37)
            .chain(40..=41)
            .chain(48..=50)
            .chain(53..=58)
            .collect();
        assert_eq!(ids, expected);
    }

    #[test]
    fn aggressive_aspects() {
        use Aspect::*;
        let aggressive: Vec<_> = Aspect::ALL
            .iter()
            .copied()
            .filter(|a| a.is_aggressive())
            .collect();
        assert_eq!(
            aggressive,
            [
                Void,
                Fire,
                Destruction,
                Power,
                Weapon,
                Cold,
                Death,
                Trap,
                Poison,
                Dark,
                Beast,
                Evil,
                Flux,
                Eldritch
            ]
        );
    }

    #[test]
    fn fields_of_one_aspect() {
        let a = Aspect::Death;
        assert_eq!((a.id(), a.name(), a.element()), (27, "Mortuus", 6));
        assert_eq!(a.meaning(), "Death, Decay, Undead");
        assert_eq!(a.color(), 0x40_4040);
    }

    #[test]
    fn unused_id_is_flux_and_player_name_is_no_key() {
        for id in [13, 38, 42, 51, 59, 64, 255] {
            assert_eq!(Aspect::from_id(id), Aspect::Flux);
        }
        assert_eq!(Aspect::from_key("aura"), None);
        assert_eq!(Aspect::from_key("Aura"), None);
    }
}
