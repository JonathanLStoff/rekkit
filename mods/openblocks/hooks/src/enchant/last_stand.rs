//! Last Stand. In the middle of a hit the game shows a player's health and no more, so armour and
//! experience are looked up at the start of each of their ticks, and a save is paid for at the
//! next one. The hit is made harmless at once, before a totem or a death is thought of.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::enchant::last_stand::{Hit, ID, SAVED, save};
use ox::transport::elevator_teleport::{level_of, points};

const PLAYER: &str = "minecraft:player";
const ARMOUR: [EquipmentSlot; 4] = [
    EquipmentSlot::Head,
    EquipmentSlot::Chest,
    EquipmentSlot::Legs,
    EquipmentSlot::Feet,
];

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

#[derive(Clone, Copy, Debug)]
struct Wearer {
    levels: u32,
    /// All the experience they have, less what they owe.
    points: i32,
    owed: i32,
    saved: bool,
}

static WEARERS: Mutex<BTreeMap<u32, Wearer>> = Mutex::new(BTreeMap::new());

fn wearers() -> MutexGuard<'static, BTreeMap<u32, Wearer>> {
    WEARERS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn player_tick_pre(host: &mut dyn ServerHost, player: PlayerRef) {
    if player.entity().is_alive(&*host) == Some(false) {
        return;
    }
    settle(host, player);
    let wearer = look(&*host, player);
    if let Some(wearer) = wearer {
        wearers().insert(player.entity().id(), wearer);
    }
}

fn look(host: &dyn Host, player: PlayerRef) -> Option<Wearer> {
    let living = host.living(player.entity())?;
    let levels = ARMOUR
        .into_iter()
        .filter_map(|slot| living.enchantment_level(host, slot, ID))
        .sum::<u32>();
    if levels == 0 {
        return None;
    }
    let experience = player.experience(host)?;
    Some(Wearer {
        levels,
        points: points(experience.level, experience.progress),
        owed: 0,
        saved: false,
    })
}

/// Takes what a save cost: also before a leave, or it would have been free. Who died after it in the
/// same tick pays when they are back, and never more than they have.
pub fn settle(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let body = player.entity();
    let wearer = wearers().remove(&body.id())?;
    if wearer.owed > 0 {
        let experience = player.experience(&*host)?;
        let had = points(experience.level, experience.progress);
        let (level, into) = level_of(had.saturating_sub(wearer.owed));
        if !player.set_experience_levels(host, level) || !player.set_experience_points(host, into) {
            log::error!("Last Stand could not take {} points", wearer.owed);
        }
    }
    let living = host.living(body)?;
    let health = living.health(&*host)?;
    if wearer.saved && health > 0.0 && health < SAVED {
        living.set_health(host, SAVED);
    }
    Some(())
}

pub fn server_stopped() {
    wearers().clear();
}

pub fn living_damage_pre(
    level: &mut dyn LevelRandomHost,
    event: &mut LivingDamagePreEvent<'_>,
) -> Option<()> {
    if event.kind != PLAYER {
        return None;
    }
    let mut wearers = wearers();
    let wearer = wearers.get_mut(&(event.entity as u32))?;
    let victim = level.hit()?.victim()?;
    let health = victim.health()?;
    let hit = Hit {
        damage: event.container.new_damage(),
        // The health of one saved a moment ago is not set yet.
        health: if wearer.saved {
            health.max(SAVED)
        } else {
            health
        },
        absorption: victim.absorption()?,
    };
    let save = save(hit, wearer.levels, wearer.points)?;
    wearer.points -= save.points;
    wearer.owed += save.points;
    wearer.saved = true;
    event.container.set_new_damage(save.damage);
    Some(())
}
