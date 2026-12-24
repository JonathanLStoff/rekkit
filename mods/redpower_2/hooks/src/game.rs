//! The calls the machine glue makes on the world, over the public mod API. Names match the
//! 26.3 mixin glue so its logic ports unchanged.

use crate::component_text;
use mod_api::{
    BlockUpdateFlags, ClientHost, Compound, Direction, EntityRef, EntityUuid, EquipmentSlot,
    HostTransaction, ITEMS, Identifier, ItemKey, ItemPlace, ItemResource, ItemStack, LevelRef,
    LightLayer, NeighbourUpdate, ParticleKey, ParticleOptions, PlayerRef, RecipeInput, ServerHost,
    SoundSource, Tag, Text,
};
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

pub type Entity = mod_api::ModBlockEntity;

/// An item stack by id, as the domain logic and the glue see it.
#[derive(Clone, Debug, PartialEq)]
pub struct Stack {
    pub item: String,
    pub count: u32,
    pub damage: u32,
    /// Its other components, as `component_text` writes them.
    pub extra: Option<String>,
}

/// One slot of a container as a face sees it.
pub struct SlotView {
    pub slot: usize,
    pub stack: Option<Stack>,
}

/// Another block's block entity: its saved compound.
pub struct Other {
    pub nbt: Compound,
}

/// The items seen so far, for the hooks whose host cannot look one up (a removed block entity's).
static KEYS: Mutex<BTreeMap<String, ItemKey>> = Mutex::new(BTreeMap::new());

pub fn remember(id: &str, key: ItemKey) {
    if let Ok(mut keys) = KEYS.lock()
        && !keys.contains_key(id)
    {
        keys.insert(id.to_string(), key);
    }
}

/// The key of an item that went through the mod before.
pub fn known_key(id: &str) -> Option<ItemKey> {
    KEYS.lock().ok()?.get(id).copied()
}

/// Vanilla's dust, from when the mod registered.
pub static DUST: OnceLock<ParticleKey> = OnceLock::new();

pub struct Game<'a> {
    pub host: &'a mut dyn ServerHost,
    pub level: LevelRef,
    /// The player whose click or break is being handled.
    pub player: Option<u128>,
    held: Option<Stack>,
}

impl<'a> Game<'a> {
    pub fn new(host: &'a mut dyn ServerHost) -> Option<Self> {
        let dimension = host.dimension();
        let level = host.level(dimension)?;
        Some(Self::at(host, level))
    }

    pub fn at(host: &'a mut dyn ServerHost, level: LevelRef) -> Self {
        Self {
            host,
            level,
            player: None,
            held: None,
        }
    }

    /// The game as `player` acts on it holding `held`.
    pub fn with_player(mut self, player: u128, held: Option<&ItemStack>) -> Self {
        self.player = Some(player);
        self.held = held.map(|s| self.stack(s));
        self
    }

    pub fn held(&self) -> Option<&Stack> {
        self.held.as_ref()
    }

    fn player_entity(&self) -> Option<EntityRef> {
        self.level
            .entity_by_uuid(&*self.host, EntityUuid(self.player?))
    }

    /// One use of the tool in the player's main hand.
    pub fn damage_held(&mut self, amount: i32) {
        let Some(living) = self.player_entity().and_then(|e| self.host.living(e)) else {
            return;
        };
        let left = living.hurt_and_break(self.host, EquipmentSlot::MainHand, amount);
        self.held = left.map(|s| self.stack(&s));
    }

    /// The player's [yaw, pitch].
    pub fn look(&self) -> Option<[f32; 2]> {
        self.player_entity()?.rotation(&*self.host)
    }

    /// Where the player stands.
    pub fn feet(&self) -> Option<[f64; 3]> {
        self.player_entity()?.position(&*self.host)
    }

    pub fn native_chat(&mut self, line: &str) {
        if let Some(player) = self.player.and_then(|id| self.host.player(id)) {
            let _ = player.tell(self.host, Text::literal(line));
        }
    }

