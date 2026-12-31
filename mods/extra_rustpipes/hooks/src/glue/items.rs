use super::pipes::{At, gives, is_pipe, next};
use super::{dice, draw, on, screens, teleport};
use ap::distributor::Turns;
use ap::{Direction, Family, Kind, filter};
use mod_api::*;
use rekkit_core::inventory::ItemStack as Stack;
use rekkit_core::pipe::extract;
use rekkit_core::pipe::item_kinds;
use rekkit_core::pipe::items::{Around, ItemPipe, NORMAL_SPEED, Out, Travelling};
use rekkit_core::pipe::mj::{self as power, Power};
use rekkit_core::util::XorShift64;
use rekkit_hooks::{Entity, Game, bridge, conduit, game, machine};
use std::cell::{Cell, RefCell};

const NUMBERS: &str = "dist";
const COUNT: &str = "count";
const STORED: &str = "mj";
const LOST_AT: &str = "mj_lost_at";

const PULLED: &str = "pulled";

pub fn busy(nbt: &Compound) -> bool {
    nbt.contains_key(&"state".into()) || power(nbt).stored > 0.0
}

pub fn power(nbt: &Compound) -> Power {
    let stored = match nbt.get(&STORED.into()) {
        Some(Tag::Float(bits)) => f32::from_bits(*bits),
        Some(Tag::Int(mj)) => *mj as f32,
        _ => 0.0,
    };
    Power {
        stored,
        lost_at: long(nbt, LOST_AT),
    }
}

pub fn set_power(nbt: &mut Compound, power: &Power) {
    nbt.insert(STORED.into(), Tag::Float(power.stored.to_bits()));
    nbt.insert(LOST_AT.into(), Tag::Long(power.lost_at));
}

fn long(nbt: &Compound, key: &str) -> i64 {
    match nbt.get(&key.into()) {
        Some(Tag::Long(value)) => *value,
        _ => 0,
    }
}

pub fn turns(nbt: &Compound) -> Turns {
    let numbers = match nbt.get(&NUMBERS.into()) {
        Some(Tag::IntArray(numbers)) => numbers.as_slice().try_into().ok(),
        _ => None,
    };
    let count = super::int(nbt, COUNT);
    let whole = Turns::default();
    Turns {
        numbers: numbers.unwrap_or(whole.numbers),
        count,
    }
}

pub fn set_turns(nbt: &mut Compound, turns: &Turns) {
    nbt.insert(NUMBERS.into(), Tag::IntArray(turns.numbers.into()));
    nbt.insert(COUNT.into(), Tag::Int(turns.count));
}

pub fn enter(game: &mut Game, pos: [i32; 3], from: Direction, stack: Stack) -> bool {
    let kind = Kind::from_id(&game.native_block(pos));
    if kind.is_none_or(|kind| kind.acts_as().family != Family::Items) {
        return false;
    }
    let entered = game.native_with_mod_block_entity(pos, |entity| {
        let mut items: ItemPipe = machine::load(&entity.nbt).unwrap_or_default();
        items.enter(stack, from, NORMAL_SPEED);
        machine::store(&mut entity.nbt, &items);
    });
    entered.is_some()
}

struct Beside<'a, 'g> {
    game: RefCell<&'a mut Game<'g>>,
    at: &'a At,
    dice: XorShift64,

    turns: RefCell<Turns>,
    open: Cell<Direction>,

    then: Cell<Direction>,
}

impl Around for Beside<'_, '_> {
    fn exits(&self) -> u8 {
        if self.at.kind == Kind::Distributor {
            let takes = |side| self.at.feeds(side);
            let mut turns = self.turns.borrow_mut();
            let open = turns.open(self.then.get(), takes);
            self.open.set(open);
            let done = turns.sent(open);
            self.then
                .set(if done { turns.next(open, takes) } else { open });
            return open.bit();
        }
        if self.at.kind == Kind::ItemsTeleport {
            return 0;
        }
        let pipe = self.at.kind.acts_as();
        let mut out = self.at.joined;
        for side in Direction::ALL {
            if self.at.kind == Kind::AdvancedWood && !item_kinds::open(pipe, self.at.facing, side) {
                out &= !side.bit();
            }
        }
        out
    }

    fn accepts(&self, side: Direction, stack: &Stack) -> bool {
        if !self.at.joins(side) || self.at.kind == Kind::Distributor && side != self.open.get() {
            return false;
        }
        let game = &mut *self.game.borrow_mut();
        let face = game::face(side.opposite());
        conduit::item_joins(game, self.at.pos, side)
            || game.native_fits(next(self.at.pos, side), face, &bridge::engine_stack(stack))
    }

    fn random(&mut self, below: u32) -> u32 {
        (self.dice.next_u64() % u64::from(below.max(1))) as u32
    }
}

