//! What the sonic glasses show (`SoundEventsManager`, `SoundIconRegistry`): an icon for each sound,
//! at its place, that fades once the sound is over.
//!
//! The original's table has the sound names of Minecraft 1.7.10; [`icon`] finds the row for the
//! names of today.

/// The most sounds shown at once; the original had no bound.
pub const MOST: usize = 256;

/// How far from the eyes a sound may start and still get an icon, in blocks. The original had no
/// bound; the game hums wherever chunks are loaded.
pub const FARTHEST: f64 = 64.0;

/// Whether a sound that starts at `at` gets an icon.
pub fn is_near(at: [f64; 3], eye: [f64; 3]) -> bool {
    let square: f64 = (0..3).map(|i| (at[i] - eye[i]).powi(2)).sum();
    square <= FARTHEST * FARTHEST
}

/// How long a sound of pitch 1 is taken to play, in ticks. The engine does not say when a sound of
/// the game ends, as the original could ask.
const PLAYS: f32 = 20.0;
/// How long the icon of a sound of pitch 1 fades, in ticks.
const FADES: f32 = 20.0;

/// A picture of an icon, as large as `scale` says beside the others.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    pub sprite: &'static str,
    pub color: u32,
    pub scale: f64,
}

/// The pictures of an icon, the hindmost first.
pub type Icon = Vec<Layer>;

const WHITE: u32 = 0xff_ffff;
const RED: u32 = 0xff_0000;
const GREEN: u32 = 0x00_ff00;
const BLUE: u32 = 0x00_00ff;
const YELLOW: u32 = 0xff_ff00;
/// Today's flowing water is grey and coloured by its place; the original's was blue itself.
const WATER: u32 = 0x3f_76e4;

const FRAME: &str = "openblocks:item/sound_frame";
const GENERIC: &str = "openblocks:item/sound_generic";
const UNKNOWN: &str = "openblocks:item/sound_unknown";
const CLICK: &str = "openblocks:item/sound_click";
const FIZZ: &str = "openblocks:item/sound_fizz";
const LIQUID: &str = "openblocks:item/sound_liquid";
const NOTE: &str = "openblocks:item/sound_note";
const RAIN: &str = "openblocks:item/sound_rain";
const HOSTILE: &str = "openblocks:item/sound_mob_hostile";
const FRIENDLY: &str = "openblocks:item/sound_mob_friendly";
const HURT: &str = "openblocks:item/sound_mob_hurt";
const DEATH: &str = "openblocks:item/sound_mob_death";
const STRANGER: &str = "openblocks:item/sound_mob_unknown";
/// The game has no flat picture of a head any more: these two are the port's own.
const PLAYER: &str = "openblocks:item/sound_player";
const CREEPER: &str = "openblocks:item/sound_creeper";

const SHOVEL: &str = "minecraft:item/diamond_shovel";
const BOOTS: &str = "minecraft:item/diamond_boots";
const APPLE: &str = "minecraft:item/apple";
const ARROW: &str = "minecraft:item/arrow";
const POTATO: &str = "minecraft:item/baked_potato";
const BOW: &str = "minecraft:item/bow";
const PEARL: &str = "minecraft:item/ender_pearl";
const BOTTLE: &str = "minecraft:item/experience_bottle";
const ROCKET: &str = "minecraft:item/firework_rocket";
const LIGHTER: &str = "minecraft:item/flint_and_steel";
const MINECART: &str = "minecraft:item/minecart";
const DOOR: &str = "minecraft:item/oak_door";
const POTION: &str = "minecraft:item/potion";
const SPLASH: &str = "minecraft:item/splash_potion";
const BOOK: &str = "minecraft:item/writable_book";
const ANVIL: &str = "minecraft:block/anvil";
const CRACKS: &str = "minecraft:block/destroy_stage_5";
const FIRE: &str = "minecraft:block/fire_0";
const GLASS: &str = "minecraft:block/glass";
const LAVA: &str = "minecraft:block/lava_flow";
const PORTAL: &str = "minecraft:block/nether_portal";
const PLANKS: &str = "minecraft:block/oak_planks";
const PISTON: &str = "minecraft:block/piston_side";
const TNT: &str = "minecraft:block/tnt_side";
const WATER_FLOW: &str = "minecraft:block/water_flow";

