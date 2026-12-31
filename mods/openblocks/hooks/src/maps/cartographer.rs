use mod_api::*;
use ox::maps::builder::Bits;
use ox::maps::cartographer::*;
use ox::maps::data::NUMBERS;
use ox::maps::items::{EMPTY_MAP, HEIGHT_MAP};
use ox::maps::mapping::Countdown;

use super::{data, items, mapping};
use crate::luggage::footstep::roll;

const CARTOGRAPHER: &str = "openblocks:cartographer";
const PATH: &str = "cartographer";
pub const KIND: &str = CARTOGRAPHER;
const CACTUS: &str = "minecraft:cactus";
const TRACKING_CHUNKS: i32 = 4;
const UPDATE: i32 = 8;

const OWNER: &str = "Owner";
const MAP: &str = "MapItem";
const DIMENSION: &str = "Dimension";
const MAPPING: &str = "isMapping";
const JOBS: &str = "jobs";
const BITS: &str = "Bits";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kept {
    pub owner: String,
    pub map: Option<Compound>,
    pub mapping: bool,
    pub done: Bits,
    pub dimension: String,
}

impl Kept {
    pub fn map_id(&self, host: &dyn Host) -> Option<u32> {
        let map = ItemStack::from_nbt(host, self.map.as_ref()?)?;
        items::id_of(&map).filter(|id| *id < NUMBERS)
    }

    fn write(&self) -> Compound {
        let mut saved = Compound::new();
        saved.insert(MAPPING.into(), Tag::Byte(self.mapping.into()));
        let bits = self.done.bytes().iter().copied();
        let mut jobs = Compound::new();
        jobs.insert(BITS.into(), Tag::ByteArray(bits.collect()));
        saved.insert(JOBS.into(), Tag::Compound(jobs));
        if let Some(map) = &self.map {
            saved.insert(MAP.into(), Tag::Compound(map.clone()));
            saved.insert(
                DIMENSION.into(),
                Tag::String(self.dimension.as_str().into()),
            );
        }
        saved
    }

    fn read(saved: &Compound) -> Self {
        let text = |key: &str| match saved.get(&key.into()) {
            Some(Tag::String(text)) => text.to_string_lossy(),
            _ => String::new(),
        };
        let mut kept = Self {
            owner: text(OWNER),
            ..Self::default()
        };
        if let Some(Tag::Compound(map)) = saved.get(&MAP.into()) {
            kept.map = Some(map.clone());
            kept.dimension = text(DIMENSION);
            kept.mapping = matches!(saved.get(&MAPPING.into()), Some(Tag::Byte(1)));
            if let Some(Tag::Compound(jobs)) = saved.get(&JOBS.into())
                && let Some(Tag::ByteArray(bits)) = jobs.get(&BITS.into())
            {
                kept.done = Bits::from_bytes(bits.clone());
            }
        }
        kept
    }
}

pub static KEPT: AttachmentType<Kept> = AttachmentType {
    namespace: "openblocks",
    name: "cartographer",
    default: Kept::default,
    codec: Some(AttachmentCodec {
        encode: |kept| {
            let mut saved = kept.write();
            saved.insert(OWNER.into(), Tag::String(kept.owner.as_str().into()));
            Ok(saved)
        },
        decode: |saved| Ok(Kept::read(saved)),
    }),
    copy_on_death: false,
    sync: true,
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Flight {
    course: Course,
    target: Option<[f64; 3]>,
    countdown: Countdown,
}

static FLIGHT: AttachmentType<Flight> = AttachmentType {
    namespace: "openblocks",
    name: "cartographer_flight",
    default: Flight::default,
    codec: None,
    copy_on_death: false,
    sync: false,
};

fn holder(entity: EntityRef) -> Holder {
    Holder::Entity(entity.id())
}

pub fn read(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Kept> {
    if !host.entity_is_valid(entity) {
        return None;
    }
    match KEPT.get(host.attachments(), holder(entity)) {
        Ok(kept) => Some(kept),
        Err(error) => {
            log::warn!("{KIND}: what it keeps cannot be read: {error:?}");
            None
        }
    }
}

pub fn write(host: &mut dyn ServerHost, entity: EntityRef, kept: Kept) -> bool {
    let written = KEPT.set(host.attachments(), holder(entity), kept);
    if let Err(error) = &written {
        log::error!("{KIND}: what it keeps cannot be written: {error:?}");
    }
    written.is_ok()
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let item = r.item_key(CARTOGRAPHER);
    r.item_part(item, Item);
    let declared = r
        .declare_general_entity(
            PATH,
            GeneralEntityCategory::Misc,
            SIZE,
            SIZE,
            GeneralSavePolicy::Save,
            true,
            TRACKING_CHUNKS,
            UPDATE,
            1,
            &[],
        )
        .and_then(|()| r.set_general_entity_pickable(PATH, true));
    if let Err(error) = declared {
        log::error!("{KIND} not declared: {error:?}");
        return;
    }
    r.entity_part(KIND, Cartographer);
}

struct Item;

#[mod_api::horizon_part]
impl ItemPart for Item {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            let_go(host, event.player, event.hand);
        }
        Some(InteractionResult::Consume)
    }
}

