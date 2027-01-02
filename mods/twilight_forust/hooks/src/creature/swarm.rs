use super::animals::roll;
use mod_api::*;
use rekkit_hooks::Game;

const DATA: &str = "data";
const SWARM: &str = "twilight_forust:swarm_spider";
const DRUID: &str = "twilight_forust:skeleton_druid";

#[derive(Default, Clone)]
struct Spawned {
    done: bool,
}

static SPAWNED: AttachmentType<Spawned> = AttachmentType {
    namespace: "twilight_forust",
    name: "swarm_spawned",
    default: Spawned::default,
    codec: Some(AttachmentCodec {
        encode: |state| {
            let mut nbt = Compound::default();
            let text = if state.done { "1" } else { "0" };
            nbt.insert(DATA.into(), Tag::String(text.into()));
            Ok(nbt)
        },
        decode: |nbt| {
            let done = match nbt.get(&DATA.into()) {
                Some(Tag::String(text)) => text.to_string_lossy() == "1",
                _ => false,
            };
            Ok(Spawned { done })
        },
    }),
    copy_on_death: false,
    sync: false,
};

fn mark(host: &mut dyn ServerHost, id: u32) {
    if let Err(error) = SPAWNED.set(host, Holder::Entity(id), Spawned { done: true }) {
        log::error!("twilight_forust: a swarm spider spawn flag was not saved: {error:?}");
    }
}

pub(super) fn first_tick(host: &mut dyn ServerHost, id: u32) {
    let state = SPAWNED
        .get_existing(host, Holder::Entity(id))
        .ok()
        .flatten()
        .unwrap_or_default();
    if state.done {
        return;
    }
    mark(host, id);
    let Some(entity) = host.entity(id) else {
        return;
    };
    let (Some(pos), Some(level)) = (entity.position(&*host), entity.level(&*host)) else {
        return;
    };
    let now = Game::at(host, level).game_time();
    let count = 1 + roll(now as u64 ^ u64::from(id), 2);
    for _ in 0..count {
        let child = match level.spawn_mob(host, SWARM, pos, SpawnReason::Natural) {
            Some(child) => Some(child),
            None => level.spawn_mob(host, SWARM, pos, SpawnReason::Natural),
        };
        if let Some(child) = child {
            mark(host, child.id());
        }
    }
}

pub(super) fn king_first_tick(host: &mut dyn ServerHost, id: u32) {
    let state = SPAWNED
        .get_existing(host, Holder::Entity(id))
        .ok()
        .flatten()
        .unwrap_or_default();
    if state.done {
        return;
    }
    mark(host, id);
    let Some(entity) = host.entity(id) else {
        return;
    };
    let (Some(pos), Some(level)) = (entity.position(&*host), entity.level(&*host)) else {
        return;
    };
    let Some(rider) = level.spawn_mob(host, DRUID, pos, SpawnReason::Natural) else {
        return;
    };
    if let Some(rider) = host.entity(rider.id()) {
        rider.start_riding(host, entity, true);
    }
}