    pub fn item_id(&self, key: ItemKey) -> String {
        key.id(&*self.host)
    }

    pub fn key(&self, id: &str) -> Option<ItemKey> {
        let key = self.host.item_key(&Identifier::parse(id).ok()?)?;
        remember(id, key);
        Some(key)
    }

    pub fn stack(&self, s: &ItemStack) -> Stack {
        Stack {
            item: {
                let id = self.item_id(s.item());
                remember(&id, s.item());
                id
            },
            count: s.count(),
            damage: s.damage(),
            extra: s
                .components()
                .and_then(|c| component_text::write(c.as_nbt())),
        }
    }

    /// The engine stack for `s`.
    pub fn engine(&self, s: &Stack) -> Option<ItemStack> {
        build(self.key(&s.item)?, s)
    }

    pub fn native_block(&self, pos: [i32; 3]) -> String {
        match self.level.block(&*self.host, pos) {
            Some(key) => key.id(&*self.host),
            None => "minecraft:void_air".into(),
        }
    }

    pub fn native_block_property(&self, pos: [i32; 3], key: &str) -> Option<String> {
        self.level.block_property(&*self.host, pos, key)
    }

    /// True when the property changed.
    pub fn native_set_block_property(&mut self, pos: [i32; 3], key: &str, value: &str) -> bool {
        if self.native_block_property(pos, key).as_deref() == Some(value) {
            return false;
        }
        self.host.set_block_property(pos, key, value)
    }

    pub fn set_block(&mut self, pos: [i32; 3], block: &str) -> bool {
        let mut name = Compound::default();
        name.insert("Name".into(), Tag::String(block.into()));
        let Some(state) = self.host.block_state_from_nbt(&name) else {
            return false;
        };
        self.level
            .set_block(
                self.host,
                pos,
                state,
                BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
            )
            .unwrap_or(false)
    }

    pub fn is_block(&self, id: &str) -> bool {
        self.host.block_key(id).is_some()
    }

    /// Whether the block at `at`, which lies `d` of the one that asks, powers it.
    pub fn signal(&self, at: [i32; 3], d: rp2::Direction) -> bool {
        let signal = self
            .level
            .signal(&*self.host, at, crate::glue::world::face(d));
        signal.is_some_and(|s| s > 0)
    }

    pub fn native_neighbor_signal(&self, pos: [i32; 3]) -> i32 {
        self.level
            .best_neighbor_signal(&*self.host, pos)
            .unwrap_or(0)
    }

    pub fn native_update_signal_neighbors(&mut self, pos: [i32; 3]) {
        if let Some(state) = self.level.block_state(&*self.host, pos) {
            let _ = self
                .level
                .update_neighbors(self.host, pos, state, NeighbourUpdate::Neighbours);
        }
    }

    pub fn pop_resource(&mut self, pos: [i32; 3], stack: Stack) {
        if let Some(stack) = self.engine(&stack) {
            let _ = self.level.pop_resource(self.host, pos, stack);
        }
    }

    pub fn block_drops(&mut self, pos: [i32; 3]) -> Vec<Stack> {
        self.drops(pos, None)
    }

    pub fn block_drops_with(&mut self, pos: [i32; 3], tool: &Stack) -> Vec<Stack> {
        let tool = self.engine(tool);
        self.drops(pos, tool.as_ref())
    }

    fn drops(&mut self, pos: [i32; 3], tool: Option<&ItemStack>) -> Vec<Stack> {
        let drops = self.level.block_drops(self.host, pos, tool, None);
        let drops = drops.ok().flatten().unwrap_or_default();
        drops.iter().map(|s| self.stack(s)).collect()
    }