const DIRT: &str = "minecraft:block/dirt";
const GRAVEL: &str = "minecraft:block/gravel";
const LADDER: &str = "minecraft:block/ladder";
const LOG: &str = "minecraft:block/oak_log_top";
const SAND: &str = "minecraft:block/sand";
const SNOW: &str = "minecraft:block/snow";
const STONE: &str = "minecraft:block/stone";
const WOOL: &str = "minecraft:block/white_wool";

const SINGLE: [&str; 48] = [
    FRAME, GENERIC, UNKNOWN, CLICK, FIZZ, LIQUID, NOTE, RAIN, HOSTILE, FRIENDLY, HURT, DEATH,
    STRANGER, PLAYER, CREEPER, SHOVEL, BOOTS, APPLE, ARROW, POTATO, BOW, PEARL, BOTTLE, ROCKET,
    LIGHTER, MINECART, DOOR, POTION, SPLASH, BOOK, ANVIL, CRACKS, FIRE, GLASS, LAVA, PORTAL,
    PLANKS, PISTON, TNT, WATER_FLOW, DIRT, GRAVEL, LADDER, LOG, SAND, SNOW, STONE, WOOL,
];

/// The original's records.
const DISCS: [(&str, &str); 12] = [
    ("13", "minecraft:item/music_disc_13"),
    ("11", "minecraft:item/music_disc_11"),
    ("cat", "minecraft:item/music_disc_cat"),
    ("blocks", "minecraft:item/music_disc_blocks"),
    ("chirp", "minecraft:item/music_disc_chirp"),
    ("far", "minecraft:item/music_disc_far"),
    ("mall", "minecraft:item/music_disc_mall"),
    ("mellohi", "minecraft:item/music_disc_mellohi"),
    ("stal", "minecraft:item/music_disc_stal"),
    ("strad", "minecraft:item/music_disc_strad"),
    ("ward", "minecraft:item/music_disc_ward"),
    ("wait", "minecraft:item/music_disc_wait"),
];

/// Every picture an icon may have.
pub fn sprites() -> impl Iterator<Item = &'static str> {
    let discs = DISCS.into_iter().map(|(_, sprite)| sprite);
    SINGLE.into_iter().chain(discs)
}

fn plain(sprite: &'static str, color: u32) -> Icon {
    vec![Layer {
        sprite,
        color,
        scale: 1.0,
    }]
}

/// `inner` small in a frame, which lies in front.
fn framed(mut inner: Icon, frame: u32) -> Icon {
    for layer in &mut inner {
        layer.scale *= 0.6;
    }
    inner.extend(plain(FRAME, frame));
    inner
}

fn framed_picture(sprite: &'static str, frame: u32) -> Icon {
    framed(plain(sprite, WHITE), frame)
}

/// Both in a frame, `back` behind `front`.
fn framed_pair(mut back: Icon, front: Icon, frame: u32) -> Icon {
    back.extend(front);
    framed(back, frame)
}

/// The icon of the sound `id`, as `minecraft:block.grass.step`.
pub fn icon(id: &str) -> Icon {
    let (space, path) = id.split_once(':').unwrap_or(("minecraft", id));
    let path: Vec<_> = path.split('.').collect();
    match space {
        "openblocks" => ours(&path),
        "minecraft" => the_games(&path),
        _ => None,
    }
    .unwrap_or_else(|| plain(UNKNOWN, WHITE))
}

fn ours(path: &[&str]) -> Option<Icon> {
    Some(match path {
        ["elevator", ..] => framed_picture(PEARL, WHITE),
        ["luggage", "eat", "item"] => framed_picture(APPLE, WHITE),
        ["luggage", "eat", "food"] => framed_picture(POTATO, WHITE),
        ["crayon", "place"] => framed_picture(BOOK, WHITE),
        _ => plain(GENERIC, WHITE),
    })
}

fn the_games(path: &[&str]) -> Option<Icon> {
    Some(match path {
        ["weather", "rain", ..] => plain(RAIN, BLUE),
        ["entity", "lightning_bolt", "thunder"] => plain(GENERIC, WHITE),
        ["music_disc", disc] => {
            let (_, sprite) = DISCS.into_iter().find(|(name, _)| name == disc)?;
            framed_picture(sprite, BLUE)
        }
        ["ui", "button", "click"] => plain(CLICK, WHITE),
        ["item", rest @ ..] => item(rest)?,
        ["block", block, what, ..] => self::block(block, what)?,
        ["entity", entity, what, ..] => self::entity(entity, what)?,
        _ => return None,
    })
}