pub fn tick(game: &mut Game, at: &mut At, entity: &mut Entity) {
    let mut items: ItemPipe = machine::load(&entity.nbt).unwrap_or_default();
    if at.kind == Kind::AdvancedWood {
        pull(game, at, entity, &mut items);
    }
    if matches!(at.kind, Kind::ItemsTeleport | Kind::AdvancedInsertion) {
        items.items.retain_mut(|item| {
            item.progress > 0.0
                || match at.kind {
                    Kind::ItemsTeleport => {
                        !teleport::send(game, at.pos, &bridge::engine_stack(&item.stack))
                    }
                    _ => stash(game, at.pos, item),
                }
        });
    }
    if at.kind == Kind::Distributor {
        for item in &mut items.items {
            item.blacklist.clear();
        }
    }
    if !items.items.is_empty() {
        let new = items.items.iter().any(|item| item.progress <= 0.0);
        let first = at.facing.unwrap_or(Direction::Down);
        let mut around = Beside {
            dice: dice(game.game_time(), at.pos),
            game: RefCell::new(&mut *game),
            at,
            turns: RefCell::new(turns(&entity.nbt)),
            open: Cell::new(first),
            then: Cell::new(first),
        };
        let done = items.tick(at.kind.acts_as(), &mut around);
        let (turns, then) = (around.turns.into_inner(), around.then.get());
        if at.kind == Kind::Distributor {
            set_turns(&mut entity.nbt, &turns);
            at.point(game, Some(then));
        }
        let mut back = false;
        for out in done {
            match out {
                Out::Leave { item, side } => back |= leave(game, at.pos, &mut items, item, side),
                Out::Drop(item) => {
                    game.pop_resource(at.pos, bridge::engine_stack(&item.stack));
                }
                Out::Explode => burst(game, at.pos),
            }
        }
        if new || back {
            game.sync(at.pos);
        }
    }
    if items.items.is_empty() {
        entity.nbt.remove(&"state".into());
    } else {
        for item in &items.items {
            let id = item.stack.item_id.to_string();
            if game::known_key(&id).is_none() {
                game.key(&id);
            }
        }
        machine::store(&mut entity.nbt, &items);
    }
}

fn stash(game: &mut Game, pos: [i32; 3], item: &mut Travelling) -> bool {
    let mut dice = dice(game.game_time(), pos);
    let mut sides = Vec::from(Direction::ALL);
    sides.retain(|&side| side != item.from && !is_pipe(game, next(pos, side)));
    while let Some(side) = draw(&mut sides, &mut dice) {
        let face = game::face(side.opposite());
        let left =
            game.native_insert_item(next(pos, side), face, bridge::engine_stack(&item.stack));
        match left {
            Some(left) => item.stack.count = left.count,
            None => return false,
        }
    }
    true
}

fn leave(
    game: &mut Game,
    pos: [i32; 3],
    items: &mut ItemPipe,
    mut item: Travelling,
    side: Direction,
) -> bool {
    let (to, face) = (next(pos, side), game::face(side.opposite()));
    let stack = bridge::engine_stack(&item.stack);
    if conduit::item_pass(game, pos, side, &stack) {
        return false;
    }
    if game.native_container_slots(to, face).is_none() {
        game.pop_resource(to, stack);
        return false;
    }
    match game.native_insert_item(to, face, stack) {
        Some(left) => {
            item.stack.count = left.count;
            items.reverse(item);
            true
        }
        None => false,
    }
}

fn burst(game: &mut Game, pos: [i32; 3]) {
    let center = pos.map(f64::from);
    let blocks = ExplosionInteraction::Block;
    let settings = ExplosionSettings::default();
    let level = game.level;
    if let Err(error) = level.explode(game.host, None, center, 1.0, false, blocks, settings) {
        log::error!("no explosion at {pos:?}: {error:?}");
    }
}

fn pull(game: &mut Game, at: &At, entity: &mut Entity, items: &mut ItemPipe) {
    let (mut power, now) = (power(&entity.nbt), game.game_time());
    let mut last = long(&entity.nbt, PULLED);
    let ready = power.works(&filter::POWER) && power::due(&mut last, now, filter::LATENCY);
    entity.nbt.insert(PULLED.into(), Tag::Long(last));
    if let Some(side) = at.facing.filter(|&side| ready && gives(game, at, side)) {
        let (from, face) = (next(at.pos, side), game::face(side.opposite()));
        let filters = screens::filters(&entity.nbt);
        let exclude = on(&entity.nbt, screens::EXCLUDE);
        let views = game.native_container_slots(from, face).unwrap_or_default();
        let slots: Vec<(usize, Stack)> = views
            .iter()
            .filter_map(|view| Some((view.slot, bridge::stack(view.stack.as_ref()?))))
            .filter(|(slot, stack)| {
                filter::lets(&filters, exclude, stack, |a, b| potion(a) == potion(b))
                    && comes_out(game, from, face, *slot)
            })
            .take(1)
            .collect();
        match extract::wood(slots.iter().map(|(slot, stack)| (*slot, stack)), &mut power) {
            Some(take) => {
                let taken = game.native_extract_item(from, face, take.slot, take.count);
                let from = slots.iter().find(|(slot, _)| *slot == take.slot);
                if let (Some((_, stack)), 1..) = (from, taken) {
                    let mut stack = stack.clone();
                    stack.count = taken;
                    items.enter(stack, side, NORMAL_SPEED);
                }
            }
            None => {
                power.spend(1.0, 1.0);
            }
        }
    }
    power.fade(&filter::POWER, now);
    set_power(&mut entity.nbt, &power);
}

fn potion(stack: &Stack) -> Option<Tag> {
    let components = rekkit_hooks::component_text::read(stack.extra.as_deref()?)?;
    components.get(&"minecraft:potion_contents".into()).cloned()
}

fn comes_out(game: &mut Game, pos: [i32; 3], face: mod_api::Direction, slot: usize) -> bool {
    let Some(items) = game.level.capability(game.host, &ITEMS, pos, Some(face)) else {
        return false;
    };
    let Some(resource) = items.resource(game.host, slot) else {
        return false;
    };
    let mut comes = false;
    let _ = game.host.transaction(|host, tx| {
        comes = items.extract(host, tx, slot, &resource, 1) > 0;
        Err::<(), _>(())
    });
    comes
}

pub fn drops(nbt: &Compound) -> Vec<ItemStack> {
    let items = machine::load::<ItemPipe>(nbt).unwrap_or_default().items;
    let stacks = items.iter().map(|item| bridge::engine_stack(&item.stack));
    stacks
        .filter_map(|stack| game::build(game::known_key(&stack.item)?, &stack))
        .collect()
}
