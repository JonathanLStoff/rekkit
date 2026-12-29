//! The spawn rules: whether a cage's mob may appear at a place.
//!
//! The engine cannot be asked, so these are the original game's rules as a table by mob. Up to
//! tier 4 a mob follows its own rule; at tier 5 room for it is enough.

use rekkit_core::util::XorShift64;

use crate::cage::MAX_TIER;

/// Width and height of the smallest slime and magma cube.
const SLIME_SIZE: f32 = 0.52;
/// What a thunderstorm takes from the sky's light for monsters of the dark, whatever the hour.
const THUNDER_DARKENING: i32 = 10;
/// Animals need more light than this.
const ANIMAL_LIGHT: i32 = 8;
/// How near a player keeps silverfish away, in blocks.
const SILVERFISH_SHY: f64 = 5.0;
const DAY: i64 = 24_000;

const GRASS: &str = "minecraft:grass_block";
const STONE: &str = "minecraft:stone";
const SWAMP: &str = "minecraft:swamp";

/// What the rules read of the world around one try. The "box" is the mob's, of the size
/// [`box_of`] gave, its feet at the position. Each read is made only when a rule needs it.
pub trait Place {
    /// Whether a block's collision reaches into the box.
    fn has_collision(&self) -> bool;
    /// Whether any cell of the box holds a liquid.
    fn has_liquid(&self) -> bool;
    /// Whether a mob, player, boat, minecart, lit TNT or falling block is in the box.
    fn has_entity(&self) -> bool;
    /// The sky's light at the feet, 0 to 15, as under a clear noon sky: neither the hour nor the
    /// weather is taken off. Animals go by this and [`Place::block_light`] alone.
    fn sky_light(&self) -> i32;
    /// The light of blocks at the feet, 0 to 15.
    fn block_light(&self) -> i32;
    /// What the hour and the weather, a thunderstorm's too, take from the sky's light.
    fn sky_darkening(&self) -> i32;
    /// Whether there is a thunderstorm. Only monsters that need the dark ask: for them it takes
    /// a fixed amount in place of [`Place::sky_darkening`].
    fn is_thundering(&self) -> bool;
    /// Whether the level's difficulty is peaceful.
    fn is_peaceful(&self) -> bool;
    /// Whether the level is a superflat world.
    fn is_flat(&self) -> bool;
    /// What [`is_bat_season`] says of the computer's date.
    fn is_bat_season(&self) -> bool;
    /// The [`slime_size`] of the box, asked for slimes only.
    fn slime_size(&self) -> u32;
    fn is_nether(&self) -> bool;
    /// The biome's id.
    fn biome(&self) -> String;
    fn is_slime_chunk(&self) -> bool;
    /// The id of the block under the feet.
    fn block_below(&self) -> String;
    /// Blocks to the nearest player, if there is one.
    fn player_distance(&self) -> Option<f64>;
    /// The height of the block the feet are in.
    fn y(&self) -> i32;
    /// The level's day time in ticks, all days counted.
    fn day_time(&self) -> i64;
    /// Whether the game counts this kind among the enemies.
    fn is_enemy(&self, kind: &str) -> bool;
    /// Whether the game counts this kind among the animals.
    fn is_animal(&self, kind: &str) -> bool;
}

/// Whether a cage of `tier` may spawn `kind` at `place`.
pub fn may_spawn(kind: &str, tier: u32, place: &impl Place, rng: &mut XorShift64) -> bool {
    // Room first: at tier 5 it settles nearly every try without a look at the light.
    (tier >= MAX_TIER && has_room(place)) || own_rule(kind, place, rng)
}

/// Width and height of the box to try for `kind`, whose type has the given ones. Slimes and
/// magma cubes come in three sizes; the mob that spawns must get the [`slime_size`] of this box.
pub fn box_of(kind: &str, width: f32, height: f32, rng: &mut XorShift64) -> (f32, f32) {
    match kind {
        "minecraft:slime" | "minecraft:magma_cube" => {
            let side = SLIME_SIZE * (1 << below(rng, 3)) as f32;
            (side, side)
        }
        _ => (width, height),
    }
}

