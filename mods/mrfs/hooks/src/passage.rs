use crate::{fields, network, projector_screen, security};
use mod_api::*;
use mrfs::access::{AccessType, Right};
use mrfs::field::FieldKind;
use rekkit_hooks::Game;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};

pub const DAMAGE_TYPE: &str = "mrfs:force_field";
const PROJECTOR_LINK_SLOT: usize = 0;
const BLOCKED_DAMAGE: u32 = 20;
const BLOCKED_WARNING: &str = "Force field: no access, you cannot pass.";
const PASSING_WARNING: &str = "Force field: access granted, passing hurts.";
pub const TOUCH_PERIOD: u64 = 10;
pub const MAX_BOXES: usize = 64;
pub const REACH: f64 = 2.0;
pub const TOUCH_GROW: f64 = 0.05;
const MOB_REACH: f64 = 64.0;

pub type Cell = [i32; 3];
pub type Boxed = [f64; 6];

#[derive(Default)]
struct PlayerState {
    exclusions: Vec<Boxed>,
    place: Option<(EntityRef, LevelRef)>,
    last_hit: u64,
}

type Shown = (u128, LevelRef, Vec<Boxed>);

static MIRROR: Mutex<Option<Shown>> = Mutex::new(None);

static PASSABLE: OwnerAttachmentType<Vec<Boxed>> = OwnerAttachmentType::new(
    "mrfs",
    "passable",
    Vec::new,
    AttachmentCodec {
        encode: |boxes| {
            let mut nbt = Compound::default();
            let corners = boxes.iter().flatten().map(|at| *at as i32).collect();
            nbt.insert("boxes".into(), Tag::IntArray(corners));
            Ok(nbt)
        },
        decode: |nbt| {
            let Some(Tag::IntArray(corners)) = nbt.get(&"boxes".into()) else {
                return Err(AttachmentError::Decode);
            };
            Ok(corners
                .as_chunks::<6>()
                .0
                .iter()
                .map(|b| std::array::from_fn(|i| f64::from(b[i])))
                .collect())
        },
    },
);

pub fn client_tick(host: &mut dyn ClientHost) {
    let mut mirror = match MIRROR.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    let Some(player) = host.local_player() else {
        *mirror = None;
        return;
    };
    let uuid = player.uuid();
    let Some(level) = player.entity().level(&*host) else {
        return;
    };
    let boxes = PASSABLE
        .key()
        .get_existing(host, Holder::Player(uuid))
        .ok()
        .flatten()
        .unwrap_or_default();
    let now = Some((uuid, level, boxes));
    if *mirror != now {
        if let Some((_, _, boxes)) = &now
            && let Err(error) = host.set_collision_exclusions(boxes)
        {
            log::warn!("mrfs: field boxes refused: {error:?}");
            return;
        }
        *mirror = now;
    }
}

static TICK: AtomicU64 = AtomicU64::new(0);
static STATES: OnceLock<Mutex<HashMap<u128, PlayerState>>> = OnceLock::new();
static MOB_HITS: OnceLock<Mutex<HashMap<EntityRef, u64>>> = OnceLock::new();

fn states() -> MutexGuard<'static, HashMap<u128, PlayerState>> {
    let map = STATES.get_or_init(|| Mutex::new(HashMap::new()));
    match map.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

fn mob_hits() -> MutexGuard<'static, HashMap<EntityRef, u64>> {
    let map = MOB_HITS.get_or_init(|| Mutex::new(HashMap::new()));
    match map.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

fn station_of(game: &Game, access: AccessType, pos: [i32; 3]) -> Option<i32> {
    let link = match access {
        AccessType::Projector => security::linked(game, pos)?,
        _ => {
            let items = game.item_slots(pos);
            let stack = items.get(PROJECTOR_LINK_SLOT)?.as_ref()?;
            let capacitor = network::card_target(&game.stack(stack))?;
            let capacitor_pos = network::find(game, capacitor)?;
            security::linked(game, capacitor_pos)?
        }
    };
    i32::try_from(link).ok()
}

pub fn may_pass(game: &mut Game, projector: i32, player: u128) -> bool {
    let Some(pos) = network::find(game, projector) else {
        return false;
    };
    let access = game
        .native_with_mod_block_entity(pos, |entity| {
            AccessType::from_index(
                u8::try_from(network::int(&entity.nbt, projector_screen::ACCESS)).unwrap_or(0),
            )
        })
        .unwrap_or_default();
    match access {
        AccessType::Admin => game.is_creative(),
        AccessType::Everyone => true,
        AccessType::Capacitor | AccessType::Projector => {
            let Some(station) = station_of(game, access, pos) else {
                return false;
            };
            security::may(game, station, player, Right::Ffb)
        }
    }
}