fn let_go(host: &mut dyn ServerHost, uuid: u128, hand: Hand) -> Option<()> {
    let player = host.player(uuid)?;
    let body = player.entity();
    let stack = host.living(body)?.hand_item(&*host, hand)?;
    if stack.item().id(&*host) != CARTOGRAPHER {
        return None;
    }
    let level = body.level(&*host)?;
    let feet = body.position(&*host)?;
    let at: [f64; 3] = std::array::from_fn(|i| feet[i] + APPEARS[i]);
    let creative = player.is_creative(&*host) == Some(true);
    let mut kept = Kept::read(&items::data_of(&stack));
    kept.owner = player.name(&*host)?;
    let place = ItemPlace::PlayerHand { player: uuid, hand };
    let resource = ItemResource::of(&stack);
    let done = host.transaction(|host, tx| {
        if !creative && place.extract(host, tx, &resource, 1) != 1 {
            return Err("the stack is gone");
        }
        match appear(host, level, at, kept, None) {
            true => Ok(()),
            false => Err("it does not appear"),
        }
    });
    if let Err(why) = done {
        log::warn!("{CARTOGRAPHER} is not let go: {why}");
    }
    None
}

struct Cartographer;

#[mod_api::horizon_part]
impl EntityPart for Cartographer {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity);
    }
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let level = entity.level(&*host)?;
    let from = entity.position(&*host)?;
    let kept = read(host, entity)?;
    let mut flight = FLIGHT
        .get(host.attachments(), holder(entity))
        .unwrap_or_default();
    let owner = owner(&*host, level, &kept.owner);
    let yaw = owner
        .and_then(|owner| owner.rotation(&*host))
        .map_or(0.0, |[yaw, _]| yaw);
    let aside = flight.course.tick(kept.mapping, yaw, || roll(host, level));
    if let Some(feet) = owner.and_then(|owner| owner.position(&*host)) {
        flight.target = Some(target(feet, aside));
    }
    let is_due = flight.countdown.tick(mapping::works(&*host, level, &kept));
    if let Err(error) = FLIGHT.set(host.attachments(), holder(entity), flight) {
        log::error!("{KIND}: its way is lost: {error:?}");
    }
    if let Some(target) = flight.target
        && !fly(host, level, entity, from, target, &kept, flight)
    {
        return None;
    }
    if touches_cactus(&*host, level, entity) {
        hit(host, entity);
    } else if is_due {
        mapping::draw_next(host, level, entity, kept);
    }
    Some(())
}

fn fly(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    from: [f64; 3],
    target: [f64; 3],
    kept: &Kept,
    flight: Flight,
) -> bool {
    let way = match SERVER.step(from, target) {
        Step::Jump if from == target => return true,
        Step::Jump if near(from, target) => std::array::from_fn(|i| target[i] - from[i]),
        Step::Jump => {
            let chunk = [target[0], target[2]].map(|at| at.floor() as i32 >> 4);
            let there = level.chunk_ref(&*host, chunk);
            let there = there.is_some_and(|chunk| chunk.loaded(&*host));
            return !(there && appear(host, level, target, kept.clone(), Some((entity, flight))));
        }
        Step::Move(way) => way,
    };
    entity.displace(host, way, MoveCause::SelfMovement);
    true
}