/// The size, 1, 2 or 4, of a slime or magma cube whose box from [`box_of`] is this wide; `None`
/// for any other kind.
pub fn slime_size(kind: &str, width: f32) -> Option<u32> {
    matches!(kind, "minecraft:slime" | "minecraft:magma_cube")
        .then(|| (width / SLIME_SIZE).round() as u32)
}

/// Whether bats are bolder on this day, months from 1: from 20 October to 3 November.
pub fn is_bat_season(month: u32, day: u32) -> bool {
    (month == 10 && day >= 20) || (month == 11 && day <= 3)
}

/// The month and the day of the month, both from 1, so many days after 1 January 1970.
pub fn month_and_day(mut days: u64) -> (u32, u32) {
    let mut year = 1970;
    let leap = loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let length = 365 + u64::from(leap);
        if days < length {
            break leap;
        }
        days -= length;
        year += 1;
    };
    let february = 28 + u64::from(leap);
    let mut month = 1;
    for length in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30] {
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    (month, days as u32 + 1)
}

/// The part of the moon that is lit, 0 to 1.
pub fn moon_fullness(day_time: i64) -> f64 {
    let phase = day_time.div_euclid(DAY).rem_euclid(8);
    (phase - 4).abs() as f64 / 4.0
}

/// The mob's own rule.
fn own_rule(kind: &str, place: &impl Place, rng: &mut XorShift64) -> bool {
    match vanilla(kind) {
        "minecraft:zombie"
        | "minecraft:zombie_villager"
        | "minecraft:skeleton"
        | "minecraft:wither_skeleton"
        | "minecraft:spider"
        | "minecraft:cave_spider"
        | "minecraft:creeper"
        | "minecraft:witch"
        | "minecraft:enderman" => has_room(place) && is_dark(place, rng),
        "minecraft:blaze" => has_room(place) && is_dim(place),
        "minecraft:silverfish" => {
            has_room(place)
                && place.player_distance().is_none_or(|d| d >= SILVERFISH_SHY)
                && (place.block_below() == STONE || is_dim(place))
        }
        "minecraft:zombified_piglin" | "minecraft:magma_cube" => {
            !place.is_peaceful() && has_room(place)
        }
        "minecraft:ghast" => !place.is_peaceful() && rng.one_in(20) && has_room(place),
        "minecraft:slime" => {
            (!place.is_flat() || rng.one_in(4))
                && (!place.is_peaceful() || place.slime_size() == 1)
                && has_room(place)
                && (is_slime_swamp(place, rng) || is_slime_cave(place, rng))
        }
        "minecraft:bat" => {
            let season = place.is_bat_season();
            place.y() < 63
                && (season || rng.one_in(2))
                && has_room(place)
                && light(place) <= below(rng, if season { 7 } else { 4 })
        }
        "minecraft:sheep"
        | "minecraft:cow"
        | "minecraft:mooshroom"
        | "minecraft:chicken"
        | "minecraft:pig"
        | "minecraft:wolf" => has_room(place) && is_pasture(place),
        "minecraft:ocelot" => {
            place.y() >= 63 && !rng.one_in(3) && has_room(place) && is_green(&place.block_below())
        }
        other => {
            has_room(place)
                && (!place.is_enemy(other) || is_dark(place, rng))
                && (!place.is_animal(other) || is_pasture(place))
        }
    }
}

/// The game's mob whose rule `kind` follows: for the mod's own five the one they are made after.
fn vanilla(kind: &str) -> &str {
    match kind {
        "oxidized_shards:spawned_blaze" => "minecraft:blaze",
        "oxidized_shards:spawned_skeleton" => "minecraft:skeleton",
        "oxidized_shards:spawned_wither_skeleton" => "minecraft:wither_skeleton",
        "oxidized_shards:spawned_zombie" => "minecraft:zombie",
        "oxidized_shards:spawned_zombie_villager" => "minecraft:zombie_villager",
        other => other,
    }
}

