//! The rest of a frost shard or a golem's dart in a block, as its client sees it.
//!
//! The engine does not tell a client that a thrown entity has no gravity, so the client's copy falls on by itself until
//! the server's next update puts it back. So the server keeps the place and the turn of the landing in a synced
//! attachment and the renderer draws the entity by them. The attachment too comes only with the entity's next
//! update: a message tells of the landing at once, and until that is here the client goes by the block its copy ran
//! into.

use crate::glue::net;
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tc::net::Message;

/// The game time a thrown entity came to rest, the place, and its yaw and pitch in degrees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rest {
    pub since: i64,
    pub at: [f64; 3],
    pub turn: [f64; 2],
}

const SINCE: &str = "thaumrust_3:rests_since";
/// The keys of the place, in a save and among an entity's render values.
const PLACE: [&str; 3] = [
    "thaumrust_3:rests_x",
    "thaumrust_3:rests_y",
    "thaumrust_3:rests_z",
];
const TURN: [&str; 2] = ["thaumrust_3:rests_yaw", "thaumrust_3:rests_pitch"];
const PLACE_LIGHT: &str = "thaumrust_3:rests_light";

impl Rest {
    pub fn save(&self) -> Compound {
        let mut nbt: Compound = [(SINCE.into(), Tag::Long(self.since))].into();
        let place = PLACE.into_iter().zip(self.at);
        for (key, value) in place.chain(TURN.into_iter().zip(self.turn)) {
            nbt.insert(key.into(), Tag::Double(value.to_bits()));
        }
        nbt
    }

    pub fn load(nbt: &Compound) -> Option<Self> {
        let Some(Tag::Long(since)) = nbt.get(&SINCE.into()) else {
            return None;
        };
        Some(Self {
            since: *since,
            at: doubles(PLACE, |key| nbt.get(&key.into()))?,
            turn: doubles(TURN, |key| nbt.get(&key.into()))?,
        })
    }

    /// Tells the renderer of the rest, for [`draw_at_rest`], [`lain`] and [`turn`].
    pub fn show(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) {
        values.set(SINCE, Tag::Long(self.since));
        for (key, c) in PLACE.into_iter().zip(self.at) {
            values.set(key, Tag::Double(c.to_bits()));
        }
        show_turn(self.turn, values);
        let Some(level) = entity.level(host) else {
            return;
        };
        let cell = self.at.map(|c| c.floor() as i32);
        let of = |layer| level.brightness(host, layer, cell);
        if let (Some(sky), Some(block)) = (of(LightLayer::Sky), of(LightLayer::Block)) {
            values.set(PLACE_LIGHT, Tag::Int(packed_light(sky, block)));
        }
    }
}

fn doubles<'a, const N: usize>(
    keys: [&str; N],
    get: impl Fn(&str) -> Option<&'a Tag>,
) -> Option<[f64; N]> {
    let mut all = [0.0; N];
    for (value, key) in all.iter_mut().zip(keys) {
        let Some(Tag::Double(bits)) = get(key) else {
            return None;
        };
        *value = f64::from_bits(*bits);
    }
    Some(all)
}

/// The last step: to the hit point, less 0.05 so that the entity shows.
pub fn landing(from: [f64; 3], hit: [f64; 3]) -> [f64; 3] {
    let way: [f64; 3] = std::array::from_fn(|i| hit[i] - from[i]);
    let far = way.iter().map(|c| c * c).sum::<f64>().sqrt();
    if far <= 0.05 {
        return [0.0; 3];
    }
    way.map(|c| c * (1.0 - 0.05 / far))
}

/// The yaw and pitch, in degrees, of a motion.
pub fn direction(v: [f64; 3]) -> [f64; 2] {
    [
        v[0].atan2(v[2]).to_degrees(),
        v[1].atan2(v[0].hypot(v[2])).to_degrees(),
    ]
}

/// Yaw and pitch after a tick that moves by `step`: a fifth of the way to its direction, the short way round.
pub fn turned(old: [f32; 2], step: [f64; 3]) -> [f64; 2] {
    let new = direction(step);
    std::array::from_fn(|i| {
        let old = f64::from(old[i]);
        old + 0.2 * ((new[i] - old + 180.0).rem_euclid(360.0) - 180.0)
    })
}

// What the client knows before the attachment does.

/// How long the client goes by a message or by its own copy. The attachment has come by then: the server sends it
/// at most 10 ticks later.
const HELD_TICKS: i64 = 20;
/// How far, in blocks, a landing is told: farther than a thrown entity is seen.
const TOLD_RANGE: f64 = 96.0;