    /// The slots face `side` of the container at `pos` reaches; None without a container.
    pub fn native_container_slots(
        &mut self,
        pos: [i32; 3],
        side: Direction,
    ) -> Option<Vec<SlotView>> {
        let items = self.level.capability(self.host, &ITEMS, pos, Some(side))?;
        let size = items.size(self.host);
        Some(
            (0..size)
                .map(|slot| {
                    let count = items.amount(self.host, slot);
                    let stack = items
                        .resource(self.host, slot)
                        .filter(|_| count > 0)
                        .and_then(|r| r.to_stack(count))
                        .map(|s| self.stack(&s));
                    SlotView { slot, stack }
                })
                .collect(),
        )
    }

    /// Inserts into the container at `pos`; what did not fit comes back.
    pub fn native_insert_item(
        &mut self,
        pos: [i32; 3],
        side: Direction,
        stack: Stack,
    ) -> Option<Stack> {
        let Some(engine) = self.engine(&stack) else {
            return Some(stack);
        };
        let Some(items) = self.level.capability(self.host, &ITEMS, pos, Some(side)) else {
            return Some(stack);
        };
        let resource = ItemResource::of(&engine);
        let mut left = stack.count;
        let _ = self.host.transaction(|host, tx| {
            let size = items.size(host);
            // Matching stacks first, then empty slots.
            for empty in [false, true] {
                for i in 0..size {
                    if left > 0 && (items.amount(host, i) == 0) == empty {
                        left -= items.insert(host, tx, i, &resource, left).min(left);
                    }
                }
            }
            Ok::<_, ()>(())
        });
        (left > 0).then_some(Stack {
            count: left,
            ..stack
        })
    }

    /// Whether the container at `pos` takes any of `stack`: put in, then taken back.
    pub fn native_fits(&mut self, pos: [i32; 3], side: Direction, stack: &Stack) -> bool {
        let Some(engine) = self.engine(stack) else {
            return false;
        };
        let Some(items) = self.level.capability(self.host, &ITEMS, pos, Some(side)) else {
            return false;
        };
        let resource = ItemResource::of(&engine);
        let mut fits = false;
        let _ = self.host.transaction(|host, tx| {
            let size = items.size(host);
            fits = (0..size).any(|i| items.insert(host, tx, i, &resource, 1) > 0);
            Err::<(), _>(())
        });
        fits
    }

    pub fn native_extract_item(&mut self, pos: [i32; 3], side: Direction, slot: usize, count: u32) {
        let Some(items) = self.level.capability(self.host, &ITEMS, pos, Some(side)) else {
            return;
        };
        let Some(resource) = items.resource(self.host, slot) else {
            return;
        };
        let _ = self.host.transaction(|host, tx| {
            items.extract(host, tx, slot, &resource, count);
            Ok::<_, ()>(())
        });
    }

    /// Reads, and may change, the saved data of the block entity at `pos`.
    pub fn native_with_mod_block_entity<R>(
        &mut self,
        pos: [i32; 3],
        f: impl FnOnce(&mut Other) -> R,
    ) -> Option<R> {
        let entity = self.host.block_entity(self.level, pos)?;
        let before = entity.data(&*self.host)?;
        let mut other = Other {
            nbt: before.clone(),
        };
        let out = f(&mut other);
        if other.nbt != before {
            // All of it, not a merge: an entry that is gone must stay gone.
            if let Err(error) = entity.replace_data(self.host, other.nbt) {
                log::error!("redpower_2: the machine at {pos:?} was not saved: {error:?}");
            }
        }
        Some(out)
    }

    pub fn play_sound(&mut self, sound: &str, at: [f64; 3], volume: f32, pitch: f32) {
        self.level
            .play_sound(self.host, sound, at, SoundSource::Blocks, volume, pitch);
    }

    /// Sends clients the block entity at `pos` again.
    pub fn sync(&mut self, pos: [i32; 3]) {
        self.host.block_entity_sync(pos);
    }

    /// One grain of red dust at `at`.
    pub fn red_dust(&mut self, at: [f64; 3]) {
        let Some(ty) = DUST.get() else { return };
        let mut dust = ParticleOptions::simple(*ty);
        dust.color = [1.0, 0.0, 0.0, 1.0];
        self.level
            .send_particles(self.host, &dust, None, at, [0.05; 3], 0.0, 1);
    }

