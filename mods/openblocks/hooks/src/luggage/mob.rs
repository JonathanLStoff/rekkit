//! The luggage (`EntityLuggage`): what it keeps, its inventory, and its tick.
//!
//! The engine's living type is a copy of the wolf, for its owner; the wolf's own goals go. What the
//! luggage does itself runs in its tick and not in goals of the mod: the engine gives a mob none of
//! those when it builds it on another thread, as it may for a loaded chunk.

use mod_api::*;
use ox::luggage::ai::{collect, follow};
use ox::luggage::inventory;
use ox::luggage::render::Steps;

use super::drop::is_picture;
use super::footstep::{self, roll};
use super::item::ints;
use super::screen;

pub const KIND: &str = "openblocks:luggage_mob";
const NAME: &str = "luggage_mob";
const WOLF: &str = "minecraft:wolf";
/// `EntityLuggage`'s own movement speed. Its goals take part of it.
const SPEED: f64 = 0.7;
const FLOATS: &str = "float";
/// The game asks a mob's tasks to start every third tick.
const TASKS: i32 = 3;

// ---- what it keeps ---------------------------------------------------------

/// Everything a luggage carries. The items stay as the game saves them.
#[derive(Clone, Debug, Default, PartialEq, Wire)]
pub struct Contents {
    pub special: bool,
    /// By slot, in order.
    pub items: Vec<(u8, Compound)>,
    /// The data its item had beside the contents.
    pub item_tag: Compound,
    /// The item's other components.
    pub components: Compound,
}

impl Contents {
    pub fn size(&self) -> usize {
        inventory::size(self.special)
    }

    /// From an item's data and its other components.
    pub fn from_stack(mut data: Compound, components: Compound) -> Self {
        let (special, items) = load(&data);
        data.remove(&"size".into());
        data.remove(&"Items".into());
        Self {
            special,
            items,
            item_tag: data,
            components,
        }
    }

    fn from_save(saved: &Compound) -> Self {
        let (special, items) = load(saved);
        Self {
            special,
            items,
            item_tag: compound(saved, "ItemTag"),
            components: compound(saved, "ItemComponents"),
        }
    }

    pub fn to_stack(&self) -> (Compound, Compound) {
        let mut data = self.item_tag.clone();
        self.store(&mut data);
        (data, self.components.clone())
    }

    fn store(&self, data: &mut Compound) {
        let items = self.items.iter().map(|(slot, item)| {
            let mut item = item.clone();
            item.insert("Slot".into(), Tag::Byte(*slot as i8));
            Tag::Compound(item)
        });
        data.insert("size".into(), Tag::Int(self.size() as i32));
        data.insert("Items".into(), Tag::List(items.collect()));
    }

    fn item(&self, slot: usize) -> Option<&Compound> {
        let found = self.items.iter().find(|(at, _)| usize::from(*at) == slot);
        found.map(|(_, item)| item)
    }

    /// Whether no slot is empty.
    fn is_full(&self) -> bool {
        self.items.len() >= self.size()
    }

    /// The stacks in it that are of one of the items `ids`.
    fn of(&self, ids: &[String]) -> Vec<Compound> {
        let is_one = |item: &&Compound| {
            let Some(Tag::String(id)) = item.get(&"id".into()) else {
                return false;
            };
            let Ok(id) = id.to_string() else {
                return false;
            };
            // A command may leave out whose item it is.
            let plain = |full: &String| full.strip_prefix("minecraft:") == Some(&*id);
            ids.iter().any(|full| *full == *id || plain(full))
        };
        let items = self.items.iter().map(|(_, item)| item);
        items.filter(is_one).cloned().collect()
    }

    fn put(&mut self, slot: usize, item: Option<Compound>) {
        self.items.retain(|(at, _)| usize::from(*at) != slot);
        if let Some(item) = item {
            self.items.push((slot as u8, item));
            self.items.sort_by_key(|(at, _)| *at);
        }
    }
}

