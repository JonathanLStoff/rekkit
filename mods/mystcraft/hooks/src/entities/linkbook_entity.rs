use crate::book_screen;
use mod_api::*;
use rekkit_hooks::game::Game;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex, PoisonError};

pub const KIND: &str = "mystcraft:linkbook_entity";
const PICKUP_DELAY: u32 = 40;
const NEVER_DESPAWN_AGE: i16 = -32768;
const FALL_SPEED: f64 = 0.2;
const DECAY_TICKS: u32 = 10_000;
const WATER_WEAR: f32 = 0.05;
const FULL_HEALTH: f32 = 10.0;
const SPIN_DEGREES_PER_TICK: f32 = 4.0;
const WATER: &str = "minecraft:water";
const REACH: f64 = 8.0;
static UNREADABLE: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());

static SHOWN_BY_ENTITY: Mutex<Option<HashMap<u32, ItemKey>>> = Mutex::new(None);

#[derive(Debug, Clone, Default)]
pub struct Stored {
    pub book: Compound,
    pub health: f32,
    pub timer: u32,
}

impl Stored {
    fn encode(&self) -> Compound {
        let mut saved = Compound::new();
        saved.insert("book".into(), Tag::Compound(self.book.clone()));
        saved.insert("health".into(), Tag::Int(self.health.to_bits() as i32));
        saved.insert("timer".into(), Tag::Int(self.timer as i32));
        saved
    }

    fn decode(saved: &Compound) -> Option<Self> {
        let Some(Tag::Compound(book)) = saved.get(&"book".into()) else {
            return None;
        };
        let Some(Tag::Int(health)) = saved.get(&"health".into()) else {
            return None;
        };
        let Some(Tag::Int(timer)) = saved.get(&"timer".into()) else {
            return None;
        };
        Some(Self {
            book: book.clone(),
            health: f32::from_bits(*health as u32),
            timer: *timer as u32,
        })
    }
}