fn appear(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    kept: Kept,
    of: Option<(EntityRef, Flight)>,
) -> bool {
    let done = host.transaction(|host, _| {
        let spawn = EntitySpawn::new(SpawnBody::General);
        let new = level.spawn_entity(host, KIND, at, &spawn).ok_or(())?;
        if !write(host, new, kept) {
            return Err(());
        }
        if let Some((old, flight)) = of {
            let set = FLIGHT.set(host.attachments(), holder(new), flight);
            if set.is_err() || !old.discard(host) {
                return Err(());
            }
        }
        Ok(())
    });
    if done.is_err() {
        log::warn!("{KIND} does not appear at {at:?}");
    }
    done.is_ok()
}

pub fn vanilla_game_event(host: &mut dyn ServerHost, event: &VanillaGameEventEvent<'_>) {
    if event.event != "minecraft:entity_die" || event.cause.is_some() {
        return;
    }
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    let [low, high] = [-SIZE, SIZE].map(|by| event.pos.map(|c| c + by));
    let around = level.entities_in(&*host, low, high).unwrap_or_default();
    for entity in around {
        if is_one(&*host, entity) && entity.position(&*host) == Some(event.pos) {
            entity.discard(host);
        }
    }
}

fn owner(host: &dyn ServerHost, level: LevelRef, name: &str) -> Option<EntityRef> {
    let owner = host
        .players()
        .player_by_name(name)
        .filter(|_| !name.is_empty())?
        .entity();
    let there = owner.level(host)?;
    (there.dimension() == level.dimension()).then_some(owner)
}

fn touches_cactus(host: &dyn ServerHost, level: LevelRef, entity: EntityRef) -> bool {
    let Some([x, y, z]) = entity.position(host) else {
        return false;
    };
    let half = SIZE / 2.0 - 0.001;
    let corners = [(-half, -half), (-half, half), (half, -half), (half, half)];
    corners.iter().any(|(dx, dz)| {
        [y + 0.001, y + SIZE - 0.001].iter().any(|y| {
            let cell = [x + dx, *y, z + dz].map(|c| c.floor() as i32);
            let state = level.block_state(host, cell);
            state.is_some_and(|state| state.block().id(host) == CACTUS)
        })
    })
}

fn hit(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let kept = read(host, entity)?;
    let key = host.item_key(&Identifier::parse(CARTOGRAPHER).ok()?)?;
    let item = items::with_data(ItemStack::new(key, 1)?, kept.write())?;
    let done = host.transaction(|host, _| {
        let dropped = entity.spawn_at_location(host, item, DROP);
        if matches!(dropped, Ok(Some(_))) && entity.discard(host) {
            Ok(())
        } else {
            Err(())
        }
    });
    if done.is_err() {
        log::warn!("{KIND} did not become its item");
    }
    None
}

fn is_one(host: &dyn Host, entity: EntityRef) -> bool {
    let kind = entity.kind(host).map(|kind| kind.id(host));
    kind.as_deref() == Some(KIND)
}

pub fn attack_entity(host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) {
    if event.kind == KIND
        && let Some(entity) = host.entity(event.entity as u32)
    {
        event.cancelled = true;
        hit(host, entity);
    }
}

pub fn explosion_detonate(host: &mut dyn ServerHost, event: &ExplosionDetonateEvent<'_>) {
    for entity in event.entities.iter().copied() {
        if is_one(&*host, entity) {
            hit(host, entity);
        }
    }
}

