//! What the machine files share: the rules' view of the game, the slots and tanks as the rules read
//! them, eject, sounds, and the block changes that structures are looked at for.

use super::structures;
use mod_api::*;
use rail::factory::{Out, Pile, Slot, World};
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_hooks::{Entity, Game, Stack, machine};

/// The rules' view of the game: tags, smelting, burn time, stack size and rolls.
pub struct Asked<'a, 'b>(pub &'a mut Game<'b>);

impl World for Asked<'_, '_> {
    fn tagged(&self, id: &str, tag: &str) -> bool {
        let Some(item) = self.0.key(id) else {
            return false;
        };
        let tags = self.0.host.tags();
        let key = Identifier::parse(tag).ok().and_then(|id| tags.key(&id));
        key.and_then(|key| tags.is_in_tag(item, key)) == Some(true)
    }

    fn smelted(&self, pile: &Pile) -> Option<Pile> {
        let made = self.0.smelt(&stack_of(pile))?;
        Some(pile_of(self.0, &made))
    }

    fn burn_time(&self, id: &str) -> u32 {
        self.0
            .key(id)
            .and_then(|key| self.0.host.item_burn_time(key))
            .map_or(0, |ticks| ticks.max(0) as u32)
    }

    fn stack_size(&self, id: &str) -> u32 {
        stack_size(self.0, id)
    }

    fn chance(&mut self) -> f32 {
        let level = self.0.level;
        let roll = level.with_random(self.0.host, |random| random.next_int_bound(1_000_000));
        roll.and_then(Result::ok)
            .map_or(0.0, |n| n.unsigned_abs() as f32 / 1_000_000.0)
    }
}

/// The size an item stacks to.
pub fn stack_size(game: &Game, id: &str) -> u32 {
    game.key(id)
        .and_then(|key| game.host.max_stack_size(key))
        .unwrap_or(64)
}

fn pile_of(game: &Game, stack: &Stack) -> Pile {
    Pile {
        id: stack.item.clone(),
        count: stack.count,
        most: stack_size(game, &stack.item),
        extra: stack.extra.clone(),
    }
}

fn stack_of(pile: &Pile) -> Stack {
    Stack {
        item: pile.id.clone(),
        count: pile.count,
        damage: 0,
        extra: pile.extra.clone(),
    }
}

/// The slots of a machine as the rules read them.
pub fn piles(game: &Game, items: &[Option<ItemStack>]) -> Vec<Slot> {
    items
        .iter()
        .map(|item| item.as_ref().map(|item| pile_of(game, &game.stack(item))))
        .collect()
}

/// Writes back the slots the rules changed. Every other slot keeps its item as it was, and a
/// changed one keeps its damage when it is still the same item; the components travel as `extra`.
pub fn write_back(game: &Game, before: &[Slot], after: &[Slot], items: &mut [Option<ItemStack>]) {
    for (i, (was, now)) in before.iter().zip(after).enumerate() {
        if was == now {
            continue;
        }
        let Some(slot) = items.get_mut(i) else {
            continue;
        };
        let Some(pile) = now else {
            *slot = None;
            continue;
        };
        let damage = slot
            .as_ref()
            .map(|old| game.stack(old))
            .filter(|old| old.item == pile.id)
            .map_or(0, |old| old.damage);
        let stack = Stack {
            item: pile.id.clone(),
            count: pile.count,
            damage,
            extra: pile.extra.clone(),
        };
        // A stack the engine will not build keeps its old item rather than losing the one it had.
        if let Some(made) = game.engine(&stack) {
            *slot = Some(made);
        }
    }
}

/// The mB of a single-tank machine's tank.
pub fn tank_mb(nbt: &Compound, capacity: u32) -> f32 {
    machine::tank(nbt, 0, capacity).amount_mb() as f32
}

/// Writes the mB of a single-tank machine's tank back as `fluid`. A machine with more tanks writes
/// all of them, since `set_tanks` replaces the list.
pub fn set_tank_mb(nbt: &mut Compound, fluid: &str, amount: f32, capacity: u32) {
    let mut tank = FluidTank::new(capacity);
    let mb = amount.round().clamp(0.0, capacity as f32) as u32;
    if mb > 0 {
        tank.contents = Some(FluidStack::new(fluid, mb));
    }
    machine::set_tanks(nbt, &[&tank]);
}

/// A tank's height in pixels of a gauge `px` high.
pub fn height(amount: f32, capacity: u32, px: f32) -> i32 {
    (amount * px / capacity as f32).round().clamp(0.0, px) as i32
}

/// Drops the items the rules ejected at the machine.
pub fn eject(game: &mut Game, pos: [i32; 3], out: &Out) {
    for pile in &out.eject {
        game.pop_resource(pos, stack_of(pile));
    }
}

/// Plays a sound at the machine.
pub fn sound(game: &mut Game, pos: [i32; 3], name: &str) {
    let at = pos.map(|v| f64::from(v) + 0.5);
    game.play_sound(name, at, 1.0, 1.0);
}

/// Queues a block that changed, and the six blocks beside it, to be looked at for structures.
pub fn changed(dimension: LevelDimension, pos: [i32; 3]) {
    let [x, y, z] = pos;
    for at in [
        pos,
        [x - 1, y, z],
        [x + 1, y, z],
        [x, y - 1, z],
        [x, y + 1, z],
        [x, y, z - 1],
        [x, y, z + 1],
    ] {
        structures::changed(dimension, at);
    }
}

/// Runs `tick` on a machine's block entity, with its items and tanks, and saves what it changed.
pub fn ticked(
    host: &mut dyn ServerHost,
    event: &mut BlockEntityTickEvent<'_>,
    tick: impl FnOnce(&mut Game, [i32; 3], &mut Entity),
) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
    tick(&mut game, event.pos, &mut entity);
    if *entity != *event.entity {
        *event.entity = (*entity).clone();
    }
}
