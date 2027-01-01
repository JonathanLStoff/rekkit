use super::slots::{self, Slots};
use super::{grid, screen, wrench};
use charging_rustbench::bench::{SLOTS, SOURCE, UPGRADES, accepts, pipes_take, shift_click_slots};
use charging_rustbench::{BENCHES, Bench};
use mod_api::*;
use rekkit_hooks::{Entity, Game, detonation, eu_machine};
use std::ops::Range;

const MENU: &str = "charging_rustbench:charging_bench";

pub fn register(r: &mut dyn Registrar, ic2: bool) {
    detonation::register_burst(r);
    r.menu_part(MENU, SlotRules);
    for (name, bench) in BENCHES {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        let part = BenchBlock {
            bench,
            source: slots::source_items(r, ic2),
            upgrades: slots::upgrade_items(r, ic2),
        };
        if let Err(error) = r.block_entity_part(&entity, part) {
            log::error!("charging_rustbench:{name}: {error:?}");
        }
        grid::joins(r, &entity, bench);
        let block = r.block_key(&format!("charging_rustbench:{name}"));
        r.block_container(&block, container());
    }
}

fn container() -> ModContainer {
    ModContainer {
        slots: SLOTS,
        menu: Some(MENU.into()),
        inputs: (0..SLOTS).collect(),
        outputs: (0..SLOTS).filter(|&slot| pipes_take(slot)).collect(),
        faces: std::array::from_fn(|_| (0..SLOTS).collect()),
    }
}

struct SlotRules;

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        let item = event.stack.item();
        event.may_place &= accepts(event.slot, &item.id(host));
    }
}

struct BenchBlock {
    bench: Bench,
    source: Vec<ItemKey>,
    upgrades: Vec<ItemKey>,
}

#[mod_api::horizon_part]
impl BlockPart for BenchBlock {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        wrench::used(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BenchBlock {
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
        tick(&mut game, event.pos, &mut entity, self.bench);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let slot = event.slot as usize;
        let taken = match slot {
            SOURCE => &self.source,
            _ if UPGRADES.contains(&slot) => &self.upgrades,
            _ => return None,
        };
        (!taken.contains(&event.stack.item())).then_some(false)
    }

    fn menu_quick_move_v2(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuQuickMoveV2Event<'_>,
    ) -> Flow {
        if event.slot < event.container_slots {
            return Flow::Continue;
        }
        let Some(held) = event.stack.as_ref() else {
            return Flow::Continue;
        };
        let to = shift_click_slots(&held.item().id(&*host));
        put(&*host, &mut event.entity.items, to, event.stack);
        Flow::Cancel
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen::screen())
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        screen::draw(event);
    }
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

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, bench: Bench) {
    let mut buffer = eu_machine::load(&entity.nbt);
    let powered = game.native_neighbor_signal(pos) > 0;
    let items = &mut entity.items;
    let done = game.host.transaction(|host, tx| {
        let mut slots = Slots::new(host, tx, items);
        let mut after = buffer;
        let done = bench.tick(&mut after, powered, &mut slots);
        let changed = slots.finish(&done);
        Ok::<_, ()>((after, done.packet, changed))
    });
    if let Ok((after, packet, changed)) = done {
        buffer = after;
        if let Some(changed) = changed {
            entity.items = changed;
        }
        buffer.energy -= grid::send(game, pos, packet);
    }
    eu_machine::store(&mut entity.nbt, &buffer);
    entity.data = vec![bench.bolt(buffer.energy, buffer.capacity)];
}