fn number(tag: Option<&Tag>) -> i64 {
    match tag {
        Some(Tag::Byte(n)) => (*n).into(),
        Some(Tag::Short(n)) => (*n).into(),
        Some(Tag::Int(n)) => (*n).into(),
        Some(Tag::Long(n)) => *n,
        _ => 0,
    }
}

/// The special form and the items of saved data. What cannot be a slot is left out.
fn load(data: &Compound) -> (bool, Vec<(u8, Compound)>) {
    let mut items: Vec<(u8, Compound)> = Vec::new();
    if let Some(Tag::List(saved)) = data.get(&"Items".into()) {
        for item in saved {
            let Tag::Compound(item) = item else {
                continue;
            };
            let mut item = item.clone();
            let slot = number(item.remove(&"Slot".into()).as_ref());
            let free = |slot: u8| items.iter().all(|(at, _)| *at != slot);
            if let Ok(slot) = u8::try_from(slot)
                && usize::from(slot) < inventory::SPECIAL
                && free(slot)
            {
                items.push((slot, item));
            }
        }
    }
    items.sort_by_key(|(slot, _)| *slot);
    let last = items.last().map(|(slot, _)| usize::from(*slot));
    let shiny = number(data.get(&"shiny".into())) != 0;
    let size = number(data.get(&"size".into()));
    (inventory::is_special(shiny, size, last), items)
}

fn compound(data: &Compound, key: &str) -> Compound {
    match data.get(&key.into()) {
        Some(Tag::Compound(found)) => found.clone(),
        _ => Compound::new(),
    }
}

/// Four ints as [`ints`] makes them.
fn uuid(ints: &[i32]) -> Option<u128> {
    let ints = <[i32; 4]>::try_from(ints).ok()?;
    Some(
        ints.into_iter()
            .fold(0, |uuid, int| uuid << 32 | u128::from(int as u32)),
    )
}

static CONTENTS: AttachmentType<Contents> = AttachmentType {
    namespace: "openblocks",
    name: "luggage",
    default: Contents::default,
    codec: Some(AttachmentCodec {
        encode: |contents| {
            let mut saved = Compound::new();
            saved.insert("shiny".into(), Tag::Byte(contents.special.into()));
            contents.store(&mut saved);
            for (key, part) in [
                ("ItemTag", &contents.item_tag),
                ("ItemComponents", &contents.components),
            ] {
                if !part.is_empty() {
                    saved.insert(key.into(), Tag::Compound(part.clone()));
                }
            }
            Ok(saved)
        },
        decode: |saved| Ok(Contents::from_save(saved)),
    }),
    copy_on_death: false,
    sync: false,
};

/// What a client has to know to draw one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Wire)]
pub struct Look {
    pub special: bool,
    pub owner: Option<u128>,
}

pub static LOOK: AttachmentType<Look> = AttachmentType {
    namespace: "openblocks",
    name: "luggage_look",
    default: Look::default,
    codec: Some(AttachmentCodec {
        encode: |look| {
            let mut told = Compound::new();
            told.insert("special".into(), Tag::Byte(look.special.into()));
            if let Some(owner) = look.owner {
                told.insert("owner".into(), Tag::IntArray(ints(owner).to_vec()));
            }
            Ok(told)
        },
        decode: |told| {
            Ok(Look {
                special: number(told.get(&"special".into())) != 0,
                owner: match told.get(&"owner".into()) {
                    Some(Tag::IntArray(owner)) => uuid(owner),
                    _ => None,
                },
            })
        },
    }),
    copy_on_death: false,
    sync: true,
};

/// What it is doing. Never saved, as in the original.
#[derive(Clone, Debug, Default, PartialEq)]
struct Mind {
    age: i32,
    follow: follow::Follow,
    /// Where it last found a way to its owner.
    way_from: Option<[f64; 3]>,
    item: Option<EntityRef>,
    last_steps: i32,
    since_sound: i32,
    steps: Steps,
    was: Option<[f64; 3]>,
}