/// From 0 up to but not including `n`.
fn below(rng: &mut XorShift64, n: u64) -> i32 {
    (rng.next_u64() % n) as i32
}

/// Nothing solid, no one and no liquid in the way.
fn has_room(place: &impl Place) -> bool {
    !place.has_collision() && !place.has_entity() && !place.has_liquid()
}

/// The light at the feet with `darkening` taken from the sky's.
fn light_less(place: &impl Place, darkening: i32) -> i32 {
    place.block_light().max(place.sky_light() - darkening)
}

/// The light at the feet at this hour, in this weather.
fn light(place: &impl Place) -> i32 {
    light_less(place, place.sky_darkening())
}

/// The light at the feet whatever the hour and the weather.
fn full_light(place: &impl Place) -> i32 {
    light_less(place, 0)
}

/// Dark enough for a monster: the darker, the likelier.
fn is_dark(place: &impl Place, rng: &mut XorShift64) -> bool {
    if place.sky_light() > below(rng, 32) {
        return false;
    }
    let darkening = if place.is_thundering() {
        THUNDER_DARKENING
    } else {
        place.sky_darkening()
    };
    light_less(place, darkening) <= below(rng, 8)
}

/// At most half bright, which the Nether's own glow reaches one level sooner.
fn is_dim(place: &impl Place) -> bool {
    light(place) <= if place.is_nether() { 11 } else { 12 }
}

/// Grass in a bright enough place, by night as by day.
fn is_pasture(place: &impl Place) -> bool {
    place.block_below() == GRASS && full_light(place) > ANIMAL_LIGHT
}

fn is_green(block: &str) -> bool {
    block == GRASS || block.ends_with("_leaves")
}

fn is_slime_swamp(place: &impl Place, rng: &mut XorShift64) -> bool {
    (51..=69).contains(&place.y())
        && place.biome() == SWAMP
        && rng.one_in(2)
        // The fullness is in quarters.
        && f64::from(below(rng, 4)) < 4.0 * moon_fullness(place.day_time())
        && light(place) <= below(rng, 8)
}

