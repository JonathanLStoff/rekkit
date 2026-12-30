//! The 25 trophies (`TrophyHandler.Trophy`), in the order whose number a trophy block saves.

/// What a click on a trophy does while its cooldown is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Behaviour {
    None,
    Drop,
    CreeperSkeleton,
    FirePotions,
    WorldPlacement,
    Enderman,
}

/// The sound a mob makes now and then, by today's name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    pub sound: &'static str,
    pub volume: f32,
    /// One click in so many is heard.
    pub one_in: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Trophy {
    Wolf,
    Chicken,
    Cow,
    Creeper,
    Skeleton,
    #[default]
    PigZombie,
    Bat,
    Zombie,
    Witch,
    Villager,
    Ozelot,
    Sheep,
    Blaze,
    Silverfish,
    Spider,
    CaveSpider,
    Slime,
    Ghast,
    Enderman,
    LavaSlime,
    Squid,
    MushroomCow,
    VillagerGolem,
    SnowMan,
    Pig,
}

struct Row {
    kind: Trophy,
    /// The original's name of the kind and of its mob, which an item keeps as `entity`.
    name: &'static str,
    /// Today's id of the mob.
    mob: &'static str,
    scale: f32,
    lift: f32,
    behaviour: Behaviour,
    cooldown: i32,
    /// Its volume; no sound without one.
    voice: Option<f32>,
}

const fn row(
    kind: Trophy,
    name: &'static str,
    mob: &'static str,
    [scale, lift]: [f32; 2],
    (behaviour, cooldown): (Behaviour, i32),
    voice: Option<f32>,
) -> Row {
    Row {
        kind,
        name,
        mob,
        scale,
        lift,
        behaviour,
        cooldown,
        voice,
    }
}

const PLAIN: [f32; 2] = [0.4, 0.0];
const NOTHING: (Behaviour, i32) = (Behaviour::None, 0);
const POTION: (Behaviour, i32) = (Behaviour::FirePotions, 0);
const SHOT: (Behaviour, i32) = (Behaviour::CreeperSkeleton, 0);

#[rustfmt::skip]
const ROWS: [Row; 25] = [
    row(Trophy::Wolf, "Wolf", "minecraft:wolf", PLAIN, NOTHING, Some(0.4)),
    row(Trophy::Chicken, "Chicken", "minecraft:chicken", PLAIN, (Behaviour::Drop, 10_000), Some(1.0)),
    row(Trophy::Cow, "Cow", "minecraft:cow", PLAIN, (Behaviour::Drop, 20_000), Some(0.4)),
    row(Trophy::Creeper, "Creeper", "minecraft:creeper", PLAIN, SHOT, None),
    row(Trophy::Skeleton, "Skeleton", "minecraft:skeleton", PLAIN, SHOT, Some(1.0)),
    row(Trophy::PigZombie, "PigZombie", "minecraft:zombified_piglin", PLAIN, (Behaviour::Drop, 20_000), Some(1.0)),
    row(Trophy::Bat, "Bat", "minecraft:bat", [1.0, -0.3], NOTHING, Some(0.1)),
    row(Trophy::Zombie, "Zombie", "minecraft:zombie", PLAIN, NOTHING, Some(1.0)),
    row(Trophy::Witch, "Witch", "minecraft:witch", [0.35, 0.0], POTION, Some(1.0)),
    row(Trophy::Villager, "Villager", "minecraft:villager", PLAIN, NOTHING, Some(1.0)),
    row(Trophy::Ozelot, "Ozelot", "minecraft:ocelot", PLAIN, NOTHING, Some(0.4)),
    row(Trophy::Sheep, "Sheep", "minecraft:sheep", PLAIN, NOTHING, Some(1.0)),
    row(Trophy::Blaze, "Blaze", "minecraft:blaze", PLAIN, POTION, Some(1.0)),
    row(Trophy::Silverfish, "Silverfish", "minecraft:silverfish", PLAIN, NOTHING, Some(1.0)),
    row(Trophy::Spider, "Spider", "minecraft:spider", PLAIN, NOTHING, Some(1.0)),
    row(Trophy::CaveSpider, "CaveSpider", "minecraft:cave_spider", PLAIN, POTION, Some(1.0)),
    row(Trophy::Slime, "Slime", "minecraft:slime", [0.6, 0.0], NOTHING, None),
    row(Trophy::Ghast, "Ghast", "minecraft:ghast", [0.1, 0.3], NOTHING, Some(10.0)),
    row(Trophy::Enderman, "Enderman", "minecraft:enderman", [0.3, 0.0], (Behaviour::Enderman, 10), Some(1.0)),
    row(Trophy::LavaSlime, "LavaSlime", "minecraft:magma_cube", [0.6, 0.0], NOTHING, None),
    row(Trophy::Squid, "Squid", "minecraft:squid", [0.3, 0.5], (Behaviour::WorldPlacement, 10), None),
    row(Trophy::MushroomCow, "MushroomCow", "minecraft:mooshroom", PLAIN, (Behaviour::WorldPlacement, 100), Some(0.4)),
    row(Trophy::VillagerGolem, "VillagerGolem", "minecraft:iron_golem", [0.3, 0.0], NOTHING, None),
    row(Trophy::SnowMan, "SnowMan", "minecraft:snow_golem", PLAIN, (Behaviour::WorldPlacement, 10), None),
    row(Trophy::Pig, "Pig", "minecraft:pig", PLAIN, (Behaviour::Drop, 20_000), Some(1.0)),
];