fn item(path: &[&str]) -> Option<Icon> {
    Some(match path {
        ["flintandsteel" | "firecharge", "use"] => framed_picture(LIGHTER, RED),
        _ => return None,
    })
}

fn block(block: &str, what: &str) -> Option<Icon> {
    let icon = match (block, what) {
        ("fire", "ambient") => framed_picture(FIRE, RED),
        (_, "extinguish" | "burnout") => plain(FIZZ, WHITE),
        ("lava", "pop") => plain(LIQUID, RED),
        ("lava", _) => framed_picture(LAVA, RED),
        ("water", _) => framed(plain(WATER_FLOW, WATER), BLUE),
        ("portal", _) => framed_picture(PORTAL, WHITE),
        ("note_block", note) => plain(NOTE, self::note(note)?),
        ("anvil", "land" | "use" | "destroy" | "place") => framed_picture(ANVIL, WHITE),
        ("piston", _) => framed_picture(PISTON, WHITE),
        (chest, "open" | "close" | "locked") if chest.ends_with("chest") => {
            framed_picture(PLANKS, WHITE)
        }
        (door, "open" | "close") if door.ends_with("door") || door.ends_with("fence_gate") => {
            framed_picture(DOOR, WHITE)
        }
        ("dispenser" | "lever" | "comparator", _) | (_, "click_on" | "click_off") => {
            plain(CLICK, WHITE)
        }
        (_, "break" | "place") => {
            framed_pair(plain(ground(block), WHITE), plain(SHOVEL, WHITE), YELLOW)
        }
        // A block that is being dug sounded like a step on it.
        (_, "hit" | "step" | "fall") => {
            framed_pair(plain(ground(block), WHITE), plain(BOOTS, WHITE), GREEN)
        }
        _ => return None,
    };
    Some(icon)
}

/// What the original shows for the ground of this name: it knew eight kinds.
fn ground(block: &str) -> &'static str {
    let has = |parts: &[&str]| parts.iter().any(|part| block.contains(part));
    if has(&["wool", "carpet"]) {
        WOOL
    } else if has(&["ladder"]) {
        LADDER
    } else if has(&["gravel"]) {
        GRAVEL
    } else if has(&["snow"]) {
        SNOW
    } else if has(&["wood", "bamboo", "stem", "bookshelf", "sign"]) {
        LOG
    } else if has(&[
        "grass", "crop", "moss", "roots", "leaves", "vine", "mud", "lily",
    ]) {
        DIRT
    } else if block == "sand" || has(&["suspicious_sand", "soul_s"]) {
        SAND
    } else {
        STONE
    }
}

/// The original's notes; the instruments that came later have none.
fn note(instrument: &str) -> Option<u32> {
    Some(match instrument {
        "bass" => BLUE,
        "guitar" => YELLOW,
        "basedrum" => 0x00_ffff,
        "harp" => RED,
        "hat" => GREEN,
        "pling" => 0xff_00ff,
        "snare" => WHITE,
        _ => return None,
    })
}

fn entity(entity: &str, what: &str) -> Option<Icon> {
    let icon = match (entity, what) {
        ("generic", "explode") => framed_picture(TNT, WHITE),
        ("generic", "extinguish_fire") => plain(FIZZ, WHITE),
        ("generic", "eat") | ("player", "burp") => framed_picture(POTATO, WHITE),
        ("generic", "drink") => framed_picture(POTION, WHITE),
        ("generic", "splash") => framed_picture(GLASS, WHITE),
        ("tnt", "primed") => framed_picture(TNT, RED),
        ("splash_potion" | "lingering_potion", "break") => framed_picture(SPLASH, WHITE),
        ("firework_rocket", _) => framed_picture(ROCKET, RED),
        ("player", "levelup") | ("experience_orb", "pickup") => framed_picture(BOTTLE, WHITE),
        ("item", "pickup") => plain(CLICK, WHITE),
        ("item", "break") => framed_picture(CRACKS, WHITE),
        ("arrow", "shoot") | (_, "throw") => framed_picture(BOW, WHITE),
        ("arrow", _) => framed_picture(ARROW, WHITE),
        ("minecart", _) => framed_picture(MINECART, WHITE),
        ("creeper", "primed") => framed_picture(CREEPER, GREEN),
        ("player", _) => being(PLAYER, true, what),
        ("hostile", _) => being(HOSTILE, false, what),
        ("generic", _) => being(FRIENDLY, false, what),
        ("item_frame" | "painting" | "armor_stand" | "boat" | "fishing_bobber" | "lead", _) => {
            return None;
        }
        _ => mob(entity, what),
    };
    Some(icon)
}