static MIND: AttachmentType<Mind> = AttachmentType {
    namespace: "openblocks",
    name: "luggage_mind",
    default: Mind::default,
    codec: None,
    copy_on_death: false,
    sync: false,
};

fn holder(mob: EntityRef) -> Holder {
    Holder::Entity(mob.id())
}

/// None when it is gone or dying, so that nothing goes in or out any more, or when its data cannot
/// be read.
pub fn read(host: &mut dyn ServerHost, mob: EntityRef) -> Option<Contents> {
    if mob.is_alive(&*host) != Some(true) {
        return None;
    }
    match CONTENTS.get(host.attachments(), holder(mob)) {
        Ok(contents) => Some(contents),
        Err(error) => {
            log::warn!("{KIND}: its contents cannot be read: {error:?}");
            None
        }
    }
}

/// What `look` finds in the contents, without a copy of them: a full luggage is large, and its tick
/// asks often. None as from [`read`].
fn seen<R>(host: &mut dyn ServerHost, mob: EntityRef, look: impl Fn(&Contents) -> R) -> Option<R> {
    if mob.is_alive(&*host) != Some(true) {
        return None;
    }
    let lent = CONTENTS.with_decoded(host.attachments(), holder(mob), |known| known.map(&look));
    match lent {
        Ok(Some(answer)) => Some(answer),
        // Not read since it was loaded: the engine keeps it from now on.
        _ => read(host, mob).as_ref().map(look),
    }
}

/// None when nothing was changed.
pub fn edit<R>(
    host: &mut dyn ServerHost,
    mob: EntityRef,
    change: impl FnOnce(&mut Contents) -> R,
) -> Option<R> {
    let mut contents = read(host, mob)?;
    let answer = change(&mut contents);
    match CONTENTS.set(host.attachments(), holder(mob), contents) {
        Ok(()) => Some(answer),
        Err(error) => {
            log::error!("{KIND}: its contents cannot be written: {error:?}");
            None
        }
    }
}

// ---- its inventory ---------------------------------------------------------

struct Items(EntityRef);

impl Items {
    fn stack(&self, host: &mut dyn ServerHost, slot: usize) -> Option<ItemStack> {
        let item = seen(host, self.0, |contents| contents.item(slot).cloned())??;
        ItemStack::from_nbt(&*host, &item)
    }

    /// Whether the slot holds something, be it of an item the game no longer has.
    fn taken(&self, host: &mut dyn ServerHost, slot: usize) -> bool {
        seen(host, self.0, |contents| contents.item(slot).is_some()) != Some(false)
    }

    fn set(&self, host: &mut dyn ServerHost, slot: usize, stack: Option<ItemStack>) -> bool {
        let item = match stack {
            Some(stack) => match stack.to_nbt(&*host) {
                Some(item) => Some(item),
                None => return false,
            },
            None => None,
        };
        edit(host, self.0, |contents| contents.put(slot, item)).is_some()
    }
}

/// The most of it a slot takes. A stack may say so itself.
fn most(host: &dyn Host, resource: &ItemResource) -> u32 {
    let own = resource.to_stack(1).and_then(|stack| {
        let patch = stack.components()?;
        let own = number(patch.as_nbt().get(&"minecraft:max_stack_size".into()));
        u32::try_from(own).ok().filter(|own| *own > 0)
    });
    let most = own.or_else(|| host.max_stack_size(resource.item()));
    most.unwrap_or(1).min(64)
}