pub fn server_tick(host: &mut dyn ServerHost, phase: &ServerTickPhase) {
    if !matches!(phase, ServerTickPhase::ServerTickEnd { .. }) {
        return;
    }
    let now = TICK.fetch_add(1, Ordering::Relaxed) + 1;
    let players = host.players().server_players();
    for player in players {
        let entity = player.entity();
        let uuid = player.uuid();
        let (Some(level), Some([low, high])) = (entity.level(&*host), entity.bounding_box(host))
        else {
            continue;
        };
        let boxed = [low[0], low[1], low[2], high[0], high[1], high[2]];
        let (lo, hi) = near_cells(boxed);
        let mut game = Game::at(host, level);
        game.player = Some(uuid);
        let mut answers: HashMap<i32, bool> = HashMap::new();
        let mut cells: Vec<(Cell, FieldKind, bool)> = Vec::new();
        let wide = if fields::any(&game) { hi[0] } else { lo[0] - 1 };
        for x in lo[0]..=wide {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    let cell = [x, y, z];
                    let name = game.native_block(cell);
                    if !fields::is_field(&name) {
                        continue;
                    }
                    let kind_name = if name == fields::CAMO {
                        Some("default".to_string())
                    } else {
                        game.native_block_property(cell, "kind")
                    };
                    let Some(kind) = kind_name.as_deref().and_then(kind_of) else {
                        continue;
                    };
                    let passes = match fields::owner(&game, cell) {
                        Some(projector) => *answers
                            .entry(projector)
                            .or_insert_with(|| may_pass(&mut game, projector, uuid)),
                        None => false,
                    };
                    cells.push((cell, kind, passes));
                }
            }
        }
        let passable: Vec<Cell> = cells.iter().filter(|c| c.2).map(|c| c.0).collect();
        let damage_of = |body: Boxed| {
            let grown_box = grown(body);
            let mut damage = 0;
            for (cell, kind, passes) in &cells {
                if touches(*cell, grown_box) {
                    damage = damage.max(kind.touch_damage(true, *passes));
                }
            }
            damage
        };
        let damage = damage_of(boxed);
        let boxes = passable_boxes(&passable);
        let next = {
            let mut map = states();
            let state = map.entry(uuid).or_default();
            if state.place != Some((entity, level)) {
                state.place = Some((entity, level));
                state.exclusions = Vec::new();
            }
            boxes.filter(|next| changed(&state.exclusions, next))
        };
        let applied = next.filter(|next| {
            entity.set_collision_exclusions(game.host, next).is_ok()
                && PASSABLE.set(game.host, uuid, next.clone()).is_ok()
        });
        let hit = {
            let mut map = states();
            let state = map.entry(uuid).or_default();
            if let Some(next) = applied {
                state.exclusions = next;
            }
            if damage > 0 && touch_due(state.last_hit, now) {
                state.last_hit = now;
                true
            } else {
                false
            }
        };
        if hit {
            game.native_chat(if damage >= BLOCKED_DAMAGE {
                BLOCKED_WARNING
            } else {
                PASSING_WARNING
            });
            entity.hurt(game.host, DAMAGE_TYPE, damage as f32, None, None);
        }
        if !fields::any(&game) {
            continue;
        }
        let search = [
            boxed[0] - MOB_REACH,
            boxed[1] - MOB_REACH,
            boxed[2] - MOB_REACH,
            boxed[3] + MOB_REACH,
            boxed[4] + MOB_REACH,
            boxed[5] + MOB_REACH,
        ];
        let mobs = level
            .entities_in(
                &*game.host,
                [search[0], search[1], search[2]],
                [search[3], search[4], search[5]],
            )
            .unwrap_or_default();
        let mut hits: Vec<(EntityRef, i32)> = Vec::new();
        {
            let mut map = mob_hits();
            for mob in mobs {
                if mob == entity || game.host.living(mob).is_none() {
                    continue;
                }
                let Some([mob_low, mob_high]) = mob.bounding_box(&*game.host) else {
                    continue;
                };
                let mob_damage = mob_touch_damage(
                    &game,
                    [
                        mob_low[0],
                        mob_low[1],
                        mob_low[2],
                        mob_high[0],
                        mob_high[1],
                        mob_high[2],
                    ],
                );
                let last = map.get(&mob).copied().unwrap_or(0);
                if mob_damage > 0 && touch_due(last, now) {
                    map.insert(mob, now);
                    hits.push((mob, mob_damage as i32));
                }
            }
        }
        for (mob, mob_damage) in hits {
            mob.hurt(game.host, DAMAGE_TYPE, mob_damage as f32, None, None);
        }
    }
    mob_hits().retain(|_, last| now.saturating_sub(*last) < TOUCH_PERIOD);
}