fn is_slime_cave(place: &impl Place, rng: &mut XorShift64) -> bool {
    place.y() < 40 && rng.one_in(10) && place.is_slime_chunk()
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    const TRIES: u32 = 8000;
    const MONSTERS: [&str; 9] = [
        "zombie",
        "zombie_villager",
        "skeleton",
        "wither_skeleton",
        "spider",
        "cave_spider",
        "creeper",
        "witch",
        "enderman",
    ];
    const ANIMALS: [&str; 6] = ["sheep", "cow", "mooshroom", "chicken", "pig", "wolf"];

    /// A dark, empty room on stone at y 64, at noon, on normal difficulty.
    #[derive(Clone)]
    struct Room {
        collision: bool,
        liquid: bool,
        entity: bool,
        sky: i32,
        block: i32,
        darkening: i32,
        thunder: bool,
        peaceful: bool,
        flat: bool,
        bat_season: bool,
        slime_size: u32,
        nether: bool,
        biome: &'static str,
        slime_chunk: bool,
        below: &'static str,
        player: Option<f64>,
        y: i32,
        day_time: i64,
        light_reads: Cell<u32>,
    }

    impl Default for Room {
        fn default() -> Self {
            Self {
                collision: false,
                liquid: false,
                entity: false,
                sky: 0,
                block: 0,
                darkening: 0,
                thunder: false,
                peaceful: false,
                flat: false,
                bat_season: false,
                slime_size: 1,
                nether: false,
                biome: "minecraft:plains",
                slime_chunk: false,
                below: STONE,
                player: None,
                y: 64,
                day_time: 6000,
                light_reads: Cell::new(0),
            }
        }
    }

    impl Place for Room {
        fn has_collision(&self) -> bool {
            self.collision
        }
        fn has_liquid(&self) -> bool {
            self.liquid
        }
        fn has_entity(&self) -> bool {
            self.entity
        }
        fn sky_light(&self) -> i32 {
            self.light_reads.set(self.light_reads.get() + 1);
            self.sky
        }
        fn block_light(&self) -> i32 {
            self.light_reads.set(self.light_reads.get() + 1);
            self.block
        }
        fn sky_darkening(&self) -> i32 {
            self.darkening
        }
        fn is_thundering(&self) -> bool {
            self.thunder
        }
        fn is_peaceful(&self) -> bool {
            self.peaceful
        }
        fn is_flat(&self) -> bool {
            self.flat
        }
        fn is_bat_season(&self) -> bool {
            self.bat_season
        }
        fn slime_size(&self) -> u32 {
            self.slime_size
        }
        fn is_nether(&self) -> bool {
            self.nether
        }
        fn biome(&self) -> String {
            self.biome.to_owned()
        }
        fn is_slime_chunk(&self) -> bool {
            self.slime_chunk
        }
        fn block_below(&self) -> String {
            self.below.to_owned()
        }
        fn player_distance(&self) -> Option<f64> {
            self.player
        }
        fn y(&self) -> i32 {
            self.y
        }
        fn day_time(&self) -> i64 {
            self.day_time
        }
        fn is_enemy(&self, kind: &str) -> bool {
            kind == "minecraft:husk"
        }
        fn is_animal(&self, kind: &str) -> bool {
            kind == "minecraft:rabbit"
        }
    }

    /// The share of tries at tier 4 that may spawn.
    fn share(mob: &str, room: &Room) -> f64 {
        let kind = format!("minecraft:{mob}");
        let mut rng = XorShift64::new(99);
        let yes = (0..TRIES)
            .filter(|_| may_spawn(&kind, 4, room, &mut rng))
            .count();
        yes as f64 / f64::from(TRIES)
    }

    #[track_caller]
    fn near(share: f64, expected: f64) {
        assert!((share - expected).abs() < 0.03, "{share}, not {expected}");
    }

    fn pasture() -> Room {
        Room {
            below: GRASS,
            block: 9,
            ..Room::default()
        }
    }

    /// The room with a block, with someone and with a liquid in it.
    fn blocked(room: &Room) -> [Room; 3] {
        let mut rooms = [room.clone(), room.clone(), room.clone()];
        rooms[0].collision = true;
        rooms[1].entity = true;
        rooms[2].liquid = true;
        rooms
    }

    #[test]
    fn monsters_need_dark() {
        for mob in MONSTERS {
            for (block, expected) in [(0, 1.0), (4, 0.5), (7, 0.125)] {
                let room = Room {
                    block,
                    ..Room::default()
                };
                near(share(mob, &room), expected);
            }
            let lit = Room {
                block: 8,
                ..Room::default()
            };
            assert_eq!(share(mob, &lit), 0.0, "{mob}");
        }
    }

    #[test]
    fn the_sky_counts_by_hour_and_thunder() {
        let mut open = Room {
            sky: 15,
            ..Room::default()
        };
        assert_eq!(share("zombie", &open), 0.0);
        // Night: 4 of the light is left, and the sky itself stops 15 in 32.
        open.darkening = 11;
        near(share("zombie", &open), 17.0 / 32.0 * 0.5);
        // A storm by day: 5 is left.
        open.darkening = 0;
        open.thunder = true;
        near(share("zombie", &open), 17.0 / 32.0 * 3.0 / 8.0);
    }

    #[test]
    fn only_monsters_of_the_dark_take_a_storm_as_10() {
        // A storm at noon that takes 5 of the sky's 15: 10 is left, but 5 for a zombie.
        let mut storm = Room {
            sky: 15,
            darkening: 5,
            thunder: true,
            below: GRASS,
            ..Room::default()
        };
        near(share("zombie", &storm), 17.0 / 32.0 * 3.0 / 8.0);
        assert_eq!(share("blaze", &storm), 1.0);
        assert_eq!(share("silverfish", &storm), 1.0);
        // With 13 left these two stay away; a fixed 10 would let them in.
        storm.darkening = 2;
        assert_eq!(share("blaze", &storm), 0.0);
        assert_eq!(share("silverfish", &storm), 0.0);
        // The same for a slime and a bat, at 8 left where a fixed 10 would leave none.
        storm.sky = 10;
        storm.y = 60;
        storm.biome = SWAMP;
        storm.day_time = 0;
        assert_eq!(share("slime", &storm), 0.0);
        assert_eq!(share("bat", &storm), 0.0);
    }

    #[test]
    fn blazes_need_half_light() {
        for (nether, limit) in [(false, 12), (true, 11)] {
            let mut room = Room {
                nether,
                block: limit,
                ..Room::default()
            };
            assert_eq!(share("blaze", &room), 1.0);
            room.block += 1;
            assert_eq!(share("blaze", &room), 0.0);
        }
    }

    #[test]
    fn silverfish_need_stone_or_half_light_and_no_player() {
        let mut room = Room {
            block: 13,
            player: Some(5.0),
            ..Room::default()
        };
        assert_eq!(share("silverfish", &room), 1.0);
        room.below = GRASS;
        assert_eq!(share("silverfish", &room), 0.0);
        room.block = 12;
        assert_eq!(share("silverfish", &room), 1.0);
        room.player = Some(4.9);
        assert_eq!(share("silverfish", &room), 0.0);
    }

    #[test]
    fn nether_mobs_need_a_difficulty_but_no_dark() {
        let mut room = Room {
            block: 15,
            ..Room::default()
        };
        for (mob, expected) in [
            ("zombified_piglin", 1.0),
            ("magma_cube", 1.0),
            ("ghast", 0.05),
        ] {
            room.peaceful = false;
            let found = share(mob, &room);
            near(found, expected);
            assert!(found > 0.0);
            room.peaceful = true;
            assert_eq!(share(mob, &room), 0.0, "{mob}");
        }
    }

    #[test]
    fn slimes_in_swamps_follow_the_moon() {
        let mut room = Room {
            biome: SWAMP,
            ..Room::default()
        };
        near(share("slime", &room), 0.5);
        room.block = 4;
        near(share("slime", &room), 0.25);
        room.block = 8;
        assert_eq!(share("slime", &room), 0.0);
        room.block = 0;
        room.day_time = 2 * DAY;
        near(share("slime", &room), 0.25);
        room.day_time = 4 * DAY;
        assert_eq!(share("slime", &room), 0.0);
        room.day_time = 0;
        for (y, some) in [(50, false), (51, true), (69, true), (70, false)] {
            room.y = y;
            assert_eq!(share("slime", &room) > 0.0, some, "y {y}");
        }
        room.y = 60;
        room.biome = "minecraft:plains";
        assert_eq!(share("slime", &room), 0.0);
    }

    #[test]
    fn slimes_in_slime_chunks_need_depth_only() {
        let mut room = Room {
            slime_chunk: true,
            block: 15,
            y: 39,
            ..Room::default()
        };
        near(share("slime", &room), 0.1);
        assert!(share("slime", &room) > 0.0);
        room.y = 40;
        assert_eq!(share("slime", &room), 0.0);
        room.y = 39;
        room.slime_chunk = false;
        assert_eq!(share("slime", &room), 0.0);
    }

    #[test]
    fn slimes_are_small_on_peaceful_and_rare_on_flat_worlds() {
        let mut room = Room {
            biome: SWAMP,
            peaceful: true,
            ..Room::default()
        };
        near(share("slime", &room), 0.5);
        for size in [2, 4] {
            room.slime_size = size;
            room.peaceful = true;
            assert_eq!(share("slime", &room), 0.0, "size {size}");
            room.peaceful = false;
            near(share("slime", &room), 0.5);
        }
        room.flat = true;
        near(share("slime", &room), 0.125);
    }

    #[test]
    fn bats_are_bolder_in_their_season() {
        let mut room = Room {
            y: 62,
            bat_season: true,
            ..Room::default()
        };
        for (block, expected) in [(0, 1.0), (4, 3.0 / 7.0), (6, 1.0 / 7.0)] {
            room.block = block;
            near(share("bat", &room), expected);
        }
        room.block = 7;
        assert_eq!(share("bat", &room), 0.0);
        for (month, day, season) in [
            (10, 19, false),
            (10, 20, true),
            (10, 31, true),
            (11, 1, true),
            (11, 3, true),
            (11, 4, false),
            (12, 1, false),
        ] {
            assert_eq!(is_bat_season(month, day), season, "{month}-{day}");
        }
    }

    #[test]
    fn days_since_1970_give_the_date() {
        for (days, date) in [
            (0, (1, 1)),
            (58, (2, 28)),
            (59, (3, 1)),
            (364, (12, 31)),
            (365, (1, 1)),
            // 2000 and 2024 are leap years.
            (11_016, (2, 29)),
            (19_782, (2, 29)),
            (19_783, (3, 1)),
            // 20 October and 3 November 2024.
            (20_016, (10, 20)),
            (20_030, (11, 3)),
        ] {
            assert_eq!(month_and_day(days), date, "day {days}");
        }
    }

    #[test]
    fn bats_need_depth_and_deep_dark() {
        let mut room = Room {
            y: 62,
            ..Room::default()
        };
        near(share("bat", &room), 0.5);
        room.block = 2;
        near(share("bat", &room), 0.25);
        room.block = 4;
        assert_eq!(share("bat", &room), 0.0);
        room.block = 0;
        room.y = 63;
        assert_eq!(share("bat", &room), 0.0);
    }

    #[test]
    fn animals_need_grass_and_light() {
        for mob in ANIMALS {
            let mut room = pasture();
            assert_eq!(share(mob, &room), 1.0, "{mob}");
            room.block = 8;
            assert_eq!(share(mob, &room), 0.0, "{mob}");
            room.block = 15;
            room.below = STONE;
            assert_eq!(share(mob, &room), 0.0, "{mob}");
        }
    }

    #[test]
    fn animals_spawn_on_open_grass_at_midnight() {
        let mut open = Room {
            below: GRASS,
            sky: 15,
            darkening: 11,
            day_time: 18_000,
            ..Room::default()
        };
        for thunder in [false, true] {
            open.thunder = thunder;
            for mob in ANIMALS.into_iter().chain(["rabbit"]) {
                assert_eq!(share(mob, &open), 1.0, "{mob}");
            }
        }
    }

    #[test]
    fn ocelots_need_height_and_green_ground() {
        let mut room = Room {
            y: 63,
            ..Room::default()
        };
        for below in [GRASS, "minecraft:jungle_leaves"] {
            room.below = below;
            near(share("ocelot", &room), 2.0 / 3.0);
        }
        for bad in blocked(&room) {
            assert_eq!(share("ocelot", &bad), 0.0);
        }
        room.y = 62;
        assert_eq!(share("ocelot", &room), 0.0);
        room.y = 63;
        room.below = STONE;
        assert_eq!(share("ocelot", &room), 0.0);
    }

    #[test]
    fn other_mobs_go_by_their_category() {
        let dark = Room::default();
        let green = pasture();
        assert_eq!(share("husk", &dark), 1.0);
        assert_eq!(share("husk", &green), 0.0);
        assert_eq!(share("rabbit", &dark), 0.0);
        assert_eq!(share("rabbit", &green), 1.0);
        for room in [&dark, &green] {
            assert_eq!(share("villager", room), 1.0);
        }
        for bad in blocked(&dark) {
            assert_eq!(share("villager", &bad), 0.0);
        }
    }

    #[test]
    fn every_rule_needs_room() {
        // A place where each of these may spawn when nothing is in the way.
        let dark = Room {
            y: 30,
            slime_chunk: true,
            ..Room::default()
        };
        let others = [
            "blaze",
            "silverfish",
            "zombified_piglin",
            "magma_cube",
            "ghast",
            "slime",
            "bat",
        ];
        let cases = MONSTERS
            .iter()
            .chain(&others)
            .map(|mob| (mob, dark.clone()))
            .chain(ANIMALS.iter().map(|mob| (mob, pasture())));
        for (mob, room) in cases {
            assert!(share(mob, &room) > 0.0, "{mob}");
            for bad in blocked(&room) {
                assert_eq!(share(mob, &bad), 0.0, "{mob}");
            }
        }
    }

    #[test]
    fn the_mods_own_mobs_follow_the_games() {
        let mut rng = XorShift64::new(3);
        let mut lit = Room {
            block: 12,
            ..Room::default()
        };
        let dark = Room::default();
        for mob in ["skeleton", "wither_skeleton", "zombie", "zombie_villager"] {
            let kind = format!("oxidized_shards:spawned_{mob}");
            assert_eq!(vanilla(&kind), format!("minecraft:{mob}"));
            assert!(may_spawn(&kind, 4, &dark, &mut rng));
            assert!(!may_spawn(&kind, 4, &lit, &mut rng));
        }
        let blaze = "oxidized_shards:spawned_blaze";
        assert!(may_spawn(blaze, 4, &lit, &mut rng));
        lit.block = 13;
        assert!(!may_spawn(blaze, 4, &lit, &mut rng));
    }

    #[test]
    fn tier_5_needs_only_room() {
        let mut rng = XorShift64::new(5);
        let bright = Room {
            sky: 15,
            block: 15,
            peaceful: true,
            player: Some(1.0),
            ..Room::default()
        };
        for mob in ["zombie", "cow", "silverfish", "ghast", "slime", "bat"] {
            let kind = format!("minecraft:{mob}");
            for tier in 1..=4 {
                assert!(!may_spawn(&kind, tier, &bright, &mut rng), "{mob} {tier}");
            }
            assert!(may_spawn(&kind, 5, &bright, &mut rng), "{mob}");
            for bad in blocked(&bright) {
                assert!(!may_spawn(&kind, 5, &bad, &mut rng), "{mob}");
            }
        }
    }

    #[test]
    fn light_is_read_only_when_it_matters() {
        let mut rng = XorShift64::new(5);
        let room = Room::default();
        assert!(may_spawn("minecraft:zombie", 5, &room, &mut rng));
        for bad in blocked(&room) {
            may_spawn("minecraft:zombie", 4, &bad, &mut rng);
            assert_eq!(bad.light_reads.get(), 0);
        }
        may_spawn("minecraft:cow", 4, &room, &mut rng);
        assert_eq!(room.light_reads.get(), 0);
        may_spawn("minecraft:zombie", 4, &room, &mut rng);
        assert!(room.light_reads.get() > 0);
    }

    #[test]
    fn slimes_come_in_three_sizes() {
        let mut rng = XorShift64::new(11);
        assert_eq!(box_of("minecraft:cow", 0.9, 1.4, &mut rng), (0.9, 1.4));
        assert_eq!(slime_size("minecraft:cow", 0.9), None);
        for kind in ["minecraft:slime", "minecraft:magma_cube"] {
            let mut seen = [0; 3];
            for _ in 0..900 {
                let (width, height) = box_of(kind, 0.52, 0.52, &mut rng);
                assert_eq!(width, height);
                let size = [0.52, 1.04, 2.08].iter().position(|&s| s == width);
                let size = size.expect("one of the three sizes");
                assert_eq!(slime_size(kind, width), Some(1 << size));
                seen[size] += 1;
            }
            assert!(seen.iter().all(|&n| n > 200), "{seen:?}");
        }
    }

    #[test]
    fn the_moon_wanes_and_waxes_in_eight_days() {
        let lit = [1.0, 0.75, 0.5, 0.25, 0.0, 0.25, 0.5, 0.75, 1.0];
        for (day, expected) in (0..).zip(lit) {
            assert_eq!(moon_fullness(day * DAY), expected);
            assert_eq!(moon_fullness(day * DAY + DAY - 1), expected);
        }
    }
}