/// `game.player`, `game.hostile` and `game.neutral`: a sound of no certain mob.
fn being(back: &'static str, player: bool, what: &str) -> Icon {
    let sign = match what {
        // The original's player dies with the picture of one who is hurt.
        "death" if !player => DEATH,
        "hurt" | "death" | "big_fall" | "small_fall" => HURT,
        _ => return framed_picture(back, WHITE),
    };
    framed_pair(plain(back, WHITE), framed_picture(sign, WHITE), RED)
}

/// A mob's own sound: its picture in the first colour of its egg, in a frame of the second.
fn mob(name: &str, what: &str) -> Icon {
    let (picture, inner, frame) = egg(name).unwrap_or((STRANGER, WHITE, WHITE));
    let picture = match what {
        "hurt" => HURT,
        "death" => DEATH,
        _ => picture,
    };
    framed(plain(picture, inner), frame)
}

/// The wither and the iron golem had no egg, so they are strangers. The dragon and the cat have the
/// magma cube's: the original names its number for them.
fn egg(name: &str) -> Option<(&'static str, u32, u32)> {
    Some(match name {
        "blaze" => (HOSTILE, 0xf6_b201, 0xff_f87e),
        "creeper" => (HOSTILE, 0x0d_a70b, 0x00_0000),
        "magma_cube" | "ender_dragon" => (HOSTILE, 0x34_0000, 0xfc_fc00),
        "silverfish" => (HOSTILE, 0x6e_6e6e, 0x30_3030),
        "skeleton" => (HOSTILE, 0xc1_c1c1, 0x49_4949),
        "slime" => (HOSTILE, 0x51_a03e, 0x7e_bf6e),
        "spider" => (HOSTILE, 0x34_2d27, 0xa8_0e0e),
        "zombie" => (HOSTILE, 0x00_afaf, 0x79_9c65),
        "enderman" => (HOSTILE, 0x16_1616, 0x00_0000),
        "ghast" => (HOSTILE, 0xf9_f9f9, 0xbc_bcbc),
        "witch" => (HOSTILE, 0x34_0000, 0x51_a03e),
        "bat" => (FRIENDLY, 0x4c_3e30, 0x0f_0f0f),
        "cat" | "ocelot" => (FRIENDLY, 0x34_0000, 0xfc_fc00),
        "chicken" => (FRIENDLY, 0xa1_a1a1, 0xff_0000),
        "cow" => (FRIENDLY, 0x44_3626, 0xa1_a1a1),
        "horse" => (FRIENDLY, 0xc0_9e7d, 0xee_e500),
        "pig" => (FRIENDLY, 0xf0_a5a2, 0xdb_635f),
        "sheep" => (FRIENDLY, 0xe7_e7e7, 0xff_b5b5),
        "villager" => (FRIENDLY, 0x56_3c33, 0xbd_8b72),
        "zombified_piglin" => (FRIENDLY, 0xea_9393, 0x4c_7129),
        "wolf" => (FRIENDLY, 0xd7_d3d3, 0xce_af96),
        _ => return None,
    })
}

/// A sound that was heard.
#[derive(Debug, Clone, PartialEq)]
pub struct Heard {
    /// The engine's number for the sound.
    pub instance: u64,
    pub icon: Icon,
    pub at: [f64; 3],
    /// Half the width of the icon.
    pub size: f64,
    plays: i32,
    fades: i32,
    faded: i32,
}

