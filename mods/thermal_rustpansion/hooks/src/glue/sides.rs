//! Which sides of a machine items go in and out of, the wrapper the engine's container is reached
//! through, and the automatic output and input between the machine and its neighbours.

use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::game::face;
use rekkit_hooks::{Game, Stack, machine};
use std::cell::Cell;
use thermal::machine::{Kind, Machine, Recipe, Tier};
use thermal::recipes;

/// The machine in a block entity's data, or a new one where none is saved yet.
pub fn from_nbt(kind: Kind, nbt: &Compound) -> Machine {
    machine::load::<Machine>(nbt).unwrap_or_else(|| Machine::new(kind, Tier::Basic))
}

/// The machine as its block entity holds it at `pos`.
pub fn load(game: &mut Game, kind: Kind, pos: [i32; 3]) -> Machine {
    game.native_with_mod_block_entity(pos, |other| from_nbt(kind, &other.nbt))
        .unwrap_or_else(|| Machine::new(kind, Tier::Basic))
}

/// Whether the game's tags put `id` in the tag `tag` (without '#').
pub fn tagged(game: &Game, id: &str, tag: &str) -> bool {
    let Some(item) = game.key(id) else {
        return false;
    };
    let tags = game.host.tags();
    let key = Identifier::parse(tag).ok().and_then(|id| tags.key(&id));
    key.and_then(|key| tags.is_in_tag(item, key)) == Some(true)
}

/// The size an item stacks to.
pub fn stack_size(game: &Game, id: &str) -> u32 {
    game.key(id)
        .and_then(|key| game.host.max_stack_size(key))
        .unwrap_or(64)
}

/// Whether `id` is an ingredient of `kind`.
pub fn takes(game: &Game, kind: Kind, id: &str) -> bool {
    if kind == Kind::Furnace {
        return smelted(game, id).is_some();
    }
    recipes::is_input(kind, id, &|item: &str, tag: &str| tagged(game, item, tag))
}

/// What the game's own furnace makes of one `id`.
fn smelted(game: &Game, id: &str) -> Option<Stack> {
    game.smelt(&Stack {
        item: id.to_string(),
        count: 1,
        damage: 0,
        extra: None,
    })
}

/// Whether the furnace's food augment takes `id`: it smelts into food.
fn is_food(game: &Game, id: &str) -> bool {
    smelted(game, id).is_some_and(|made| tagged(game, &made.item, "c:foods"))
}

/// The recipe for what lies in the machine: the game's smelting for the furnace, our tables for the others.
pub fn recipe(game: &Game, machine: &Machine) -> Option<Recipe> {
    let slots = &machine.inventory.slots;
    if machine.kind() != Kind::Furnace {
        return recipes::find(
            machine.kind(),
            slots,
            &|id: &str, tag: &str| tagged(game, id, tag),
            &|id: &str| stack_size(game, id),
        );
    }
    let input = slots
        .get(*machine.kind().spec().input_slots.first()?)?
        .as_ref()?;
    let made = held(game, &smelted(game, &input.item_id)?);
    let food = tagged(game, &made.item_id, "c:foods");
    Some(recipes::smelting(input, made, food))
}

/// A slot's stack as the machine keeps it.
pub fn held(game: &Game, stack: &Stack) -> Held {
    Held {
        item_id: stack.item.clone(),
        count: stack.count,
        damage: stack.damage as u16,
        max_stack_size: stack_size(game, &stack.item),
        extra: stack.extra.clone(),
    }
}

/// A container slot's stack as the machine keeps it.
pub fn held_of(game: &Game, item: &ItemStack) -> Held {
    held(game, &game.stack(item))
}

/// A slot's stack as the game's stack, for moving it to a neighbour.
fn as_stack(held: &Held) -> Stack {
    Stack {
        item: held.item_id.clone(),
        count: held.count,
        damage: u32::from(held.damage),
        extra: held.extra.clone(),
    }
}

/// The engine's stack for a slot's stack, if the engine builds one.
pub fn engine_stack(game: &Game, held: &Held) -> Option<ItemStack> {
    game.engine(&as_stack(held))
}

fn neighbour(pos: [i32; 3], dir: Side) -> [i32; 3] {
    let [x, y, z] = dir.offset();
    [pos[0] + x, pos[1] + y, pos[2] + z]
}

pub(super) fn side_of(face: mod_api::Direction) -> Side {
    use mod_api::Direction as Face;
    match face {
        Face::Down => Side::Down,
        Face::Up => Side::Up,
        Face::North => Side::North,
        Face::South => Side::South,
        Face::West => Side::West,
        Face::East => Side::East,
    }
}

/// Moves finished items out to the neighbours on the sides that allow it, up to `auto_transfer`.
pub fn auto_output(game: &mut Game, pos: [i32; 3], machine: &mut Machine) {
    if !machine.flags.auto_output {
        return;
    }
    let mut left = machine.auto_transfer();
    // An input side gives its ingredients to a hopper, but the machine never pushes them out itself.
    let inputs = machine.kind().spec().input_slots;
    for dir in Side::ALL {
        let near = neighbour(pos, dir);
        for slot in 0..machine.inventory.slots.len() {
            if left == 0 {
                return;
            }
            if inputs.contains(&slot) || !machine.may_extract(dir, slot) {
                continue;
            }
            let Some(item) = machine.inventory.slots[slot].as_ref() else {
                continue;
            };
            let mut stack = as_stack(item);
            stack.count = stack.count.min(left);
            let sent = stack.count;
            let rest = game
                .native_insert_item(near, face(dir.opposite()), stack)
                .map_or(0, |rest| rest.count);
            let moved = sent - rest;
            if moved == 0 {
                continue;
            }
            left -= moved;
            if let Some(item) = machine.inventory.slots[slot].as_mut() {
                item.count -= moved;
                if item.count == 0 {
                    machine.inventory.slots[slot] = None;
                }
            }
        }
    }
}

