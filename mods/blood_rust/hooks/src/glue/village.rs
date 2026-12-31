use std::sync::OnceLock;

use blood_rust::demon::building::Schematic;
use blood_rust::demon::road::Grid;
use blood_rust::demon::village::{PLACE_PER_TICK, Placement, Village};
use blood_rust::world::{Act, Owner, View};
use mod_api::*;
use rekkit_hooks::{Game, machine};

use super::demon_placer::kept;
use super::{acts, config, demon, hoard};

const PORTAL: &str = "blood_rust:demon_portal";
const CHEST: &str = "blood_rust:demon_chest";
const KEY: &str = "Village";
const GRID: &str = "Grid";
const LOOT: &str = "blood_rust:chests/demon_village";

const LINK: &str = "Portal";

const SIZED: &str = "Sized";

const NOTIFY: f64 = 50.0;

const SCHEMATICS: [&str; 14] = [
    include_str!("../../../content/data/blood_rust/village_building/ampitheter.json"),
    include_str!("../../../content/data/blood_rust/village_building/lavalight.json"),
    include_str!("../../../content/data/blood_rust/village_building/medfarm1.json"),
    include_str!("../../../content/data/blood_rust/village_building/medforge1.json"),
    include_str!("../../../content/data/blood_rust/village_building/medhouse1.json"),
    include_str!("../../../content/data/blood_rust/village_building/medmossyforge.json"),
    include_str!("../../../content/data/blood_rust/village_building/mossycellar1.json"),
    include_str!("../../../content/data/blood_rust/village_building/mossygourdhouse1.json"),
    include_str!("../../../content/data/blood_rust/village_building/mossytheatre.json"),
    include_str!("../../../content/data/blood_rust/village_building/quickdemonstructure1.json"),
    include_str!("../../../content/data/blood_rust/village_building/smallhouse1.json"),
    include_str!("../../../content/data/blood_rust/village_building/smallhouse2.json"),
    include_str!("../../../content/data/blood_rust/village_building/smallmossytower1.json"),
    include_str!("../../../content/data/blood_rust/village_building/smalltower1.json"),
];

const MAX_SAVED: u32 = 64;

type Queues = Vec<([i32; 3], Vec<Placement>)>;

