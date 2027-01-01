use super::{effects, screen};
use advanced_rustchines::machine::{State, World};
use advanced_rustchines::{MACHINES, Machine};
use mod_api::*;
use rekkit_core::eu::Buffer;
use rekkit_core::inventory::ItemStack as Item;
use rekkit_hooks::{Entity, Game, bridge, detonation, eu_machine};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

const SPEED: &str = "speed";
const PROGRESS: &str = "progress";
const SUPPLEMENT: &str = "supplement_left";

const PICKUP_ALL: i32 = 6;

pub fn register(r: &mut dyn Registrar) {
    detonation::register_burst(r);
    for (name, machine) in MACHINES {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, MachineBlock(machine)) {
            log::error!("advanced_rustchines:{name}: {error:?}");
        }
        eu_machine::joins_asking(
            r,
            &entity,
            eu_machine::everywhere,
            detonation::overload,
            demand,
        );
        let id = format!("advanced_rustchines:{name}");
        let block = r.block_key(&id);
        r.block_container(&block, container(machine, &id));
        r.menu_part(&id, SlotRules(machine));
    }
}

fn demand(buffer: &Buffer) -> i32 {
    if buffer.energy > buffer.capacity - buffer.max_in {
        0
    } else {
        buffer.demand()
    }
}

fn container(machine: Machine, menu: &str) -> ModContainer {
    let [below, above, around]: [&[usize]; 3] = match machine {
        Machine::RotaryMacerator => [&[2], &[0, 1], &[2, 3]],
        Machine::SingularityCompressor => [&[1], &[0], &[2]],
        Machine::CentrifugeExtractor => [&[1], &[0], &[2, 3, 4]],
    };
    let slots = machine.slot_count();
    ModContainer {
        slots,
        menu: Some(menu.into()),
        inputs: (0..slots).collect(),
        outputs: (0..slots).collect(),
        faces: [below, above, around, around, around, around].map(<[usize]>::to_vec),
    }
}

struct SlotRules(Machine);

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main && self.0.outputs().contains(&event.slot) {
            event.may_place = false;
        }
    }
}

struct MachineBlock(Machine);

#[mod_api::horizon_part]
impl BlockPart for MachineBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for MachineBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(&mut game, event.pos, &mut entity, self.0);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        effects::hum(host, event.pos, event.state, self.0);
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let output = self.0.outputs().contains(&(event.slot as usize));
        output.then_some(false)
    }

    fn menu_quick_move_v2(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuQuickMoveV2Event<'_>,
    ) -> Flow {
        let Some(held) = event.stack.as_ref() else {
            return Flow::Continue;
        };
        if event.slot >= event.container_slots {
            let first = self.0.upgrades().start;
            let to = if is_upgrade(&held.item().id(&*host).to_string()) {
                first..first + 3
            } else {
                Machine::INPUT..Machine::INPUT + 1
            };
            put(&*host, &mut event.entity.items, to, event.stack);
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen::screen(self.0))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        screen::draw(self.0, event);
    }
}

fn is_upgrade(id: &str) -> bool {
    matches!(
        id,
        "inrustrialcraft_2:overclocker_upgrade"
            | "inrustrialcraft_2:transformer_upgrade"
            | "inrustrialcraft_2:energy_storage_upgrade"
    )
}

fn put(
    host: &dyn Host,
    items: &mut [Option<ItemStack>],
    to: Range<usize>,
    stack: &mut Option<ItemStack>,
) {
    let slots = items.get_mut(to).unwrap_or_default();
    for there in slots.iter_mut().flatten() {
        let Some(held) = stack.as_ref().filter(|held| held.is_stackable_with(there)) else {
            continue;
        };
        let most = host.max_stack_size(held.item()).unwrap_or(64);
        let count = held.count().min(most.saturating_sub(there.count()));
        if count > 0 && there.grow(count).is_ok() {
            *stack = stack.take().and_then(|held| held.shrink(count));
        }
    }
    if let Some(empty) = slots.iter_mut().find(|slot| slot.is_none()) {
        *empty = stack.take();
    }
}

fn load(nbt: &Compound) -> State {
    let int = |key: &str| match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    };
    State {
        speed: int(SPEED),
        progress: int(PROGRESS),
        supplement_left: int(SUPPLEMENT),
        active: false,
    }
}

fn save(nbt: &mut Compound, state: &State) {
    for (key, value) in [
        (SPEED, state.speed),
        (PROGRESS, state.progress),
        (SUPPLEMENT, state.supplement_left),
    ] {
        nbt.insert(key.into(), Tag::Int(value));
    }
}