/// Mobs that were another one's variety in the original's game, and so gave its trophy.
const VARIETIES: [(&str, Trophy); 3] = [
    ("minecraft:wither_skeleton", Trophy::Skeleton),
    ("minecraft:zombie_villager", Trophy::Zombie),
    ("minecraft:cat", Trophy::Ozelot),
];

impl Trophy {
    pub fn all() -> impl Iterator<Item = Self> {
        ROWS.iter().map(|row| row.kind)
    }

    fn row(self) -> &'static Row {
        &ROWS[self as usize]
    }

    /// Its number in a block's data.
    pub fn number(self) -> i32 {
        self as i32
    }

    /// The kind with this number; the default one for a number none has.
    pub fn of(number: i32) -> Self {
        let row = usize::try_from(number).ok().and_then(|at| ROWS.get(at));
        row.map_or_else(Self::default, |row| row.kind)
    }

    /// Its name in an item's data.
    pub fn name(self) -> &'static str {
        self.row().name
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::all().find(|kind| kind.name() == name)
    }

    /// Today's id of its mob.
    pub fn mob(self) -> &'static str {
        self.row().mob
    }

    /// The trophy a mob of this type leaves.
    pub fn of_mob(mob: &str) -> Option<Self> {
        let variety = VARIETIES.iter().find(|(id, _)| *id == mob);
        variety
            .map(|(_, kind)| *kind)
            .or_else(|| Self::all().find(|kind| kind.mob() == mob))
    }

    /// Its size against the mob's own.
    pub fn scale(self) -> f32 {
        self.row().scale
    }

    /// How far above the stand it is drawn, in blocks.
    pub fn lift(self) -> f32 {
        self.row().lift
    }

    pub fn behaviour(self) -> Behaviour {
        self.row().behaviour
    }

    /// The ticks after a click until the next one does something.
    pub fn cooldown(self) -> i32 {
        self.row().cooldown
    }

    pub fn voice(self) -> Option<Voice> {
        let sound = match self {
            Self::Bat => "minecraft:entity.bat.ambient",
            Self::Blaze => "minecraft:entity.blaze.ambient",
            Self::Chicken => "minecraft:entity.chicken.ambient",
            Self::Cow | Self::MushroomCow => "minecraft:entity.cow.ambient",
            Self::Enderman => "minecraft:entity.enderman.ambient",
            Self::Ghast => "minecraft:entity.ghast.ambient",
            // The original's is a tamed one: a cat.
            Self::Ozelot => "minecraft:entity.cat.ambient",
            Self::Pig => "minecraft:entity.pig.ambient",
            Self::PigZombie => "minecraft:entity.zombified_piglin.ambient",
            Self::Sheep => "minecraft:entity.sheep.ambient",
            Self::Silverfish => "minecraft:entity.silverfish.ambient",
            Self::Skeleton => "minecraft:entity.skeleton.ambient",
            Self::Spider | Self::CaveSpider => "minecraft:entity.spider.ambient",
            Self::Villager => "minecraft:entity.villager.ambient",
            Self::Witch => "minecraft:entity.witch.ambient",
            Self::Wolf => "minecraft:entity.wolf.ambient",
            Self::Zombie => "minecraft:entity.zombie.ambient",
            Self::Creeper | Self::LavaSlime | Self::Slime => return None,
            Self::SnowMan | Self::Squid | Self::VillagerGolem => return None,
        };
        Some(Voice {
            sound,
            volume: self.row().voice?,
            // A hanging bat is mostly silent.
            one_in: if self == Self::Bat { 4 } else { 1 },
        })
    }

    /// The pitch of its voice for two random numbers from 0 to 1.
    pub fn pitch(self, [up, down]: [f32; 2]) -> f32 {
        let pitch = (up - down) * 0.2 + 1.0;
        if self == Self::Bat {
            pitch * 0.95
        } else {
            pitch
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_25_in_the_order_of_their_numbers() {
        assert_eq!(Trophy::all().count(), 25);
        for (at, kind) in Trophy::all().enumerate() {
            assert_eq!(kind.number(), at as i32);
            assert_eq!(Trophy::of(at as i32), kind);
        }
    }

    #[test]
    fn every_name_and_mob_leads_back_to_its_kind() {
        for kind in Trophy::all() {
            assert_eq!(kind.name(), format!("{kind:?}"));
            assert_eq!(Trophy::named(kind.name()), Some(kind));
            assert_eq!(Trophy::of_mob(kind.mob()), Some(kind));
        }
        assert_eq!(Trophy::named("wolf"), None);
        assert_eq!(Trophy::of_mob("minecraft:player"), None);
        assert_eq!(
            Trophy::of_mob("minecraft:wither_skeleton"),
            Some(Trophy::Skeleton)
        );
    }

    #[test]
    fn a_number_none_has_is_the_zombie_pigman() {
        assert_eq!(Trophy::default(), Trophy::PigZombie);
        assert_eq!([25, -1].map(Trophy::of), [Trophy::PigZombie; 2]);
    }

    #[test]
    fn sizes_and_places_are_the_originals() {
        let place = |kind: Trophy| [kind.scale(), kind.lift()];
        assert_eq!(place(Trophy::Bat), [1.0, -0.3]);
        assert_eq!(place(Trophy::Ghast), [0.1, 0.3]);
        assert_eq!(place(Trophy::Squid), [0.3, 0.5]);
        assert_eq!(place(Trophy::Slime), [0.6, 0.0]);
        assert_eq!(place(Trophy::LavaSlime), [0.6, 0.0]);
        assert_eq!(place(Trophy::Witch), [0.35, 0.0]);
        assert_eq!(place(Trophy::Pig), [0.4, 0.0]);
    }

    #[test]
    fn cooldowns_are_the_originals() {
        assert_eq!(Trophy::Chicken.cooldown(), 10_000);
        assert_eq!(Trophy::Enderman.cooldown(), 10);
        for kind in Trophy::all() {
            assert!(kind.behaviour() != Behaviour::None || kind.cooldown() == 0);
        }
    }

    #[test]
    fn who_has_a_volume_has_a_sound() {
        for kind in Trophy::all() {
            assert_eq!(kind.voice().is_some(), kind.row().voice.is_some());
        }
        assert_eq!(Trophy::Cow.pitch([1.0, 0.0]), 1.2);
        assert!((Trophy::Bat.pitch([0.5, 0.5]) - 0.95).abs() < 1e-6);
    }
}