pub static STORED: AttachmentType<Stored> = AttachmentType {
    namespace: "mystcraft",
    name: "linkbook_entity_stored",
    default: Stored::default,
    codec: Some(AttachmentCodec {
        encode: |stored| Ok(stored.encode()),
        decode: |saved| Stored::decode(saved).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

#[derive(Debug, Clone, Default)]
pub struct Shown {
    pub item: String,
}

pub static SHOWN: AttachmentType<Shown> = AttachmentType {
    namespace: "mystcraft",
    name: "linkbook_entity_shown",
    default: Shown::default,
    codec: Some(AttachmentCodec {
        encode: |shown| {
            let mut saved = Compound::new();
            saved.insert("item".into(), Tag::String(shown.item.as_str().into()));
            Ok(saved)
        },
        decode: |saved| {
            let item = match saved.get(&"item".into()) {
                Some(Tag::String(value)) => value.to_string().unwrap_or_default(),
                _ => String::new(),
            };
            Ok(Shown { item })
        },
    }),
    copy_on_death: false,
    sync: true,
};

pub fn register(r: &mut dyn Registrar) {
    if let Err(error) = r.declare_general_entity(
        "linkbook_entity",
        GeneralEntityCategory::Misc,
        0.25,
        0.25,
        GeneralSavePolicy::Save,
        true,
        4,
        1,
        1,
        &[],
    ) {
        log::error!("mystcraft: the linkbook entity was refused: {error:?}");
    }
    if let Err(error) = r.set_general_entity_pickable("linkbook_entity", true) {
        log::error!("mystcraft: the linkbook entity could not be made pickable: {error:?}");
    }
    r.entity_part(KIND, Part);
}

pub fn drop_stack(host: &mut dyn ServerHost, player: PlayerRef, stack: ItemStack) {
    let entity = player.entity();
    let (Some(pos), Some(level)) = (entity.position(&*host), entity.level(&*host)) else {
        return;
    };
    drop_item(host, level, pos, stack);
}

pub fn opened_book(host: &mut dyn ServerHost, player: u128, entity_id: u32) -> Option<ItemStack> {
    let book = near_book(host, player, entity_id);
    if book.is_none() {
        book_screen::clear_source();
    }
    book
}

fn near_book(host: &mut dyn ServerHost, player: u128, entity_id: u32) -> Option<ItemStack> {
    let me = host.player(player)?.entity();
    let at = me.position(&*host)?;
    let level = me.level(&*host)?;
    let entity = level
        .entities_in(&*host, at.map(|v| v - REACH), at.map(|v| v + REACH))
        .unwrap_or_default()
        .into_iter()
        .find(|found| found.id() == entity_id)?;
    let spot = entity.position(&*host)?;
    let gap: f64 = (0..3).map(|i| (spot[i] - at[i]).powi(2)).sum();
    if gap > REACH * REACH {
        return None;
    }
    let stored = load(host, entity).filter(|stored| stored.health > 0.0)?;
    wear_book(host, &stored)
}

pub fn drop_book(host: &mut dyn ServerHost, player: PlayerRef, stack: ItemStack) {
    let entity = player.entity();
    let (Some(pos), Some(level)) = (entity.position(&*host), entity.level(&*host)) else {
        return;
    };
    if let Some(book) = stack.to_nbt(&*host)
        && spawn(host, level, pos, book)
    {
        return;
    }
    drop_item(host, level, pos, stack);
}

fn spawn(host: &mut dyn ServerHost, level: LevelRef, pos: [f64; 3], book: Compound) -> bool {
    let shown = item_id(&book);
    let spawn = EntitySpawn::new(SpawnBody::General);
    let Some(entity) = level.spawn_entity(host, KIND, pos, &spawn) else {
        log::error!("mystcraft: a linkbook could not be spawned as {KIND}");
        return false;
    };
    let stored = Stored {
        health: remaining_health(host, &book),
        book,
        timer: 0,
    };
    if !save(host, entity, &stored) {
        entity.discard(host);
        return false;
    }
    if let Err(error) = SHOWN.set(host, Holder::Entity(entity.id()), Shown { item: shown }) {
        log::error!("mystcraft: a linkbook's look was refused: {error:?}");
        entity.discard(host);
        return false;
    }
    true
}

fn remaining_health(host: &mut dyn ServerHost, book: &Compound) -> f32 {
    let damage = ItemStack::from_nbt(&*host, book)
        .and_then(|stack| Game::new(host).map(|game| game.stack(&stack).damage))
        .unwrap_or(0);
    (FULL_HEALTH - damage as f32).max(0.0)
}

fn wear_book(host: &mut dyn ServerHost, stored: &Stored) -> Option<ItemStack> {
    let stack = ItemStack::from_nbt(&*host, &stored.book)?;
    let game = Game::new(host)?;
    let mut whole = game.stack(&stack);
    whole.damage = (FULL_HEALTH - stored.health).max(0.0).ceil() as u32;
    game.engine(&whole)
}

fn save(host: &mut dyn ServerHost, entity: EntityRef, stored: &Stored) -> bool {
    match STORED.set(host, Holder::Entity(entity.id()), stored.clone()) {
        Ok(_) => true,
        Err(error) => {
            log::error!("mystcraft: a linkbook's book was refused: {error:?}");
            false
        }
    }
}

fn load(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Stored> {
    STORED
        .get_existing(host, Holder::Entity(entity.id()))
        .ok()
        .flatten()
}

fn item_id(book: &Compound) -> String {
    match book.get(&"id".into()) {
        Some(Tag::String(id)) => id.to_string().unwrap_or_default(),
        _ => String::new(),
    }
}

fn drop_item(host: &mut dyn ServerHost, level: LevelRef, pos: [f64; 3], stack: ItemStack) {
    let Ok(Some(item)) = level.spawn_item_with_motion(
        host,
        pos[0],
        pos[1] + 0.5,
        pos[2],
        stack,
        [0.0; 3],
        PICKUP_DELAY,
    ) else {
        return;
    };
    let mut nbt = Compound::default();
    nbt.insert("Age".into(), Tag::Short(NEVER_DESPAWN_AGE));
    item.merge_nbt(host, nbt);
}

struct Part;

#[mod_api::horizon_part]
impl EntityPart for Part {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity);
    }
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef) {
    let Some(mut stored) = load(host, entity) else {
        entity.discard(host);
        return;
    };
    let (Some(level), Some(pos)) = (entity.level(&*host), entity.position(&*host)) else {
        return;
    };
    let bottom = level.height(host).map_or(-64.0, |(low, _)| f64::from(low));
    if pos[1] < bottom {
        entity.discard(host);
        return;
    }
    let end = [pos[0], pos[1] - FALL_SPEED, pos[2]];
    let landed = level
        .clip(&*host, pos, end, ClipBlock::Collider, ClipFluid::None)
        .filter(|hit| !hit.miss)
        .map_or(end, |hit| hit.location);
    let _ = entity.teleport_to(host, landed, None);
    if in_water(&*host, level, landed) {
        stored.health -= WATER_WEAR;
    }
    stored.timer += 1;
    if stored.timer >= DECAY_TICKS {
        stored.health -= 1.0;
        stored.timer = 0;
    }
    if stored.health <= 0.0 {
        match wear_book(host, &stored) {
            Some(stack) => {
                drop_item(host, level, landed, stack);
                entity.discard(host);
            }
            None => report_unreadable(entity.id()),
        }
        return;
    }
    save(host, entity, &stored);
}

fn report_unreadable(id: u32) {
    let Ok(mut seen) = UNREADABLE.lock() else {
        return;
    };
    if seen.insert(id) {
        log::error!("mystcraft: a linkbook's stored book could not be read; the entity is kept");
    }
}

fn in_water(host: &dyn ServerHost, level: LevelRef, pos: [f64; 3]) -> bool {
    let at = pos.map(|v| v.floor() as i32);
    level
        .block_state(host, at)
        .and_then(|state| host.block_state_string(state))
        .is_some_and(|name| name.split('[').next() == Some(WATER))
}

pub fn interact(host: HostSide, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    if event.kind != KIND || event.hand != Hand::Main {
        return None;
    }
    let host = match host {
        HostSide::Server(host) => host,
        HostSide::Client(_) => return Some(InteractionResult::Success),
    };
    let entity = event.entity_ref(&*host)?;
    let stored = load(host, entity).filter(|stored| stored.health > 0.0)?;
    let player = host.acting_player()?;
    let uuid = player.uuid();
    let sneaking = Game::new(host).is_some_and(|game| game.with_player(uuid, None).is_sneaking());
    if sneaking {
        return take(host, entity, player, &stored);
    }
    let stack = ItemStack::from_nbt(&*host, &stored.book)?;
    let title = crate::items::linking::read_link(&stack)
        .map_or_else(|| "Linkbook".to_string(), |link| link.name);
    book_screen::open(host, uuid, book_screen::MENU, &title).map(|_| {
        book_screen::from_entity(uuid, entity.id());
        InteractionResult::Success
    })
}

fn take(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    player: PlayerRef,
    stored: &Stored,
) -> Option<InteractionResult> {
    let stack = wear_book(host, stored)?;
    let pos = entity.position(&*host)?;
    let level = entity.level(&*host)?;
    STORED
        .set(host, Holder::Entity(entity.id()), Stored::default())
        .ok()?;
    entity.discard(host);
    if player.give_stack(host, stack.clone()).is_err() {
        drop_item(host, level, pos, stack);
    }
    Some(InteractionResult::Success)
}

pub fn client_tick(host: &dyn ClientHost) {
    let mut shown = HashMap::new();
    if let Ok(all) = host.query(&SHOWN) {
        for row in all.iter().flatten() {
            let AttachmentHolder::Entity(entity) = row.holder else {
                continue;
            };
            let Some(item) = Identifier::parse(&row.value.item)
                .ok()
                .and_then(|id| host.item_key(&id))
            else {
                continue;
            };
            shown.insert(entity.id(), item);
        }
    }
    *SHOWN_BY_ENTITY
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(shown);
}

struct Drawn;

impl EntityRenderer for Drawn {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let shown = SHOWN_BY_ENTITY
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .and_then(|map| map.get(&entity.id).copied());
        let Some(item) = shown else {
            return Ok(());
        };
        let stack = ItemStack::of(item);
        let pivot = [0.0; 3];
        draw.push();
        draw.rotate_about([1.0, 0.0, 0.0], 90.0, pivot);
        draw.rotate_about([0.0, 0.0, 1.0], entity.age * SPIN_DEGREES_PER_TICK, pivot);
        draw.translate([-0.5; 3]);
        let drawn = draw.item(&stack, ItemDisplayContext::None, None, 0);
        draw.pop();
        if drawn {
            Ok(())
        } else {
            Err("mystcraft: the linkbook entity's item model is missing".into())
        }
    }
}

pub fn register_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event.renderers.register(KIND.to_string(), Arc::new(Drawn));
}