fn seen(game: &Game, item: &ItemStack) -> Item {
    let most = game.host.max_stack_size(item.item()).unwrap_or(64);
    bridge::stack(&game.stack(item)).with_max_stack(most)
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, machine: Machine) {
    let mut state = load(&entity.nbt);
    state.active = game.native_block_property(pos, "active").as_deref() == Some("true");
    let mut buffer = eu_machine::load(&entity.nbt);
    let before: Vec<Option<Item>> = (0..machine.slot_count())
        .map(|slot| Some(seen(game, entity.items.get(slot)?.as_ref()?)))
        .collect();
    let mut slots = before.clone();
    let done = state.tick(machine, &mut buffer, &mut slots, &Around { game, pos });
    if done.items_changed {
        for (slot, (new, old)) in slots.iter().zip(&before).enumerate() {
            if new != old
                && let Some(there) = entity.items.get_mut(slot)
            {
                *there = new
                    .as_ref()
                    .and_then(|item| game.engine(&bridge::engine_stack(item)));
            }
        }
    }
    if done.active_changed {
        let active = if state.active { "true" } else { "false" };
        game.native_set_block_property(pos, "active", active);
    }
    if done.interrupted {
        effects::interrupted(game, pos, machine);
    }
    save(&mut entity.nbt, &state);
    eu_machine::store(&mut entity.nbt, &buffer);
    entity.data = screen::data(&state, &buffer);
}

struct Around<'a, 'b> {
    game: &'a Game<'b>,
    pos: [i32; 3],
}

impl Around<'_, '_> {
    fn engine(&self, item: &Item) -> Option<ItemStack> {
        self.game.engine(&bridge::engine_stack(item))
    }
}

impl World for Around<'_, '_> {
    fn tagged(&self, item: &str, tag: &str) -> bool {
        let tags = self.game.host.tags();
        let key = Identifier::parse(tag).ok().and_then(|id| tags.key(&id));
        let found = self.game.key(item).zip(key);
        found.and_then(|(item, tag)| tags.is_in_tag(item, tag)) == Some(true)
    }

    fn max_stack(&self, item: &str) -> Option<u32> {
        let key = self.game.key(item)?;
        Some(self.game.host.max_stack_size(key).unwrap_or(64))
    }

    fn remainder(&self, item: &Item) -> Option<Item> {
        let left = self
            .game
            .host
            .item_crafting_remainder(&self.engine(item)?)?;
        Some(seen(self.game, &left))
    }

    fn charge(&self, item: &Item) -> i32 {
        self.engine(item)
            .map_or(0, |item| eu_machine::charge_of(&item))
    }

    fn set_charge(&self, item: &mut Item, charge: i32) {
        if let Some(mut stack) = self.engine(item) {
            eu_machine::set_charge(&mut stack, charge);
            *item = seen(self.game, &stack);
        }
    }

    fn powered(&self) -> bool {
        self.game.native_neighbor_signal(self.pos) > 0
    }
}

type Opened = HashMap<u128, (LevelRef, [i32; 3])>;

static OPENED: LazyLock<Mutex<Opened>> = LazyLock::new(Mutex::default);

fn opened_machines() -> MutexGuard<'static, Opened> {
    OPENED.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn opened(host: &dyn ServerHost, event: &PlayerContainerOpenEvent<'_>) {
    let place = event
        .pos
        .filter(|_| Machine::from_id(event.menu).is_some())
        .and_then(|pos| Some((host.level(event.dimension)?, pos)));
    let mut opened = opened_machines();
    match place {
        Some(place) => opened.insert(event.player, place),
        None => opened.remove(&event.player),
    };
}

pub fn server_stopped() {
    opened_machines().clear();
}

pub fn clicked(host: &mut dyn ServerHost, event: &ContainerClickEvent<'_>) {
    let Ok(slot) = usize::try_from(event.slot) else {
        return;
    };
    let place = opened_machines().get(&event.player).copied();
    let Some((level, pos)) = place.filter(|_| event.window != 0) else {
        return;
    };
    let mut game = Game::at(host, level);
    let machine = Machine::from_id(&game.native_block(pos));
    let Some(supplement) = machine.and_then(Machine::supplement) else {
        return;
    };
    let Some(held) = game.item_slot(pos, supplement as u32) else {
        return;
    };
    let gathered = event.mode == PICKUP_ALL
        && event.carried.is_some_and(|carried| {
            let most = game.host.max_stack_size(carried.item()).unwrap_or(64);
            carried.count() < most && carried.is_stackable_with(&held)
        });
    if slot != supplement && !gathered {
        return;
    }
    let mut seen = Some(seen(&game, &held));
    let begun = game.native_with_mod_block_entity(pos, |entity| {
        let mut state = load(&entity.nbt);
        let begun = state.click_supplement(&mut seen);
        if begun {
            save(&mut entity.nbt, &state);
        }
        begun
    });
    if begun == Some(true) && !game.set_item_slot(pos, supplement as u32, held.shrink(1)) {
        log::error!("the supplement at {pos:?} was not used up");
    }
}