impl ResourceHandler<ItemResource> for Items {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        seen(host, self.0, Contents::size).unwrap_or(0)
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        self.stack(host, index)
            .map(|stack| ItemResource::of(&stack))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        self.stack(host, index).map_or(0, |stack| stack.count())
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> u32 {
        if index < self.size(host) {
            most(&*host, resource)
        } else {
            0
        }
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let most = self.capacity(host, index, resource);
        let held = match self.stack(host, index) {
            Some(held) if ItemResource::of(&held) == *resource => held.count(),
            Some(_) => return 0,
            None if self.taken(host, index) => return 0,
            None => 0,
        };
        let more = inventory::room(held, most).min(amount);
        if more > 0 && self.set(host, index, resource.to_stack(held + more)) {
            more
        } else {
            0
        }
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let Some(held) = self.stack(host, index) else {
            return 0;
        };
        if ItemResource::of(&held) != *resource {
            return 0;
        }
        let less = held.count().min(amount);
        let left = held.count() - less;
        let left = if left > 0 {
            resource.to_stack(left)
        } else {
            None
        };
        if less > 0 && self.set(host, index, left) {
            less
        } else {
            0
        }
    }
}

// ---- its tick --------------------------------------------------------------

struct Luggage;

#[mod_api::horizon_part]
impl EntityPart for Luggage {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.entity);
    }
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    r.entity_part(KIND, Luggage);
    // As in the type's file, whose own values are not live ones.
    let speed = vec![("minecraft:movement_speed".into(), SPEED)];
    if let Err(error) = r.declare_entity_attributes(NAME, WOLF, speed) {
        log::error!("{KIND} has no attributes: {error:?}");
    }
    // The game's own answer for a living thing is what it wears.
    r.entity_capability_before_game(&ENTITY_ITEMS, KIND, |_, mob, ()| Some(Box::new(Items(mob))));
}

fn tick(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let level = entity.level(&*host)?;
    let at = entity.position(&*host)?;
    let (mob, living) = (host.mob(entity)?, host.living(entity)?);
    let mut mind = MIND.get(host.attachments(), holder(entity)).ok()?;
    if mind.age == 0 {
        // A summoned one is tame too, only without an owner, and has its contents to show.
        living.set_tamed(host, true);
        mob.set_persistence_required(host);
        first_contents(host, entity);
    }
    mind.age = mind.age.wrapping_add(1).max(1);
    mind.since_sound = mind.since_sound.saturating_add(1);
    only_floats(host, mob);
    screen::moved(entity, at);
    tell(host, entity, living);
    if living.alive(&*host) != Some(false) {
        let was = mind.was.replace(at).unwrap_or(at);
        let way = [at[0] - was[0], at[2] - was[2]];
        footstep::walk(host, entity, level, at, way, &mut mind.steps);
        if mob.no_ai(&*host) != Some(true) {
            let luggage = Walker {
                entity,
                mob,
                living,
                level,
                at,
            };
            luggage.follow(host, &mut mind);
            luggage.collect(host, &mut mind);
        }
    }
    let _ = MIND.set(host.attachments(), holder(entity), mind);
    None
}

/// Water is no way for it (`setAvoidsWater` in the constructor), unless it follows its owner or is in
/// the water already.
fn avoid_water(host: &mut dyn ServerHost, entity: EntityRef, mob: MobRef, follows: bool) {
    const NO_WAY: f32 = -1.0;
    let cost = if follows {
        0.0
    } else if entity.is_in_water(&*host) == Some(true) {
        PathType::Water.malus()
    } else {
        NO_WAY
    };
    if mob.pathfinding_malus(&*host, PathType::Water) != Some(cost) {
        mob.set_pathfinding_malus(host, PathType::Water, cost);
    }
}

/// One the item did not make has what `/summon` was told in the original's own words (`shiny`,
/// `Items`, `ItemTag`), or nothing.
fn first_contents(host: &mut dyn ServerHost, entity: EntityRef) {
    let known = CONTENTS.get_existing(host.attachments(), holder(entity));
    if matches!(known, Ok(None)) {
        let told = entity.nbt(host).unwrap_or_default();
        edit(host, entity, |now| *now = Contents::from_save(&told));
    }
}

/// Takes the wolf's goals out, which come with every load and every `/data merge`.
fn only_floats(host: &mut dyn ServerHost, mob: MobRef) {
    let goals = mob.goals(&*host).unwrap_or_default();
    for goal in goals.iter().filter(|goal| goal.id != FLOATS) {
        mob.remove_goal(host, goal.id);
    }
    for goal in mob.target_goals(&*host).unwrap_or_default() {
        mob.remove_target_goal(host, goal.id);
    }
    if goals.iter().all(|goal| goal.id != FLOATS) {
        mob.add_goal(host, 1, &GoalSpec::Float);
    }
}