impl Heard {
    pub fn new(instance: u64, icon: Icon, at: [f64; 3], volume: f32, pitch: f32) -> Self {
        let pitch = if pitch.is_finite() {
            pitch.clamp(0.0, 16.0)
        } else {
            1.0
        };
        Self {
            instance,
            icon,
            at,
            size: f64::from(volume.max(0.0)).ln_1p(),
            plays: (PLAYS / pitch.max(0.5)) as i32,
            fades: (FADES * pitch) as i32,
            faded: 0,
        }
    }

    /// The engine says that it still plays, or plays again, and where.
    pub fn plays_on(&mut self, at: [f64; 3]) {
        self.at = at;
        self.faded = 0;
        self.plays = self.plays.max(PLAYS as i32);
    }

    /// One tick later: whether it is still to be seen.
    pub fn tick(&mut self) -> bool {
        if self.plays > 0 {
            self.plays -= 1;
        } else {
            self.faded += 1;
        }
        self.faded <= self.fades
    }

    pub fn alpha(&self, partial: f64) -> f64 {
        let gone = (f64::from(self.faded) + partial) / f64::from(self.fades.max(1));
        (1.0 - gone).clamp(0.0, 1.0)
    }
}

/// The four corners of a square that faces a viewer who looks along `yaw` and `pitch` (in degrees):
/// top left, bottom left, bottom right, top right.
pub fn facing(at: [f64; 3], half: f64, yaw: f64, pitch: f64) -> [[f64; 3]; 4] {
    let (sin_yaw, cos_yaw) = yaw.to_radians().sin_cos();
    let (sin_pitch, cos_pitch) = pitch.to_radians().sin_cos();
    let right = [-cos_yaw, 0.0, -sin_yaw];
    let up = [-sin_yaw * sin_pitch, cos_pitch, cos_yaw * sin_pitch];
    [(-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (1.0, 1.0)].map(|(across, high)| {
        std::array::from_fn(|i| at[i] + half * (across * right[i] + high * up[i]))
    })
}

/// The way someone looks along `yaw` and `pitch` (in degrees).
pub fn ahead(yaw: f64, pitch: f64) -> [f64; 3] {
    let (sin_yaw, cos_yaw) = yaw.to_radians().sin_cos();
    let (sin_pitch, cos_pitch) = pitch.to_radians().sin_cos();
    [-sin_yaw * cos_pitch, -sin_pitch, cos_yaw * cos_pitch]
}

/// How the glasses darken the world (`dimWorld`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Dim {
    Not,
    /// One colour, as 0xAARRGGBB.
    Flat(u32),
    /// The picture of obsidian, this opaque.
    Picture(f64),
}