    pub fn game_time(&self) -> i64 {
        self.level.game_time(&*self.host).unwrap_or(0)
    }

    pub fn native_day_time(&self) -> i64 {
        self.level.day_time(&*self.host).unwrap_or(0)
    }

    /// (block light, sky light).
    pub fn native_light(&self, pos: [i32; 3]) -> (u8, u8) {
        let read = |layer| self.level.brightness(&*self.host, layer, pos).unwrap_or(0);
        (read(LightLayer::Block) as u8, read(LightLayer::Sky) as u8)
    }

    /// (rain, thunder), 0 to 1.
    pub fn native_weather(&self) -> (f32, f32) {
        self.level.weather(&*self.host).unwrap_or((0.0, 0.0))
    }

    /// (lowest y, height).
    pub fn native_world_height(&self) -> (i32, i32) {
        self.level.height(&*self.host).unwrap_or((-64, 384))
    }

    pub fn is_loaded(&self, pos: [i32; 3]) -> bool {
        self.level.is_loaded(&*self.host, pos)
    }

    pub fn smelt(&self, stack: &Stack) -> Option<Stack> {
        let input = RecipeInput::Single(self.engine(stack)?);
        let kind = Identifier::parse("minecraft:smelting").ok()?;
        let found = self.level.recipe_for(&*self.host, &kind, &input).ok()??;
        Some(self.stack(&found.output))
    }

    /// What slot `slot` of the block entity at `pos` holds.
    pub fn item_slot(&self, pos: [i32; 3], slot: u32) -> Option<ItemStack> {
        let entity = self.host.block_entity(self.level, pos)?;
        entity.item_slot(&*self.host, slot).ok().flatten()
    }

    /// All of the slots of the block entity at `pos`.
    pub fn item_slots(&self, pos: [i32; 3]) -> Vec<Option<ItemStack>> {
        let Some(entity) = self.host.block_entity(self.level, pos) else {
            return Vec::new();
        };
        (0..)
            .map_while(|i| entity.item_slot(&*self.host, i).ok())
            .collect()
    }

    /// False when the slot could not be written.
    pub fn set_item_slot(&mut self, pos: [i32; 3], slot: u32, stack: Option<ItemStack>) -> bool {
        let Some(entity) = self.host.block_entity(self.level, pos) else {
            return false;
        };
        self.host
            .transaction(|host, tx| entity.set_item_slot(host, tx, slot, stack))
            .is_ok()
    }

    /// Opens the menu of the block entity at `pos`.
    pub fn open_menu(&mut self, pos: [i32; 3], player: PlayerRef) -> bool {
        let entity = self.host.block_entity(self.level, pos);
        entity.is_some_and(|e| player.open_menu(self.host, e).unwrap_or(false))
    }

    pub fn is_creative(&self) -> bool {
        let player = self.player.and_then(|id| self.host.player(id));
        player.and_then(|p| p.is_creative(&*self.host)) == Some(true)
    }

    /// Puts `stack` in the player's main hand.
    pub fn set_held(&mut self, stack: &Stack) {
        let Some(living) = self.player_entity().and_then(|e| self.host.living(e)) else {
            return;
        };
        let new = self.engine(stack);
        if let Err(error) = living.set_equipment(self.host, EquipmentSlot::MainHand, new) {
            log::error!("redpower_2: the held item was not changed: {error:?}");
        }
    }

    fn slot_place(&self, slot: usize) -> Option<ItemPlace> {
        let player = self.player?;
        let slot = slot as i32;
        Some(ItemPlace::PlayerSlot { player, slot })
    }

    pub fn slot(&mut self, slot: usize) -> Option<Stack> {
        let stack = self.slot_place(slot)?.stack(&mut *self.host)?;
        Some(self.stack(&stack))
    }