fn tell(host: &mut dyn ServerHost, entity: EntityRef, living: LivingRef) {
    let Some(special) = seen(host, entity, |contents| contents.special) else {
        return;
    };
    let look = Look {
        special,
        owner: living.owner(&*host),
    };
    let told = LOOK.get_existing(host.attachments(), holder(entity));
    if !matches!(told, Ok(Some(told)) if told == look)
        && let Err(error) = LOOK.set(host.attachments(), holder(entity), look)
    {
        log::warn!("{KIND}: its look is not told: {error:?}");
    }
}

/// An item that lies there, where, and what it is.
type Lying = (EntityRef, [f64; 3], ItemStack);

struct Walker {
    entity: EntityRef,
    mob: MobRef,
    living: LivingRef,
    level: LevelRef,
    at: [f64; 3],
}

impl Walker {
    fn idle(&self, host: &dyn ServerHost) -> bool {
        self.mob.is_done(host) != Some(false)
    }

    /// Where the owner is, when they are in this level.
    fn owner(&self, host: &dyn ServerHost) -> Option<[f64; 3]> {
        let owner = host.player(self.living.owner(host)?)?;
        let here = owner.level(host)?.dimension() == self.level.dimension();
        let there = here && owner.is_spectator(host) != Some(true);
        owner.entity().position(host).filter(|_| there)
    }

    fn follow(&self, host: &mut dyn ServerHost, mind: &mut Mind) {
        let owner = self.owner(&*host);
        let far = owner.map(|to| ox::luggage::container::distance_squared(self.at, to));
        let may_start = mind.age % TASKS == 0;
        let step = mind.follow.tick(far, self.idle(&*host), may_start);
        // Before any search of this tick, be it for the owner or for an item.
        avoid_water(host, self.entity, self.mob, mind.follow.follows());
        match step {
            follow::Step::Nothing => {}
            follow::Step::Stop => {
                self.mob.stop(host);
                let nowhere = follow::led_nowhere(mind.way_from.take(), self.at);
                if let (true, Some(to), Some(far)) = (nowhere, owner, far) {
                    self.jump(host, to, far);
                }
            }
            follow::Step::Search => {
                let (Some(to), Some(far)) = (owner, far) else {
                    return;
                };
                let found = self.mob.move_to(host, to, follow::SPEED) && !self.idle(&*host);
                mind.way_from = found.then_some(self.at);
                if !found {
                    self.jump(host, to, far);
                }
            }
        }
    }

    fn jump(&self, host: &mut dyn ServerHost, owner: [f64; 3], far: f64) {
        let tied = self.entity.leash_holder(&*host) != Some(LeashHolder::Unleashed);
        if !follow::jumps(far, tied) {
            return;
        }
        let level = self.level;
        let place = follow::places(owner).find(|&[x, y, z]| {
            let stands =
                level.block_face_sturdy(&*host, [x, y - 1, z], BlockFace::Up, SupportType::Full);
            let blocked = |y| level.is_redstone_conductor(&*host, [x, y, z]) != Some(false);
            stands == Some(true) && !blocked(y) && !blocked(y + 1)
        });
        if let Some([x, y, z]) = place {
            let to = [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5];
            self.entity.teleport_to(host, to, None);
            self.mob.stop(host);
        }
    }