/// The latest news of the thrown entities, by their ids.
#[derive(Default)]
struct News {
    /// When it came, and the rest. None: it came loose.
    told: BTreeMap<u32, (i64, Option<Rest>)>,
    /// When each copy was last looked at, and where it was.
    seen: BTreeMap<u32, (i64, [f64; 3])>,
}

static NEWS: Mutex<News> = Mutex::new(News {
    told: BTreeMap::new(),
    seen: BTreeMap::new(),
});

fn news() -> MutexGuard<'static, News> {
    NEWS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn is_fresh(came: i64, now: i64) -> bool {
    (now - came).abs() <= HELD_TICKS
}

impl News {
    fn tell(&mut self, entity: u32, now: i64, rest: Option<Rest>) {
        self.told.retain(|_, (came, _)| is_fresh(*came, now));
        self.told.insert(entity, (now, rest));
    }

    fn fresh(&self, entity: u32, now: i64) -> Option<Option<Rest>> {
        let (came, rest) = self.told.get(&entity)?;
        is_fresh(*came, now).then_some(*rest)
    }

    /// Notes where a copy is now. Where it was the tick before, if it was seen then and has moved.
    fn step(&mut self, entity: u32, now: i64, at: [f64; 3]) -> Option<[f64; 3]> {
        self.seen.retain(|_, (when, _)| is_fresh(*when, now));
        let (when, from) = self.seen.insert(entity, (now, at))?;
        (now - when == 1 && from != at).then_some(from)
    }
}

/// Tells the players near that `entity` came to rest, or with None that it came loose.
pub fn tell(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    at: [f64; 3],
    rest: Option<Rest>,
) {
    let entity = entity.id();
    let message = match rest {
        Some(Rest { since, at, turn }) => Message::ThrownRests {
            entity,
            since,
            at,
            turn,
        },
        None => Message::ThrownLoose { entity },
    };
    net::to_near(host, level, at, TOLD_RANGE, &message);
}

/// The client's side of [`tell`].
pub fn told(host: &dyn ClientHost, entity: u32, rest: Option<Rest>) {
    let viewer = host.local_player().map(|player| player.entity());
    let now = viewer.and_then(|viewer| viewer.level(host)?.game_time(host));
    if let Some(now) = now {
        news().tell(entity, now, rest);
    }
}

/// No world is open.
pub fn forget() {
    *news() = News::default();
}

/// How `entity` rests as far as the client knows: by the news, else by `kept`, the attachment of its kind.
pub fn of(
    host: &dyn ClientHost,
    entity: EntityRef,
    kept: &'static AttachmentType<Rest>,
) -> Result<Option<Rest>, String> {
    let now = entity.level(host).and_then(|level| level.game_time(host));
    if let Some(rest) = now.and_then(|now| news().fresh(entity.id(), now)) {
        return Ok(rest);
    }
    let all = host.query(kept).map_err(|error| format!("{error:?}"))?;
    Ok(all.get(AttachmentHolder::Entity(entity)).ok().flatten())
}