pub fn dim(opacity: f64, picture: bool) -> Dim {
    if opacity.is_nan() || opacity <= 0.0 {
        Dim::Not
    } else if picture {
        Dim::Picture(opacity.min(1.0))
    } else if opacity >= 1.0 {
        Dim::Flat(0xff00_0000)
    } else {
        Dim::Flat(((opacity * 255.0) as u32) << 24 | 0x16_1321)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_starts_with_an_icon_up_to_64_blocks_away() {
        let eye = [10.0, 64.0, -20.0];
        assert!(is_near([74.0, 64.0, -20.0], eye));
        assert!(!is_near([74.1, 64.0, -20.0], eye));
        assert!(!is_near([58.0, 64.0, 28.0], eye));
        assert!(!is_near([10.0, 129.0, -20.0], eye));
    }

    fn pictures(id: &str) -> Vec<&'static str> {
        icon(id).iter().map(|layer| layer.sprite).collect()
    }

    #[test]
    fn steps_and_digging_show_the_ground() {
        assert_eq!(pictures("minecraft:block.grass.step"), [DIRT, BOOTS, FRAME]);
        assert_eq!(
            pictures("minecraft:block.wool.break"),
            [WOOL, SHOVEL, FRAME]
        );
        assert_eq!(
            pictures("minecraft:block.deepslate.place"),
            [STONE, SHOVEL, FRAME]
        );
        assert_eq!(ground("sand"), SAND);
        assert_eq!(ground("sandstone"), STONE);
        let step = icon("minecraft:block.stone.step");
        assert_eq!(
            step.iter().map(|layer| layer.scale).collect::<Vec<_>>(),
            [0.6, 0.6, 1.0]
        );
        assert_eq!(step[2].color, GREEN);
    }

    #[test]
    fn mobs_have_their_eggs_colours() {
        let zombie = icon("minecraft:entity.zombie.ambient");
        assert_eq!(
            zombie[0],
            Layer {
                sprite: HOSTILE,
                color: 0x00_afaf,
                scale: 0.6
            }
        );
        assert_eq!(zombie[1].color, 0x79_9c65);
        assert_eq!(pictures("minecraft:entity.pig.death"), [DEATH, FRAME]);
        assert_eq!(
            pictures("minecraft:entity.allay.ambient"),
            [STRANGER, FRAME]
        );
        assert_eq!(egg("cat"), Some((FRIENDLY, 0x34_0000, 0xfc_fc00)));
    }

    #[test]
    fn what_is_not_in_the_table_is_unknown() {
        for id in [
            "minecraft:music.game",
            "other:thing",
            "minecraft:",
            "",
            "minecraft:block",
        ] {
            assert_eq!(pictures(id), [UNKNOWN]);
        }
        assert_eq!(pictures("openblocks:beartrap.open"), [GENERIC]);
        assert_eq!(pictures("openblocks:elevator.activate"), [PEARL, FRAME]);
    }

    #[test]
    fn someone_hurt_is_a_picture_in_a_picture() {
        let hurt = icon("minecraft:entity.player.hurt");
        let scales: Vec<_> = hurt
            .iter()
            .map(|layer| (layer.scale * 100.0).round())
            .collect();
        assert_eq!(
            pictures("minecraft:entity.player.hurt"),
            [PLAYER, HURT, FRAME, FRAME]
        );
        assert_eq!(scales, [60.0, 36.0, 60.0, 100.0]);
        assert_eq!(pictures("minecraft:entity.player.death")[1], HURT);
    }

    #[test]
    fn every_picture_is_listed_once() {
        let mut all: Vec<_> = sprites().collect();
        let ids = [
            "block.fire.ambient",
            "block.lava.pop",
            "block.water.ambient",
            "block.anvil.land",
            "block.note_block.harp",
            "music_disc.cat",
            "entity.generic.explode",
            "item.flintandsteel.use",
            "block.chest.open",
            "block.wooden_door.open",
            "entity.creeper.primed",
            "weather.rain",
        ];
        for id in ids {
            assert!(
                pictures(id).iter().all(|sprite| all.contains(sprite)),
                "{id}"
            );
            assert_ne!(pictures(id), [UNKNOWN], "{id}");
        }
        let count = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), count);
    }

    #[test]
    fn an_icon_fades_once_its_sound_is_over() {
        let mut heard = Heard::new(1, Vec::new(), [0.0; 3], 1.0, 1.0);
        assert!((heard.size - 0.693).abs() < 0.001);
        assert!((0..20).all(|_| heard.tick()) && heard.alpha(0.0) == 1.0);
        assert!((0..10).all(|_| heard.tick()));
        assert!((heard.alpha(0.0) - 0.5).abs() < 1e-9);
        let mut on = heard.clone();
        on.plays_on([1.0; 3]);
        assert_eq!((on.alpha(0.0), on.at), (1.0, [1.0; 3]));
        assert!((0..10).all(|_| heard.tick()) && !heard.tick());
    }

    #[test]
    fn a_square_faces_its_viewer() {
        // Looking south, the right hand is in the west.
        let [top_left, _, bottom_right, _] = facing([0.0; 3], 1.0, 0.0, 0.0);
        let near = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9);
        assert!(near(top_left, [1.0, 1.0, 0.0]) && near(bottom_right, [-1.0, -1.0, 0.0]));
        assert!(near(ahead(0.0, 0.0), [0.0, 0.0, 1.0]) && near(ahead(0.0, 90.0), [0.0, -1.0, 0.0]));
        let [.., top_right] = facing([0.0; 3], 1.0, 0.0, 90.0);
        assert!(near(top_right, [-1.0, 0.0, 1.0]));
    }

    #[test]
    fn the_world_is_dimmed_as_the_settings_say() {
        assert_eq!(dim(0.0, true), Dim::Not);
        assert_eq!(dim(0.95, true), Dim::Picture(0.95));
        assert_eq!(dim(2.0, false), Dim::Flat(0xff00_0000));
        assert_eq!(dim(0.5, false), Dim::Flat(0x7f16_1321));
    }
}