    fn collect(&self, host: &mut dyn ServerHost, mind: &mut Mind) {
        let Some(item) = mind.item else {
            if mind.age % TASKS == 0 && self.idle(&*host) {
                mind.item = self.search(host);
            }
            return;
        };
        let there = item.position(&*host);
        let there = there.filter(|_| host.entity_is_valid(item));
        let reached = there.is_some_and(|to| collect::reaches(self.at, to));
        if reached {
            // What does not fit stays, and the next search leaves it alone.
            self.eat(host, item, mind);
        } else if !self.idle(&*host) {
            mind.last_steps = 0;
            return;
        } else if let Some(to) = there
            && mind.last_steps < collect::LAST_STEPS
            && collect::walks_on(self.at, to)
        {
            mind.last_steps += 1;
            let _ = self.mob.set_wanted_position(host, to, collect::SPEED);
            return;
        }
        self.mob.stop(host);
        mind.item = None;
        mind.last_steps = 0;
    }

    /// The nearest item it has room for, with the path to it begun.
    fn search(&self, host: &mut dyn ServerHost) -> Option<EntityRef> {
        let [low, high] = collect::field(self.at);
        let mut items = Vec::new();
        for entity in self.level.entities_in(&*host, low, high)? {
            let Some(item) = host.item_entity(entity) else {
                continue;
            };
            let lies = !is_picture(&*host, item)
                && entity.on_ground(&*host) == Some(true)
                && entity.is_in_water(&*host) != Some(true);
            if let (true, Some(at), Some(stack)) =
                (lies, entity.position(&*host), item.stack(&*host))
            {
                items.push((entity, at, stack));
            }
        }
        self.keep_with_room(host, &mut items);
        let items = items.into_iter().map(|(item, at, _)| (item, at));
        let item = collect::nearest(self.at, items)?;
        let to = item.position(&*host)?;
        let begun = self.mob.move_to(host, to, collect::SPEED);
        (begun || collect::reaches(self.at, to)).then_some(item)
    }

    /// Leaves only what it has room for. One look at the contents answers for all of them, and only
    /// its stacks of the same items are copied: a full luggage asks every third tick.
    fn keep_with_room(&self, host: &mut dyn ServerHost, lie: &mut Vec<Lying>) {
        if lie.is_empty() {
            return;
        }
        let ids = lie.iter().map(|(.., stack)| stack.item().id(&*host));
        let mut ids: Vec<String> = ids.map(|id| id.to_string()).collect();
        ids.sort();
        ids.dedup();
        let like = seen(host, self.entity, |contents| {
            contents.is_full().then(|| contents.of(&ids))
        });
        let like = match like {
            // It is gone.
            None => return lie.clear(),
            // An empty slot takes anything.
            Some(None) => return,
            Some(Some(like)) => like,
        };
        let like = like
            .iter()
            .filter_map(|item| ItemStack::from_nbt(&*host, item));
        let like: Vec<_> = like
            .map(|held| (ItemResource::of(&held), held.count()))
            .collect();
        lie.retain(|(.., stack)| {
            let resource = ItemResource::of(stack);
            let mut same = like.iter().filter(|(held, _)| *held == resource);
            let least = same.next().map(|(_, count)| *count);
            let least = same.fold(least, |least, (_, count)| least.min(Some(*count)));
            least.is_some_and(|least| least < most(&*host, &resource))
        });
    }