/// Once a client tick for each copy: if it ran into a block that `stops` it (given the hit and the step), it rests
/// there, turned by `turn` of the step, until the server's word comes.
pub fn watch(
    host: &dyn ClientHost,
    entity: EntityRef,
    kept: &'static AttachmentType<Rest>,
    stops: impl Fn(&ClipHit, [f64; 3]) -> bool,
    turn: impl Fn([f64; 3]) -> [f64; 2],
) {
    let (Some(level), Some(at)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    let Some(now) = level.game_time(host) else {
        return;
    };
    let from = news().step(entity.id(), now, at);
    let Some(from) = from else {
        return;
    };
    let known = news().fresh(entity.id(), now).is_some();
    if known || !matches!(of(host, entity, kept), Ok(None)) {
        return;
    }
    let step = std::array::from_fn(|i| at[i] - from[i]);
    let hit = level.clip(host, from, at, ClipBlock::Collider, ClipFluid::None);
    let Some(hit) = hit.filter(|hit| !hit.miss && stops(hit, step)) else {
        return;
    };
    let last = landing(from, hit.location);
    let rest = Rest {
        since: now,
        at: std::array::from_fn(|i| from[i] + last[i]),
        turn: turn(step),
    };
    news().tell(entity.id(), now, Some(rest));
}

// Drawing.

/// Tells the renderer which way a thrown entity points.
pub fn show_turn(turn: [f64; 2], values: &mut EntityRenderStateValues) {
    for (key, angle) in TURN.into_iter().zip(turn) {
        values.set(key, Tag::Double(angle.to_bits()));
    }
}

/// The yaw and pitch to draw it with: those it was shown with, or its copy's own.
pub fn turn(entity: &EntityRenderState) -> [f32; 2] {
    let shown = doubles(TURN, |key| entity.values.get(key));
    shown.map_or([entity.yaw, entity.pitch], |turn| {
        turn.map(|angle| angle as f32)
    })
}

/// For how many ticks it has rested. None in flight.
pub fn lain(entity: &EntityRenderState, draw: &dyn BlockEntityDrawContext) -> Option<f32> {
    match entity.values.get(SINCE) {
        Some(Tag::Long(since)) => Some((draw.game_time() - since).max(0) as f32 + entity.partial),
        _ => None,
    }
}

/// Light as a draw context takes it.
fn packed_light(sky: i32, block: i32) -> i32 {
    (sky * 16) | ((block * 16) << 8)
}

/// Moves the drawing of an entity at rest from where the client's copy fell to where it lies, and lights it there.
pub fn draw_at_rest(entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) {
    let Some(at) = doubles(PLACE, |key| entity.values.get(key)) else {
        return;
    };
    if let Some(copy) = draw.entity_transform() {
        draw.translate(way_back(copy.position_at(entity.partial), at));
    }
    if let Some(Tag::Int(light)) = entity.values.get(PLACE_LIGHT) {
        draw.set_light(*light as u32);
    }
}

fn way_back(copy: [f64; 3], at: [f64; 3]) -> [f32; 3] {
    std::array::from_fn(|i| (at[i] - copy[i]) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    const REST: Rest = Rest {
        since: 9,
        at: [1.5, 64.05, -3.25],
        turn: [12.5, -30.0],
    };

    fn near(a: &[f64], b: &[f64]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.0e-5)
    }

    #[test]
    fn a_rest_saves_and_loads() {
        assert_eq!(Rest::load(&REST.save()), Some(REST));
        assert_eq!(Rest::load(&Compound::default()), None);
        assert_eq!(packed_light(15, 7), 0x70F0);
    }

    #[test]
    fn a_landing_stops_short_of_the_block() {
        let step = landing([0.0, 1.0, 0.0], [0.0; 3]);
        assert!(near(&step, &[0.0, -0.95, 0.0]));
        assert_eq!(landing([0.0; 3], [0.0, -0.01, 0.0]), [0.0; 3]);
    }

    #[test]
    fn a_step_turns_it_a_fifth_of_the_way_and_the_short_way_round() {
        let down = [0.0, -1.0, 1.0];
        assert!(near(&turned([0.0, 0.0], down), &[0.0, -9.0]));
        assert!(near(&turned([0.0, -45.0], down), &[0.0, -45.0]));
        let back = [-1.0e-9, 0.0, -1.0];
        assert!(near(&turned([170.0, 0.0], back), &[172.0, 0.0]));
    }

    #[test]
    fn it_is_drawn_where_it_landed_however_far_its_copy_fell() {
        let mut copy = REST.at;
        let mut speed = 0.0;
        for _ in 0..10 {
            speed = (speed - 0.03) * 0.99;
            copy[1] += speed;
            let back = way_back(copy, REST.at);
            let drawn: [f64; 3] = std::array::from_fn(|i| copy[i] + f64::from(back[i]));
            assert!(near(&drawn, &REST.at));
        }
        // What a client's copy falls between two updates.
        assert!(copy[1] < REST.at[1] - 1.0);
    }

    #[test]
    fn news_counts_for_20_ticks_and_the_latest_wins() {
        let mut news = News::default();
        assert_eq!(news.fresh(1, 100), None);
        news.tell(1, 100, Some(REST));
        assert_eq!(news.fresh(1, 101), Some(Some(REST)));
        assert_eq!(news.fresh(2, 101), None);
        news.tell(1, 102, None);
        assert_eq!(news.fresh(1, 102 + HELD_TICKS), Some(None));
        let later = 103 + HELD_TICKS;
        assert_eq!(news.fresh(1, later), None);
        news.tell(2, later, None);
        assert_eq!(news.told.len(), 1);
    }

    #[test]
    fn a_step_is_from_one_tick_to_the_next() {
        let mut news = News::default();
        assert_eq!(news.step(1, 5, [0.0; 3]), None);
        assert_eq!(news.step(1, 6, [1.0; 3]), Some([0.0; 3]));
        assert_eq!(news.step(1, 6, [2.0; 3]), None);
        assert_eq!(news.step(1, 7, [2.0; 3]), None);
        assert_eq!(news.step(1, 9, [3.0; 3]), None);
    }
}