    /// Puts `stack` in slot `slot` of the player's inventory.
    pub fn set_slot(&mut self, slot: usize, stack: Option<&Stack>) {
        let Some(place) = self.slot_place(slot) else {
            return;
        };
        let new = stack.and_then(|s| self.engine(s));
        let old = place.stack(&mut *self.host);
        let done = self.host.transaction(|host, tx| {
            if let Some(old) = &old {
                let was = ItemResource::of(old);
                if place.extract(host, tx, &was, old.count()) != old.count() {
                    return Err(());
                }
            }
            match &new {
                Some(new) => {
                    let put = place.insert(host, tx, &ItemResource::of(new), new.count());
                    if put == new.count() { Ok(()) } else { Err(()) }
                }
                None => Ok(()),
            }
        });
        if done.is_err() {
            log::error!("redpower_2: slot {slot} was not changed");
        }
    }

    pub fn is_sneaking(&self) -> bool {
        let player = self.player.and_then(|id| self.host.player(id));
        player.and_then(|p| p.is_secondary_use_active(&*self.host)) == Some(true)
    }

    /// Gives the player `stack` if all of it fits in their 36 slots.
    pub fn give_whole(&mut self, stack: &Stack) -> bool {
        const SLOTS: usize = 36;
        let player = self.player.and_then(|id| self.host.player(id));
        let Some((player, new)) = player.zip(self.engine(stack)) else {
            return false;
        };
        let Some(held) = player.inventory_slots(&*self.host) else {
            return false;
        };
        let held: Vec<Stack> = held
            .iter()
            .filter(|(slot, _)| (*slot as usize) < SLOTS)
            .map(|(_, s)| self.stack(s))
            .collect();
        let most = self.host.max_stack_size(new.item()).unwrap_or(1);
        let alike = held
            .iter()
            .filter(|s| s.item == stack.item && s.damage == stack.damage);
        let beside: u32 = alike.map(|s| most.saturating_sub(s.count)).sum();
        let room = beside + (SLOTS - held.len()) as u32 * most;
        room >= stack.count && player.give_stack(self.host, new).is_ok()
    }

    /// Into the player's inventory, or at their feet.
    pub fn give(&mut self, stack: &Stack) {
        let new = self.engine(stack);
        if let (Some(player), Some(new)) = (self.player.and_then(|id| self.host.player(id)), new)
            && player.give_stack(self.host, new).is_err()
        {
            log::error!("redpower_2: could not give {}", stack.item);
        }
    }

    /// Uses up one of the item in the player's main hand.
    pub fn consume_held(&mut self) -> bool {
        let Some(player) = self.player.and_then(|id| self.host.player(id)) else {
            return false;
        };
        if player.is_creative(&*self.host) == Some(true) {
            return true;
        }
        let Some(living) = self.player_entity().and_then(|e| self.host.living(e)) else {
            return false;
        };
        let hand = EquipmentSlot::MainHand;
        let left = living
            .equipment(&*self.host, hand)
            .and_then(|s| s.shrink(1));
        living.set_equipment(self.host, hand, left).is_ok()
    }
}

/// The engine stack for `s`, whose item is `key`.
/// A stack as a client sees it.
pub fn seen(host: &dyn ClientHost, s: &ItemStack) -> Stack {
    Stack {
        item: s.item().id(host),
        count: s.count(),
        damage: s.damage(),
        extra: s
            .components()
            .and_then(|c| component_text::write(c.as_nbt())),
    }
}

pub fn build(key: ItemKey, s: &Stack) -> Option<ItemStack> {
    let mut out = ItemStack::new(key, s.count)?;
    if let Some(components) = s.extra.as_deref().and_then(component_text::read)
        && let Err(error) = out.set_components(components)
    {
        log::error!(
            "redpower_2: the components of {} were lost: {error:?}",
            s.item
        );
    }
    if s.damage != out.damage() {
        out.set_damage(s.damage);
    }
    Some(out)
}