    /// Takes what fits of the item; the rest stays where it lies.
    fn eat(&self, host: &mut dyn ServerHost, entity: EntityRef, mind: &mut Mind) -> Option<()> {
        let item = host.item_entity(entity)?;
        let stack = item.stack(&*host)?;
        let (count, resource) = (stack.count(), ItemResource::of(&stack));
        let inside = Items(self.entity);
        let eaten = host.transaction(|host, tx| {
            let eaten = inside.insert_any(host, tx, &resource, count);
            let left = count.saturating_sub(eaten);
            let done = match resource.to_stack(left).filter(|_| left > 0) {
                _ if eaten == 0 => true,
                Some(rest) => item.set_stack(host, rest) == Ok(true),
                None => entity.discard(host),
            };
            if done { Ok(eaten) } else { Err(()) }
        });
        if eaten.unwrap_or(0) == 0 {
            return None;
        }
        if collect::heard(mind.since_sound) {
            let food = host
                .item_default_component(stack.item(), "minecraft:food")
                .is_some();
            let sound = if food {
                collect::EATS_FOOD
            } else {
                collect::EATS_ITEM
            };
            let pitch = collect::pitch(roll(host, self.level));
            self.level
                .play_sound(host, sound, self.at, SoundSource::Neutral, 0.5, pitch);
            mind.since_sound = 0;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apple(count: i32) -> Compound {
        let mut item = Compound::new();
        item.insert("id".into(), Tag::String("minecraft:apple".into()));
        item.insert("count".into(), Tag::Int(count));
        item
    }

    #[test]
    fn everything_comes_back_from_the_save() {
        let mut tag = Compound::new();
        tag.insert("Note".into(), Tag::Int(7));
        let mut contents = Contents {
            special: true,
            item_tag: tag.clone(),
            components: tag,
            ..Contents::default()
        };
        contents.put(53, Some(apple(3)));
        contents.put(2, Some(apple(64)));
        let codec = CONTENTS.codec.as_ref().unwrap();
        let saved = (codec.encode)(&contents).unwrap();
        assert_eq!(saved.get(&"size".into()), Some(&Tag::Int(54)));
        assert_eq!((codec.decode)(&saved).unwrap(), contents);
        let (data, components) = contents.to_stack();
        assert_eq!(Contents::from_stack(data, components), contents);
    }

    #[test]
    fn only_stacks_of_the_same_item_are_looked_at() {
        let mut contents = Contents::default();
        contents.put(4, Some(apple(3)));
        let mut short = apple(5);
        short.insert("id".into(), Tag::String("apple".into()));
        contents.put(9, Some(short.clone()));
        let of = |id: &str| contents.of(&[id.to_owned()]);
        assert_eq!(of("minecraft:apple"), [apple(3), short]);
        assert!(of("minecraft:stone").is_empty() && of("openblocks:apple").is_empty());
    }

    #[test]
    fn a_full_one_has_no_empty_slot() {
        let mut contents = Contents::default();
        for slot in 0..27 {
            assert!(!contents.is_full());
            contents.put(slot, Some(apple(1)));
        }
        assert!(contents.is_full());
        contents.special = true;
        assert!(!contents.is_full());
    }

    #[test]
    fn the_owner_comes_back_as_told() {
        let codec = LOOK.codec.as_ref().unwrap();
        let owner = Some(0x8000_0001_ffff_ffff_0000_0002_8000_0000);
        for owner in [owner, None] {
            let look = Look {
                special: true,
                owner,
            };
            let told = (codec.encode)(&look).unwrap();
            assert_eq!((codec.decode)(&told).unwrap(), look);
        }
    }

    #[test]
    fn bad_data_is_left_out() {
        let slot = |slot: Tag| {
            let mut item = apple(1);
            item.insert("Slot".into(), slot);
            Tag::Compound(item)
        };
        let mut data = Compound::new();
        let items = vec![
            slot(Tag::Byte(-1)),
            slot(Tag::Int(54)),
            slot(Tag::Byte(3)),
            slot(Tag::Byte(3)),
            Tag::Int(1),
        ];
        data.insert("Items".into(), Tag::List(items));
        let contents = Contents::from_stack(data, Compound::new());
        assert_eq!(contents.items, [(3, apple(1))]);
        assert!(!contents.special && contents.item_tag.is_empty());
        assert_eq!(contents.size(), 27);
    }

    #[test]
    fn the_type_file_has_the_originals_numbers() {
        let file =
            include_str!("../../../content/data/openblocks/horizon/entity_type/luggage_mob.json");
        let file: serde_json::Value = serde_json::from_str(file).unwrap();
        let of = |name: &str| file[name].as_f64();
        assert_eq!((of("width"), of("height")), (Some(0.5), Some(0.5)));
        let speed = &file["attributes"]["minecraft:movement_speed"];
        assert_eq!(speed.as_f64(), Some(SPEED));
        assert_eq!(file["template"].as_str(), Some(WOLF));
    }
}