fn kind_at(game: &Game, cell: Cell) -> Option<FieldKind> {
    let name = game.native_block(cell);
    if !fields::is_field(&name) {
        return None;
    }
    if name == fields::CAMO {
        return Some(FieldKind::Default);
    }
    kind_of(game.native_block_property(cell, "kind")?.as_str())
}

fn mob_touch_damage(game: &Game, body: Boxed) -> u32 {
    let around = grown(body);
    let low = [0, 1, 2].map(|axis| around[axis].floor() as i32);
    let high = [3, 4, 5].map(|axis| around[axis].floor() as i32);
    let mut damage = 0;
    for x in low[0]..=high[0] {
        for y in low[1]..=high[1] {
            for z in low[2]..=high[2] {
                let cell = [x, y, z];
                if let Some(kind) = kind_at(game, cell).filter(|_| touches(cell, around)) {
                    damage = damage.max(kind.touch_damage(false, false));
                }
            }
        }
    }
    damage
}

fn kind_of(name: &str) -> Option<FieldKind> {
    match name {
        "camouflage" => Some(FieldKind::Camouflage),
        "default" => Some(FieldKind::Default),
        "zapper" => Some(FieldKind::Zapper),
        "area" => Some(FieldKind::Area),
        "containment" => Some(FieldKind::Containment),
        _ => None,
    }
}

pub fn touch_due(last_hit: u64, now: u64) -> bool {
    now.saturating_sub(last_hit) >= TOUCH_PERIOD
}

pub fn grown(player: Boxed) -> Boxed {
    [
        player[0] - TOUCH_GROW,
        player[1] - TOUCH_GROW,
        player[2] - TOUCH_GROW,
        player[3] + TOUCH_GROW,
        player[4] + TOUCH_GROW,
        player[5] + TOUCH_GROW,
    ]
}

fn touches(cell: Cell, other: Boxed) -> bool {
    let x = f64::from(cell[0]);
    let y = f64::from(cell[1]);
    let z = f64::from(cell[2]);
    x < other[3]
        && x + 1.0 > other[0]
        && y < other[4]
        && y + 1.0 > other[1]
        && z < other[5]
        && z + 1.0 > other[2]
}

pub fn near_cells(player: Boxed) -> (Cell, Cell) {
    let lo = [
        (player[0] - REACH).floor() as i32,
        (player[1] - REACH).floor() as i32,
        (player[2] - REACH).floor() as i32,
    ];
    let hi = [
        (player[3] + REACH).floor() as i32,
        (player[4] + REACH).floor() as i32,
        (player[5] + REACH).floor() as i32,
    ];
    (lo, hi)
}

pub fn passable_boxes(cells: &[Cell]) -> Option<Vec<Boxed>> {
    let mut sorted = cells.to_vec();
    sorted.sort_unstable_by_key(|c| (c[2], c[1], c[0]));
    let mut runs: Vec<(Cell, i32)> = Vec::new();
    for cell in sorted {
        match runs.last_mut() {
            Some((start, len))
                if start[1] == cell[1] && start[2] == cell[2] && start[0] + *len == cell[0] =>
            {
                *len += 1;
            }
            _ => runs.push((cell, 1)),
        }
    }
    let mut merged: Vec<(Cell, i32, i32)> = Vec::new();
    for (start, len) in runs {
        match merged.iter_mut().find(|(s, l, h)| {
            s[0] == start[0] && s[2] == start[2] && *l == len && s[1] + *h == start[1]
        }) {
            Some((_, _, high)) => *high += 1,
            None => merged.push((start, len, 1)),
        }
    }
    if merged.len() > MAX_BOXES {
        return None;
    }
    Some(
        merged
            .into_iter()
            .map(|(s, len, high)| {
                let x = f64::from(s[0]);
                let y = f64::from(s[1]);
                let z = f64::from(s[2]);
                [x, y, z, x + f64::from(len), y + f64::from(high), z + 1.0]
            })
            .collect(),
    )
}

pub fn changed(previous: &[Boxed], next: &[Boxed]) -> bool {
    previous != next
}