static QUEUES: AttachmentType<Queues> = AttachmentType {
    namespace: "blood_rust",
    name: "village_queues",
    default: Queues::new,
    codec: Some(AttachmentCodec {
        encode: |queues| {
            let mut nbt = Compound::default();
            machine::store(&mut nbt, queues);
            Ok(nbt)
        },
        decode: |nbt| machine::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

fn chunk_of(pos: [i32; 3]) -> Holder {
    Holder::Chunk([pos[0] >> 4, pos[2] >> 4])
}

fn next_blocks(
    host: &mut dyn ServerHost,
    portal: [i32; 3],
    from: usize,
) -> Result<Option<(Vec<Placement>, usize)>, AttachmentError> {
    let chunk = chunk_of(portal);
    if !QUEUES.with_decoded(host, chunk, |queues| queues.is_some())? {
        QUEUES.get_existing(host, chunk)?;
    }
    QUEUES.with_decoded(host, chunk, |queues| {
        let (_, queue) = queues?.iter().find(|(at, _)| *at == portal)?;
        let next = queue.iter().skip(from).take(PLACE_PER_TICK).cloned();
        Some((next.collect(), queue.len()))
    })
}

fn keep_queue(
    host: &mut dyn ServerHost,
    portal: [i32; 3],
    queue: Vec<Placement>,
) -> Result<(), AttachmentError> {
    let chunk = chunk_of(portal);
    let mut queues = QUEUES.get_existing(host, chunk)?.unwrap_or_default();
    queues.retain(|(at, _)| *at != portal);
    if !queue.is_empty() {
        queues.push((portal, queue));
    }
    if queues.is_empty() {
        QUEUES.remove(host, chunk).map(|_| ())
    } else {
        QUEUES.set(host, chunk, queues)
    }
}

static BUILDINGS: OnceLock<Vec<Schematic>> = OnceLock::new();

fn buildings(host: &dyn ServerHost) -> Vec<Schematic> {
    let mut all: Vec<Schematic> = SCHEMATICS
        .iter()
        .filter_map(|text| read_building("shipped", text.as_bytes()))
        .collect();
    let files = host.data_files();
    let saved = ConfigPath::new(super::schematic::FOLDER)
        .ok()
        .and_then(|folder| files.list(&folder, None, MAX_SAVED).ok())
        .unwrap_or_default();
    for entry in saved {
        let name = format!("{}/{}", super::schematic::FOLDER, entry.name);
        let bytes = ConfigPath::new(&name)
            .ok()
            .filter(|_| name.ends_with(".json"))
            .and_then(|path| files.read(&path).ok());
        all.extend(bytes.and_then(|bytes| read_building(&name, &bytes)));
    }
    all
}

fn read_building(name: &str, bytes: &[u8]) -> Option<Schematic> {
    let schematic: Schematic = ::serde_json::from_slice(bytes)
        .map_err(|error| log::warn!("blood_rust: village building {name}: {error}"))
        .ok()?;
    if !schematic.fits() {
        log::warn!("blood_rust: village building {name}: empty or too large");
        return None;
    }
    Some(schematic)
}

fn join(host: &mut dyn ServerHost, level: LevelRef, placed: &[[i32; 3]]) {
    for &pos in placed {
        let old = level.block_state(&*host, pos);
        let Some(new) = level.update_from_neighbour_shapes(host, pos) else {
            continue;
        };

        if Some(new) != old && new.block().id(&*host) != "minecraft:air" {
            let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
            let _ = level.set_block(host, pos, new, flags);
        }
    }
}

pub(super) fn open_portal(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    owner: Owner,
) -> bool {
    save(&Village::opened_by(owner)).is_some_and(|data| place_portal(host, level, pos, &data))
}

fn save(village: &Village) -> Option<Compound> {
    let bytes = ::serde_json::to_vec(village)
        .map_err(|error| log::error!("blood_rust: demon village not saved: {error}"))
        .ok()?;
    let mut data = Compound::default();
    data.insert(KEY.into(), Tag::ByteArray(bytes));
    data.insert(GRID.into(), Tag::IntArray(village.grid.to_ints()));
    Some(data)
}

fn load(data: &Compound, pos: [i32; 3]) -> Option<Village> {
    let (Some(Tag::ByteArray(bytes)), Some(Tag::IntArray(cells))) =
        (data.get(&KEY.into()), data.get(&GRID.into()))
    else {
        return None;
    };
    let mut village: Village = ::serde_json::from_slice(bytes)
        .map_err(|error| log::warn!("blood_rust: demon portal at {pos:?}: {error}"))
        .ok()?;
    village.grid = Grid::from_ints(cells);
    Some(village)
}

fn place_portal(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    data: &Compound,
) -> bool {
    let loaded = Game::new(&mut *host).is_some_and(|game| game.is_loaded(pos));
    if !loaded {
        return false;
    }
    acts::carry_out(
        &mut *host,
        level,
        vec![Act::Set {
            pos,
            id: PORTAL.to_string(),
        }],
    );
    host.block_entity(level, pos)
        .is_some_and(|entity| entity.replace_data(host, data.clone()).is_ok())
}

fn fill_chest(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: &str,
    portal: [i32; 3],
) {
    let ours = state.starts_with(CHEST);
    if !ours && !state.starts_with("minecraft:chest[") {
        return;
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let filled = if ours {
        let mut link = Compound::default();
        link.insert(LINK.into(), Tag::IntArray(portal.to_vec()));
        if entity.merge_data(host, link).is_err() {
            log::warn!("blood_rust: village chest at {pos:?} is not linked to its portal");
        }
        entity.set_loot_table(host, LOOT, 0).is_ok()
    } else {
        let mut data = Compound::default();
        data.insert("LootTable".into(), Tag::String(LOOT.into()));
        entity.replace_data(host, data).is_ok()
    };
    if !filled {
        log::warn!("blood_rust: village chest at {pos:?} stays empty");
    }
}

fn notify(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(game) = Game::new(host) else {
        return;
    };
    let level = game.level;
    let Some(data) = game
        .host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(&*game.host))
    else {
        return;
    };
    let Some(Tag::IntArray(link)) = data.get(&LINK.into()) else {
        return;
    };
    let Ok(portal) = <[i32; 3]>::try_from(link.to_vec()) else {
        return;
    };
    if !game.is_loaded(portal) || game.native_block(portal) != PORTAL {
        return;
    }
    let at = pos.map(f64::from);
    let near = level
        .entities_in(game.host, at.map(|v| v - NOTIFY), at.map(|v| v + NOTIFY))
        .unwrap_or_default();
    for entity in near {
        let grunt = entity
            .kind(game.host)
            .map(|kind| kind.id(game.host))
            .unwrap_or_default()
            .starts_with("blood_rust:minor_demon_grunt");
        let close = grunt
            && entity.position(game.host).is_some_and(|to| {
                (0..3).map(|a| (to[a] - at[a]).powi(2)).sum::<f64>() <= NOTIFY * NOTIFY
            });
        if !close {
            continue;
        }
        let kept = kept(game.host, entity.id());
        if kept.owner.is_some() || kept.portal.is_some_and(|own| own != portal) {
            continue;
        }
        if let Some(mob) = game.host.mob(entity)
            && mob.target(game.host).is_none()
        {
            demon::call(entity.id(), at);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("demon_portal")
        .blocks(&["demon_portal"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, PortalBlock) {
        log::error!("{PORTAL}: {error:?}");
    }
    let chest = r.block_key(CHEST);
    let entity = r
        .block_entity_type("demon_chest")
        .blocks(&["demon_chest"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, ChestBlock) {
        log::error!("{CHEST}: {error:?}");
    }

    r.block_container(
        &chest,
        ModContainer {
            slots: 27,
            faces: std::array::from_fn(|_| (0..27).collect()),
            inputs: (0..27).collect(),
            outputs: (0..27).collect(),
            menu: Some("blood_rust:generic_9x3".into()),
        },
    );
}

struct ChestBlock;

#[mod_api::horizon_part]
impl BlockPart for ChestBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let quarter = (event.context.yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3;
        let facing = ["north", "east", "south", "west"][((quarter + 2) & 3) as usize];
        event.state.with(&states, "facing", facing).ok().map(Some)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        notify(host, event.click.pos);
        None
    }

    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        notify(host, event.pos);
        None
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ChestBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, _: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let fresh = event
            .entity
            .nbt
            .insert(SIZED.into(), Tag::Byte(1))
            .is_none();
        *event.reply = if fresh {
            BlockEntityTickReply::Changed
        } else {
            BlockEntityTickReply::Unchanged
        };
    }
}

struct PortalBlock;

#[mod_api::horizon_part]
impl BlockPart for PortalBlock {
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        if let Some(level) = Game::new(&mut *host).map(|game| game.level) {
            hoard::disband(host, level, event.pos);
        }
        None
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PortalBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(game) = Game::new(host) else {
            return;
        };
        if game.native_block(pos) != PORTAL {
            return;
        }
        let level = game.level;

        let Some(mut village) = load(&event.entity.nbt, pos) else {
            return;
        };
        if event.entity.nbt.remove(&hoard::ALARM.into()).is_some() {
            village.alarm();
        }
        let mut length = 0;
        if let Some(from) = village.built {
            match next_blocks(&mut *game.host, pos, from) {
                Ok(Some((next, all))) if !next.is_empty() => {
                    village.queue = next.into();
                    length = all;
                }
                Ok(_) => village.built = None,
                Err(error) => {
                    log::error!("blood_rust: demon portal at {pos:?}: {error:?}");
                    return;
                }
            }
        }
        let waiting = village.queue.len();
        let config = config::get();
        let buildings = BUILDINGS.get_or_init(|| buildings(&*game.host));
        {
            let mut view = acts::view(&mut *game.host, level);
            village.tick(&mut view, &config, buildings, pos);
        }
        for (at, radius) in std::mem::take(&mut village.blasts) {
            let _ = level.explode(
                game.host,
                None,
                at,
                radius,
                false,
                ExplosionInteraction::None,
                ExplosionSettings::default(),
            );
        }

        let owner = village.owner.unwrap_or(Owner(0));
        if let Some(target) = village
            .move_to
            .take()
            .filter(|&at| acts::view(&mut *game.host, level).may_change(owner, at))
        {
            match save(&village) {
                Some(data) if place_portal(&mut *game.host, level, target, &data) => {
                    hoard::follow(&mut *game.host, level, pos, target);
                    acts::carry_out(
                        &mut *game.host,
                        level,
                        vec![Act::Set {
                            pos,
                            id: "minecraft:air".to_string(),
                        }],
                    );
                    return;
                }
                _ => {
                    log::warn!("blood_rust: demon portal at {pos:?} could not move to {target:?}")
                }
            }
        }
        let mut placements = Vec::new();
        let mut placed = Vec::new();
        let mut chests = Vec::new();
        for _ in 0..PLACE_PER_TICK {
            if !village
                .queue
                .front()
                .is_some_and(|next| game.is_loaded(next.pos))
            {
                break;
            }
            if let Some(next) = village.queue.pop_front() {
                if next.pos == pos
                    || !acts::view(&mut *game.host, level).may_change(owner, next.pos)
                {
                    continue;
                }
                if next.state.contains("chest") {
                    chests.push((next.pos, next.state.clone()));
                }
                placed.push(next.pos);
                placements.push(Act::Set {
                    pos: next.pos,
                    id: next.state,
                });
            }
        }
        acts::carry_out(&mut *game.host, level, placements);
        if let Some((kind, at, cost)) = village.horde.take()
            && hoard::send(&mut *game.host, level, pos, kind, at)
        {
            village.horde_sent(&config, cost);
        }
        join(&mut *game.host, level, &placed);
        for (at, state) in chests {
            fill_chest(&mut *game.host, level, at, &state, pos);
        }
        if let Some(from) = village.built {
            let from = from + waiting - village.queue.len();
            village.queue.clear();
            village.built = (from < length).then_some(from);
            if village.built.is_none()
                && let Err(error) = keep_queue(&mut *game.host, pos, Vec::new())
            {
                log::warn!("blood_rust: demon portal at {pos:?}: {error:?}");
            }
        } else if !village.queue.is_empty() {
            let rest = village.queue.iter().cloned().collect();
            match keep_queue(&mut *game.host, pos, rest) {
                Ok(()) => {
                    village.queue.clear();
                    village.built = Some(0);
                }
                Err(error) => log::warn!("blood_rust: demon portal at {pos:?}: {error:?}"),
            }
        }
        if let Some(data) = save(&village) {
            for (key, tag) in data {
                event.entity.nbt.insert(key, tag);
            }
            *event.reply = BlockEntityTickReply::Changed;
        }
    }
}