pub fn entity_interact(
    host: &mut HostSide<'_>,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    if event.kind != KIND || event.hand != Hand::Main {
        return None;
    }
    let (reads, player): (&dyn Host, _) = match host {
        HostSide::Server(host) => (&**host, host.acting_player()?),
        HostSide::Client(host) => (&**host, host.local_player()?),
    };
    let entity = reads.entity(event.entity as u32)?;
    if player.is_spectator(reads) == Some(true) {
        return None;
    }
    let item = event.stack.map(|stack| stack.item().id(reads));
    let held = match item.as_deref() {
        None => Held::Nothing,
        Some(EMPTY_MAP | HEIGHT_MAP) => Held::Map,
        Some(_) => Held::Other,
    };
    let sneaks = player.entity().is_shift_key_down(reads) == Some(true);
    let from = player.entity().position(reads)?;
    let at = entity.position(reads)?;
    let known = match host {
        HostSide::Server(host) => read(&mut **host, entity),
        HostSide::Client(host) => {
            let known = KEPT.get_existing(&mut **host, holder(entity));
            known.ok().flatten()
        }
    };
    let has_map = known.is_some_and(|kept| kept.map.is_some());
    let what = click(sneaks, from, at, held, has_map);
    if what == Click::Nothing {
        return None;
    }
    if let HostSide::Server(host) = host {
        let done = match what {
            Click::TakeMap => take_map(&mut **host, entity, player),
            _ => give_map(&mut **host, entity, player),
        };
        if done.is_none() {
            log::debug!("{KIND}: a click did nothing");
        }
    }
    Some(InteractionResult::Consume)
}

fn take_map(host: &mut dyn ServerHost, entity: EntityRef, player: PlayerRef) -> Option<()> {
    let mut kept = read(host, entity)?;
    let map = ItemStack::from_nbt(&*host, &kept.map.take()?)?;
    kept.mapping = false;
    kept.done = Bits::default();
    change(host, entity, player, Some(map), kept)
}

fn give_map(host: &mut dyn ServerHost, entity: EntityRef, player: PlayerRef) -> Option<()> {
    let mut kept = read(host, entity)?;
    let held = host
        .living(player.entity())?
        .hand_item(&*host, Hand::Main)?;
    let resource = ItemResource::of(&held);
    let map = items::upgrade(&*host, &resource.to_stack(1)?)?;
    let id = items::id_of(&map)?;
    kept.map = Some(map.to_saved_nbt(&*host)?);
    kept.mapping = true;
    kept.dimension = entity.level(&*host)?.dimension_id().to_string();
    let [x, z] = block(entity.position(&*host)?);
    let dimension = kept.dimension.clone();
    if !data::edit(&*host, id, |record| record.reset(&dimension, x, z)) {
        return None;
    }
    kept.done = Bits::new(data::scale(id)?);
    let left = match held.count() {
        0 | 1 => None,
        all if player.is_creative(&*host) == Some(true) => Some(all),
        all => Some(all - 1),
    };
    let left = left.and_then(|left| resource.to_stack(left));
    change(host, entity, player, left, kept)
}

fn change(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    player: PlayerRef,
    hand: Option<ItemStack>,
    kept: Kept,
) -> Option<()> {
    let living = host.living(player.entity())?;
    let done = host.transaction(|host, _| {
        let set = living.set_hand_item(host, Hand::Main, hand);
        if matches!(set, Ok(true)) && write(host, entity, kept) {
            Ok(())
        } else {
            Err(())
        }
    });
    if done.is_err() {
        log::warn!("{KIND}: a map did not change hands");
    }
    done.ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_it_keeps_is_read_as_it_was_written() {
        let mut done = Bits::new(0);
        done.set(3);
        done.set(15);
        let mut map = Compound::new();
        map.insert("id".into(), Tag::String(HEIGHT_MAP.into()));
        let kept = Kept {
            owner: String::new(),
            map: Some(map),
            mapping: true,
            done,
            dimension: "minecraft:the_nether".into(),
        };
        assert_eq!(Kept::read(&kept.write()), kept);
        assert_eq!(Kept::read(&Kept::default().write()), Kept::default());
        let odd = Kept { map: None, ..kept };
        assert_eq!(Kept::read(&odd.write()), Kept::default());
    }
}
