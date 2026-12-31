use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::enchant::pranks::mobs::{
    CREEPER, CREEPERS, MOUNT_REACH, SQUID, SQUID_NAMES, around, creeper_at, is_mount, riders_packet,
};

use crate::enchant::registry::Actions;

pub const PRANKS: Actions = &[("squid", squid), ("mount", mount), ("creepers", creepers)];

const RIDERS: &str = "minecraft:set_passengers";

static HATS: Mutex<BTreeMap<u128, EntityRef>> = Mutex::new(BTreeMap::new());

fn hats() -> MutexGuard<'static, BTreeMap<u128, EntityRef>> {
    HATS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn server_stopped() {
    hats().clear();
}

pub(super) fn near(host: &dyn ServerHost, player: PlayerRef, reach: f64) -> Vec<EntityRef> {
    let body = player.entity();
    let found = body.level(host).and_then(|level| {
        let [low, high] = around(body.bounding_box(host)?, reach);
        level.entities_in(host, low, high)
    });
    let mut found = found.unwrap_or_default();
    found.retain(|&one| host.mob(one).is_some() && one.is_alive(host) != Some(false));
    found
}

pub(super) fn kind(host: &dyn ServerHost, entity: EntityRef) -> Option<String> {
    Some(entity.kind(host)?.id(host).to_string())
}

pub(super) fn below(host: &mut dyn ServerHost, level: LevelRef, bound: usize) -> Option<usize> {
    let drawn = level.with_random(host, |random| random.next_int_bound(bound as i32).ok());
    Some(drawn.flatten()? as usize)
}

fn squid(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    if hat(&*host, player.uuid()).is_some() {
        return false;
    }
    put_on(host, player).is_some()
}

fn hat(host: &dyn ServerHost, player: u128) -> Option<EntityRef> {
    let squid = hats().get(&player).copied()?;
    lives(host, squid).then_some(squid)
}

fn lives(host: &dyn ServerHost, entity: EntityRef) -> bool {
    host.entity_is_valid(entity) && entity.is_alive(host) != Some(false)
}

fn put_on(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let level = player.level(&*host)?;
    let at = seat(&*host, player)?;
    let name = SQUID_NAMES[below(host, level, SQUID_NAMES.len())?];
    let id = host.summon(level.dimension_id(), SQUID, at, Compound::default())?;
    let squid = host.entity(id)?;
    if let Err(error) = squid.set_custom_name(host, Some(Text::literal(name))) {
        log::warn!("a squid has no name: {error:?}");
    }
    hats().insert(player.uuid(), squid);
    Some(())
}

fn seat(host: &dyn ServerHost, player: PlayerRef) -> Option<[f64; 3]> {
    let body = player.entity();
    let [x, _, z] = body.position(host)?;
    let [_, [_, top, _]] = body.bounding_box(host)?;
    Some([x, top, z])
}

pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    let all: Vec<_> = hats().iter().map(|(&uuid, &squid)| (uuid, squid)).collect();
    for (uuid, squid) in all {
        let there = |entity: EntityRef, host: &dyn ServerHost| {
            let is_in = entity.level(host);
            is_in.is_some_and(|at| at.dimension() == level.dimension())
        };
        if lives(&*host, squid) && !there(squid, &*host) {
            continue;
        }
        let player = host.player(uuid);
        let wearer = player.filter(|player| {
            let body = player.entity();
            lives(&*host, squid)
                && body.is_alive(&*host) == Some(true)
                && body.spectator(&*host) != Some(true)
                && there(body, &*host)
        });
        let moved = wearer.and_then(|player| {
            let at = seat(&*host, player)?;
            squid.teleport_to(host, at, None).then_some(())
        });
        if moved.is_some() {
            squid.set_velocity(host, [0.0; 3]);
            squid.reset_fall_distance(host);
        } else {
            take_off(host, uuid, player, squid);
        }
    }
}

fn take_off(host: &mut dyn ServerHost, uuid: u128, player: Option<PlayerRef>, squid: EntityRef) {
    hats().remove(&uuid);
    let Some(player) = player else {
        return;
    };
    for viewer in squid.trackers(&*host).unwrap_or_default() {
        tell(host, viewer, player, &[]);
    }
}

pub fn player_start_tracking(host: &mut dyn ServerHost, event: &PlayerStartTrackingEvent<'_>) {
    let ridden = hats().iter().find_map(|(&uuid, &squid)| {
        (squid.id() == event.entity || uuid == event.uuid).then_some((uuid, squid))
    });
    let Some((uuid, squid)) = ridden else {
        return;
    };
    if let (Some(viewer), Some(player)) = (host.player(event.player), host.player(uuid)) {
        tell(host, viewer, player, &[squid.id()]);
    }
}

fn tell(host: &mut dyn ServerHost, viewer: PlayerRef, player: PlayerRef, riders: &[u32]) {
    let Ok(id) = Identifier::parse(RIDERS) else {
        return;
    };
    let body = riders_packet(player.entity().id(), riders);
    let sent = host.player_send_packet(viewer, ClientboundPlayPacket::new(id, body));
    if let Err(error) = sent {
        log::debug!("a player is not told of a squid: {error:?}");
    }
}

fn mount(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    ride(host, player).is_some()
}

fn ride(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let mut mounts = near(&*host, player, MOUNT_REACH);
    mounts.retain(|&one| kind(&*host, one).is_some_and(|kind| is_mount(&kind)));
    if mounts.is_empty() {
        return None;
    }
    let level = player.level(&*host)?;
    let chosen = mounts[below(host, level, mounts.len())?];
    let body = player.entity();
    let rides = body.vehicle(&*host) == Some(chosen);
    (rides || body.start_riding(host, chosen, true)).then_some(())
}

fn creepers(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let (Some(level), Some(at)) = (player.level(&*host), player.entity().position(&*host)) else {
        return false;
    };
    for _ in 0..CREEPERS {
        let drawn = level.with_random(host, |random| [(); 3].map(|()| random.next_float()));
        let mut nbt = Compound::default();
        nbt.insert("powered".into(), Tag::Byte(1));
        nbt.insert("ExplosionRadius".into(), Tag::Byte(0));
        let at = creeper_at(at, drawn.unwrap_or([0.5; 3]));
        if host
            .summon(level.dimension_id(), CREEPER, at, nbt)
            .is_none()
        {
            log::debug!("a creeper of a prank did not come");
        }
    }
    true
}
