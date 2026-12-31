use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use blood_rust::demon::hoard;
use blood_rust::demon::mobs_a::CALL;
use mod_api::*;
use rekkit_hooks::Game;

use super::demon_placer::{Kept, keep, kept};
use super::{config, demon};

pub(super) const ALARM: &str = "Alarm";

const ENLIST_EVERY: i32 = 20;

const RUSH: f64 = 2.0;

type Key = (String, [i32; 3]);

static HOARDS: Mutex<Option<HashMap<Key, HashSet<u128>>>> = Mutex::new(None);

fn key(level: LevelRef, portal: [i32; 3]) -> Key {
    (level.dimension_id().to_owned(), portal)
}

fn enlist(key: Key, demon: u128) {
    if let Ok(mut hoards) = HOARDS.lock() {
        hoards
            .get_or_insert_with(Default::default)
            .entry(key)
            .or_default()
            .insert(demon);
    }
}

fn leave(key: &Key, demon: u128) {
    if let Ok(mut hoards) = HOARDS.lock()
        && let Some(hoards) = hoards.as_mut()
        && let Some(hoard) = hoards.get_mut(key)
    {
        hoard.remove(&demon);
        if hoard.is_empty() {
            hoards.remove(key);
        }
    }
}

pub(super) fn forget() {
    if let Ok(mut hoards) = HOARDS.lock() {
        *hoards = None;
    }
}

fn members(host: &dyn ServerHost, level: LevelRef, key: &Key) -> Vec<EntityRef> {
    let hoard: Vec<u128> = HOARDS.lock().map_or_else(
        |_| Vec::new(),
        |hoards| {
            hoards
                .as_ref()
                .and_then(|hoards| hoards.get(key))
                .map(|hoard| hoard.iter().copied().collect())
                .unwrap_or_default()
        },
    );
    hoard
        .into_iter()
        .filter_map(|demon| host.entity_by_uuid(EntityUuid(demon)))
        .filter(|demon| demon.level(host) == Some(level))
        .collect()
}

pub(super) fn tick(host: &mut dyn ServerHost, grunt: EntityRef) {
    let fallen = host
        .living(grunt)
        .and_then(|living| living.health(host))
        .is_some_and(|health| health <= 0.0);
    if !fallen
        && grunt
            .tick_count(host)
            .is_none_or(|ticks| ticks % ENLIST_EVERY != 1)
    {
        return;
    }
    let kept = kept(host, grunt.id());
    let (Some(portal), Some(level), Some(uuid)) =
        (kept.portal, grunt.level(host), grunt.uuid(host))
    else {
        return;
    };
    if fallen || kept.owner.is_some() {
        leave(&key(level, portal), uuid);
    } else {
        enlist(key(level, portal), uuid);
        demon::provoke(grunt.id());
    }
    if fallen {
        demon::calm(grunt.id());
    }
}

pub(super) fn send(
    host: &mut dyn ServerHost,
    level: LevelRef,
    portal: [i32; 3],
    kind: &str,
    at: [i32; 3],
) -> bool {
    let key = key(level, portal);
    let size = HOARDS.lock().map_or(usize::MAX, |hoards| {
        hoards
            .as_ref()
            .and_then(|hoards| hoards.get(&key))
            .map_or(0, HashSet::len)
    });
    let loaded = Game::new(&mut *host).is_some_and(|game| game.is_loaded(at));
    if !loaded || !hoard::has_room(size, &config::get()) {
        return false;
    }
    let spawned = host
        .summon(&key.0, kind, at.map(f64::from), Compound::default())
        .and_then(|body| host.entity(body));
    let Some(grunt) = spawned else {
        return false;
    };
    let new = Kept {
        no_crystal: true,
        portal: Some(portal),
        ..kept(host, grunt.id())
    };
    keep(host, grunt.id(), new);
    demon::provoke(grunt.id());
    if let Some(uuid) = grunt.uuid(host) {
        enlist(key, uuid);
    }
    true
}

pub(super) fn alarm(host: &mut dyn ServerHost, hurt: EntityRef, enemy: EntityRef) {
    let kept = kept(host, hurt.id());
    let (Some(portal), None) = (kept.portal, &kept.owner) else {
        return;
    };
    let (Some(level), Some(at), Some(to)) =
        (hurt.level(host), hurt.position(host), enemy.position(host))
    else {
        return;
    };
    let Some(entity) = host.block_entity(level, portal) else {
        return;
    };
    let mut bell = Compound::default();
    bell.insert(ALARM.into(), Tag::Byte(1));
    if let Err(error) = entity.merge_data(host, bell) {
        log::warn!("blood_rust: demon portal at {portal:?} heard no alarm: {error:?}");
    }
    for member in members(host, level, &key(level, portal)) {
        let distant = member
            .position(host)
            .is_some_and(|from| demon::far(from, at) > CALL);
        if distant
            && let Some(mob) = host.mob(member)
            && mob.target(host).is_none()
        {
            mob.move_to(host, to, RUSH);
        }
    }
}

pub(super) fn follow(
    host: &mut dyn ServerHost,
    level: LevelRef,
    portal: [i32; 3],
    target: [i32; 3],
) {
    let old = key(level, portal);
    for member in members(host, level, &old) {
        let new = Kept {
            portal: Some(target),
            ..kept(host, member.id())
        };
        keep(host, member.id(), new);
    }
    if let Ok(mut hoards) = HOARDS.lock()
        && let Some(hoards) = hoards.as_mut()
        && let Some(hoard) = hoards.remove(&old)
    {
        hoards.insert(key(level, target), hoard);
    }
}

pub(super) fn disband(host: &mut dyn ServerHost, level: LevelRef, portal: [i32; 3]) {
    let key = key(level, portal);
    for member in members(host, level, &key) {
        if kept(host, member.id()).owner.is_none() {
            demon::calm(member.id());
            member.discard(host);
        }
    }
    if let Ok(mut hoards) = HOARDS.lock()
        && let Some(hoards) = hoards.as_mut()
    {
        hoards.remove(&key);
    }
}