/// Pulls ingredients in from the neighbours on the sides that allow it, up to `auto_transfer`.
pub fn auto_input(game: &mut Game, pos: [i32; 3], machine: &mut Machine) {
    if !machine.flags.auto_input {
        return;
    }
    let mut left = machine.auto_transfer();
    for dir in Side::ALL {
        if left == 0 {
            return;
        }
        let near = neighbour(pos, dir);
        let there = face(dir.opposite());
        let Some(views) = game.native_container_slots(near, there) else {
            continue;
        };
        for view in views {
            if left == 0 {
                return;
            }
            let Some(stack) = view.stack else {
                continue;
            };
            if !takes(game, machine.kind(), &stack.item) {
                continue;
            }
            let max = stack_size(game, &stack.item);
            let Some(target) = (0..machine.inventory.slots.len()).find(|&t| {
                machine.may_insert(dir, t)
                    && match &machine.inventory.slots[t] {
                        None => true,
                        Some(held) => {
                            held.item_id == stack.item
                                && u32::from(held.damage) == stack.damage
                                && held.extra == stack.extra
                                && held.count < max
                        }
                    }
            }) else {
                continue;
            };
            let have = machine.inventory.slots[target]
                .as_ref()
                .map_or(0, |held| held.count);
            let want = stack.count.min(left).min(max - have);
            let probe = Stack {
                count: want,
                ..stack.clone()
            };
            if game.engine(&probe).is_none() {
                continue;
            }
            let taken = game.native_extract_item(near, there, view.slot, want);
            if taken == 0 {
                continue;
            }
            left -= taken;
            match machine.inventory.slots[target].as_mut() {
                Some(held_now) => held_now.count += taken,
                None => {
                    machine.inventory.slots[target] = Some(Held {
                        count: taken,
                        ..self::held(game, &probe)
                    });
                }
            }
        }
    }
}

thread_local! {
    /// Set while a wrapper asks the engine for the container under it, so the wrapper is skipped.
    static ASKING_GAME: Cell<bool> = const { Cell::new(false) };
}

/// The engine's container of a machine, reached through its sides: an insert or extract goes
/// through the engine's own handler, so its transactions and drops apply.
pub struct Forward {
    kind: Kind,
    at: BlockSide,
    own: Capability<dyn ResourceHandler<ItemResource>>,
}

/// The wrapper for the machine at `at`. The engine's own handler is asked under a flag, so this
/// provider answers nothing for that inner question and the game's container answers it.
pub fn provide(
    kind: Kind,
    host: &mut dyn ServerHost,
    at: BlockSide,
) -> Option<Box<dyn ResourceHandler<ItemResource>>> {
    if ASKING_GAME.with(Cell::get) {
        return None;
    }
    ASKING_GAME.with(|asking| asking.set(true));
    let own = at.level.capability(host, &ITEMS, at.pos, at.side);
    ASKING_GAME.with(|asking| asking.set(false));
    Some(Box::new(Forward {
        kind,
        at,
        own: own?,
    }))
}

impl Forward {
    /// The machine's rules for this side, read from its block entity.
    fn rules(&self, host: &mut dyn ServerHost) -> Option<(Machine, Side)> {
        let face = self.at.side?;
        let mut game = Game::at(host, self.at.level);
        Some((load(&mut game, self.kind, self.at.pos), side_of(face)))
    }

    fn shows(&self, host: &mut dyn ServerHost, slot: usize) -> bool {
        self.rules(host).is_some_and(|(machine, side)| {
            machine.may_insert(side, slot) || machine.may_extract(side, slot)
        })
    }

    fn gives(&self, host: &mut dyn ServerHost, slot: usize) -> bool {
        self.rules(host)
            .is_some_and(|(machine, side)| machine.may_extract(side, slot))
    }

    /// Whether the side takes `resource` into `slot`: the slot's rule and an ingredient.
    fn takes(&self, host: &mut dyn ServerHost, slot: usize, resource: &ItemResource) -> bool {
        let Some((machine, side)) = self.rules(host) else {
            return false;
        };
        if !machine.may_insert(side, slot) {
            return false;
        }
        let game = Game::at(host, self.at.level);
        resource
            .to_stack(1)
            .map(|stack| game.stack(&stack).item)
            .is_some_and(|id| {
                takes(&game, self.kind, &id) && (!machine.flags.food || is_food(&game, &id))
            })
    }
}

impl ResourceHandler<ItemResource> for Forward {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        self.own.size(host)
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        if !self.shows(host, index) {
            return None;
        }
        self.own.resource(host, index)
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        if !self.shows(host, index) {
            return 0;
        }
        self.own.amount(host, index)
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> u32 {
        if !self.takes(host, index, resource) {
            return 0;
        }
        self.own.capacity(host, index, resource)
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        if !self.takes(host, index, resource) {
            return 0;
        }
        self.own.insert(host, tx, index, resource, amount)
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        if !self.gives(host, index) {
            return 0;
        }
        self.own.extract(host, tx, index, resource, amount)
    }
}
