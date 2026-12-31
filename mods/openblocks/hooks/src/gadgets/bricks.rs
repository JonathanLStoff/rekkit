//! The bricks inside each player. The number stays with the player until they die, as `Bricks` in
//! the compound the original called `Bowels`.

use mod_api::*;
use ox::gadgets::bricks::{dropped, path, scared as left_after};

const BOWELS: &str = "Bowels";
const BRICKS: &str = "Bricks";
const SOUND: &str = "openblocks:best.feature.ever.fart";
const ACHIEVEMENT: &str = "openblocks:dropped_brick";
const STATISTIC: &str = "openblocks:dropped";
/// The ticks in which nobody can pick a dropped brick up.
const DELAY: u32 = 20;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    if let Err(error) = r.register_custom_stat(STATISTIC) {
        log::error!("{STATISTIC} is no statistic: {error}");
    }
}

pub fn count(host: &dyn ServerHost, player: PlayerRef) -> i32 {
    let data = player.persistent_data(host).unwrap_or_default();
    let Some(Tag::Compound(bowels)) = data.get(&BOWELS.into()) else {
        return 0;
    };
    match bowels.get(&BRICKS.into()) {
        Some(&Tag::Int(bricks)) => bricks.max(0),
        _ => 0,
    }
}

pub fn set(host: &mut dyn ServerHost, player: PlayerRef, bricks: i32) {
    let mut data = player.persistent_data(&*host).unwrap_or_default();
    let mut bowels = Compound::default();
    bowels.insert(BRICKS.into(), Tag::Int(bricks));
    data.insert(BOWELS.into(), Tag::Compound(bowels));
    if let Err(error) = player.set_persistent_data(host, data) {
        log::error!("a player's bricks were not saved: {error:?}");
    }
}

pub fn living_drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Option<()> {
    let player = host.player(event.player?)?;
    // 1.7.10 asks for a player's drops only without this rule. The bricks are gone all the same:
    // who comes back is a new player.
    if keeps_inventory(&*host) {
        return None;
    }
    let bricks = dropped(count(&*host, player));
    if bricks == 0 {
        return None;
    }
    let brick = host.item_key(&Identifier::parse("minecraft:brick").ok()?)?;
    let level = host.level(host.dimension())?;
    let (at, speed) = way_out(&*host, level, player)?;
    let brick = ItemDrop::new(ItemStack::of(brick), at, speed, 0);
    event.drops.extend(std::iter::repeat_n(brick, bricks));
    None
}

fn keeps_inventory(host: &dyn ServerHost) -> bool {
    let rule = host.game_rule("minecraft:keep_inventory");
    matches!(rule, Ok(GameRuleValue::Bool(true)))
}

/// Where a brick starts from and how fast.
fn way_out(host: &dyn Host, level: LevelRef, player: PlayerRef) -> Option<([f64; 3], [f64; 3])> {
    let feet = player.entity().position(host)?;
    let [yaw, _] = player.entity().rotation(host)?;
    let (way, speed) = path(yaw);
    let [x, y, z] = way;
    let behind = [feet[0] + x, feet[1] + y, feet[2] + z];
    // The original moves it there and a wall stops it.
    let free = level.line_of_sight(host, feet, behind) == Some(true);
    Some((if free { behind } else { feet }, speed))
}

/// `onPlayerScared`: the player pressed the key.
pub fn scared(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let level = player.level(&*host)?;
    let feet = player.entity().position(&*host)?;
    level.play_sound(host, SOUND, feet, SoundSource::Players, 1.0, 1.0);

    let had = count(&*host, player);
    let left = left_after(player.is_creative(&*host)?, had)?;
    let brick = host.item_key(&Identifier::parse("minecraft:brick").ok()?)?;
    let ([x, y, z], speed) = way_out(&*host, level, player)?;
    let dropped = level.spawn_item(host, x, y, z, ItemStack::of(brick), DELAY);
    dropped.ok()??.set_velocity(host, speed);
    if left != had {
        set(host, player, left);
    }
    player.award_advancement(host, &Identifier::parse(ACHIEVEMENT).ok()?, None);
    player.award_stat(host, StatType::Custom, STATISTIC, 1);
    None
}
