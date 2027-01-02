//! What a turtle does in the world (`TileEntityTurtle.updateCommands`).

use super::computers::{beside, front};
use super::turtle::{STATE, TURTLE};
use cc::turtle::{FULL, Motion, SLOTS, TIME, Task, Turtle, Upgrade, Way, fuel_of, grids};
use mod_api::*;
use rekkit_hooks::{Game, Stack, machine};

/// The player who holds the turtles' items.
const NOBODY: u128 = 0x6363_7475_7274_6c65_8000_0000_0000_0001;
/// Items that are used on the air ahead, not on a block.
const THROWN: [&str; 4] = ["bucket", "boat", "lily_pad", "glass_bottle"];
/// What blocks no turtle, though it is there.
const LOOSE: [&str; 6] = [
    "minecraft:item",
    "minecraft:experience_orb",
    "minecraft:arrow",
    "minecraft:spectral_arrow",
    "minecraft:painting",
    "minecraft:item_frame",
];

/// What came of a turtle's tick.
#[derive(Default)]
pub struct Step {
    /// The answer to a command.
    pub said: Option<(u32, bool)>,
    /// Where it went.
    pub moved: Option<[i32; 3]>,
}

struct Body<'a, 'g> {
    game: &'a mut Game<'g>,
    pos: [i32; 3],
    front: Direction,
    turtle: &'a mut Turtle,
}

/// Does the next command, when the last one is over.
pub fn step(game: &mut Game, pos: [i32; 3], turtle: &mut Turtle) -> Step {
    turtle.busy = turtle.busy.saturating_sub(1);
    let front = front(game, pos);
    if let Some((at, before)) = turtle.hunt.take() {
        // Drops come a tick after the blow.
        let mut body = Body {
            game,
            pos,
            front,
            turtle,
        };
        body.loot(at, &before);
        turtle.hunt = (turtle.busy > 1).then_some((at, before));
    }
    if turtle.busy > 0 {
        return Step::default();
    }
    let Some((task, number)) = turtle.take() else {
        return Step::default();
    };
    let mut body = Body {
        game,
        pos,
        front,
        turtle,
    };
    let (done, moved) = body.act(task);
    Step {
        said: number.map(|n| (n, done)),
        moved,
    }
}

fn centre(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|n| f64::from(n) + 0.5)
}

/// One block to `to`.
fn step_to(to: Direction) -> [f64; 3] {
    beside([0; 3], to).map(f64::from)
}

fn number(of: Direction) -> u8 {
    match of {
        Direction::Down => 0,
        Direction::Up => 1,
        Direction::North => 2,
        Direction::South => 3,
        Direction::West => 4,
        Direction::East => 5,
    }
}

/// The yaw and pitch of who looks that way.
fn look(to: Direction) -> [f32; 2] {
    match to {
        Direction::Down => [0.0, 90.0],
        Direction::Up => [0.0, -90.0],
        Direction::North => [180.0, 0.0],
        Direction::South => [0.0, 0.0],
        Direction::West => [90.0, 0.0],
        Direction::East => [270.0, 0.0],
    }
}

/// To the right of `front`, seen from above.
fn right_of(front: Direction) -> Direction {
    match front {
        Direction::North => Direction::East,
        Direction::East => Direction::South,
        Direction::South => Direction::West,
        _ => Direction::North,
    }
}

fn label(front: Direction) -> &'static str {
    match front {
        Direction::North => "north",
        Direction::West => "west",
        Direction::East => "east",
        _ => "south",
    }
}

fn same(a: &Stack, b: &Stack) -> bool {
    (&a.item, a.damage, &a.extra) == (&b.item, b.damage, &b.extra)
}

fn tagged(game: &Game, pos: [i32; 3], tag: &str) -> bool {
    let block = game.level.block(&*game.host, pos);
    block.and_then(|block| game.host.block_in_tag(block, tag)) == Some(true)
}

/// Nothing there that stops a turtle or a block: air, a liquid, fire, snow, grass.
fn open(game: &Game, pos: [i32; 3]) -> bool {
    game.native_block(pos) == "minecraft:air" || tagged(game, pos, "minecraft:replaceable")
}

/// What the tools may break besides what every one may (`TurtleSword` and the others go by material).
fn breaks(tool: &Upgrade, game: &Game, pos: [i32; 3]) -> bool {
    let tagged = |tag: &str| tagged(game, pos, tag);
    let block = game.native_block(pos);
    let block = block.strip_prefix("minecraft:").unwrap_or(&block);
    // shortcut: plants by the game's own list for swords, not by the old materials; add names if one is missed.
    let plant = tagged("minecraft:sword_efficient") || tagged("minecraft:leaves");
    let gourd = matches!(
        block,
        "cactus" | "pumpkin" | "carved_pumpkin" | "jack_o_lantern" | "melon"
    );
    let grass = matches!(block, "grass_block" | "vine");
    match tool.name {
        "sword" => (plant && !gourd) || grass || block == "cobweb" || tagged("minecraft:wool"),
        "hoe" => plant || gourd || grass,
        "shovel" => {
            plant || gourd || grass || (tagged("minecraft:mineable/shovel") && block != "clay")
        }
        _ => true,
    }
}

impl Body<'_, '_> {
    fn way(&self, way: Way) -> Direction {
        match way {
            Way::Front => self.front,
            Way::Back => self.front.opposite(),
            Way::Up => Direction::Up,
            Way::Down => Direction::Down,
        }
    }

    fn act(&mut self, task: Task) -> (bool, Option<[i32; 3]>) {
        let time = self.game.game_time();
        let done = match task {
            Task::Move(way) => {
                let to = self.way(way);
                self.turtle.motion = Some((Motion::Move(number(to)), time));
                let moved = self.go(to);
                if moved.is_some() {
                    self.turtle.busy = TIME;
                } else {
                    self.turtle.motion = None;
                }
                return (moved.is_some(), moved);
            }
            Task::Turn { right } => {
                let mut to = right_of(self.front);
                if !right {
                    to = to.opposite();
                }
                self.game
                    .native_set_block_property(self.pos, "facing", label(to));
                self.game.native_update_signal_neighbors(self.pos);
                let motion = if right { Motion::Right } else { Motion::Left };
                self.turtle.motion = Some((motion, time));
                true
            }
            Task::Dig(way) => self.with_tool(way, time, Self::dig),
            Task::Attack(way) => self.with_tool(way, time, Self::attack),
            Task::Place(way, text) => {
                let to = self.way(way);
                self.place(to, text.as_deref())
            }
            Task::Drop(way, count) => {
                let to = self.way(way);
                count == 0 || self.throw(to, count)
            }
            Task::Suck(way) => {
                let to = self.way(way);
                self.suck(to)
            }
            Task::Refuel(count) => self.refuel(count),
            Task::Transfer(slot, count) => {
                slot == self.turtle.selected || count == 0 || self.transfer(slot, count)
            }
            Task::Craft(count) => self.craft(count),
            // The rest takes no time.
            Task::Select(slot) => {
                self.turtle.selected = slot;
                return (true, None);
            }
            Task::Detect(way) => {
                let at = beside(self.pos, self.way(way));
                return (!open(self.game, at), None);
            }
            Task::Compare(way) => {
                let at = beside(self.pos, self.way(way));
                let same = match self.held() {
                    Some(held) => held.item == self.game.native_block(at),
                    None => open(self.game, at),
                };
                return (same, None);
            }
            Task::CompareTo(slot) => {
                let same = match (self.held(), self.slot(slot)) {
                    (Some(a), Some(b)) => a.item == b.item,
                    (a, b) => a.is_none() && b.is_none(),
                };
                return (same, None);
            }
        };
        if done {
            self.turtle.busy = TIME;
        }
        (done, None)
    }

    fn slot(&self, slot: u8) -> Option<Stack> {
        let stack = self.game.item_slot(self.pos, slot.into())?;
        Some(self.game.stack(&stack)).filter(|s| s.count > 0)
    }

    fn held(&self) -> Option<Stack> {
        self.slot(self.turtle.selected)
    }

    fn put(&mut self, slot: u8, stack: Option<&Stack>) {
        let stack = stack.filter(|s| s.count > 0);
        let stack = stack.and_then(|s| self.game.engine(s));
        self.game.set_item_slot(self.pos, slot.into(), stack);
    }

    fn most(&self, stack: &Stack) -> u32 {
        let key = self.game.key(&stack.item);
        let most = key.and_then(|key| self.game.host.max_stack_size(key));
        most.unwrap_or(FULL).min(FULL)
    }

    /// Puts `stack` into the slots from the selected one on; what did not fit comes back.
    fn keep(&mut self, stack: Stack) -> Option<Stack> {
        let first = self.turtle.selected;
        let slots = (0..SLOTS as u8).map(|n| (first + n) % SLOTS as u8);
        self.keep_in(stack, slots)
    }

    fn keep_in(&mut self, mut stack: Stack, slots: impl Iterator<Item = u8>) -> Option<Stack> {
        let most = self.most(&stack);
        for slot in slots {
            let there = self.slot(slot);
            let has = match &there {
                Some(there) if !same(there, &stack) => continue,
                there => there.as_ref().map_or(0, |s| s.count),
            };
            let moved = stack.count.min(most.saturating_sub(has));
            if moved > 0 {
                stack.count -= moved;
                let now = Stack {
                    count: has + moved,
                    ..stack.clone()
                };
                self.put(slot, Some(&now));
            }
            if stack.count == 0 {
                return None;
            }
        }
        Some(stack)
    }

    /// Into the slots, or out at the back.
    fn keep_or_spill(&mut self, stack: Stack) {
        if let Some(rest) = self.keep(stack) {
            self.spill(self.front.opposite(), &rest);
        }
    }

    /// `dropStackAsEntity`.
    fn spill(&mut self, to: Direction, stack: &Stack) {
        let Some(stack) = self.game.engine(stack) else {
            return;
        };
        let step = step_to(to);
        let at = centre(self.pos);
        let [x, y, z] = std::array::from_fn(|i| at[i] + step[i] * 0.45);
        let level = self.game.level;
        match level.spawn_item(self.game.host, x, y, z, stack, 30) {
            Ok(Some(item)) => {
                let speed = [step[0] * 0.35, step[1] * 0.55, step[2] * 0.35];
                item.set_velocity(self.game.host, speed);
            }
            other => log::error!("{TURTLE}: an item was not dropped: {other:?}"),
        }
        self.pop();
    }

    fn pop(&mut self) {
        let at = centre(self.pos);
        self.game
            .play_sound("minecraft:entity.item.pickup", at, 0.2, 2.0);
    }

    /// Up to `count` out of the selected slot.
    fn take(&mut self, count: u32) -> Option<Stack> {
        let mut held = self.held()?;
        let taken = Stack {
            count: held.count.min(count),
            ..held.clone()
        };
        held.count -= taken.count;
        self.put(self.turtle.selected, Some(&held));
        Some(taken)
    }

    /// `move`: the block goes, and all it has with it.
    fn go(&mut self, to: Direction) -> Option<[i32; 3]> {
        let at = beside(self.pos, to);
        let (bottom, height) = self.game.native_world_height();
        let inside = at[1] >= bottom && at[1] < bottom + height;
        if !inside || !self.game.is_loaded(at) || !open(self.game, at) {
            return None;
        }
        let low = at.map(|n| f64::from(n) + 0.125);
        let high = at.map(|n| f64::from(n) + 0.875);
        let there = self.game.level.entities_in(&*self.game.host, low, high);
        let blocked = there.unwrap_or_default().into_iter().any(|entity| {
            let kind = entity.kind(&*self.game.host);
            kind.is_none_or(|kind| !LOOSE.contains(&kind.id(&*self.game.host).as_str()))
        });
        if blocked || !self.turtle.burn(1) {
            return None;
        }
        let old = self.pos;
        let items = self.game.item_slots(old);
        let data = self
            .game
            .native_with_mod_block_entity(old, |entity| entity.nbt.clone())?;
        let facing = [("facing", label(self.front))];
        if !self.game.set_block_with(at, TURTLE, &facing) {
            return None;
        }
        let turtle = &*self.turtle;
        self.game.native_with_mod_block_entity(at, |entity| {
            entity.nbt = data;
            machine::put(&mut entity.nbt, STATE, turtle);
        });
        for (slot, stack) in items.into_iter().enumerate().take(SLOTS) {
            if stack.is_some() {
                self.game.set_item_slot(at, slot as u32, stack);
                self.game.set_item_slot(old, slot as u32, None);
            }
        }
        self.game.set_block(old, "minecraft:air");
        self.pos = at;
        Some(at)
    }

    /// The left tool, or else the right one.
    fn with_tool(
        &mut self,
        way: Way,
        time: i64,
        act: fn(&mut Self, Direction, &'static Upgrade) -> bool,
    ) -> bool {
        let to = self.way(way);
        let tools = self.turtle.sides().into_iter().flatten();
        let mut tools = tools.filter(|u| u.damage.is_some());
        let done = tools.any(|tool| act(self, to, tool));
        if done {
            self.turtle.motion = Some((Motion::Swing, time));
        }
        done
    }

    fn dig(&mut self, to: Direction, tool: &'static Upgrade) -> bool {
        let item = Stack {
            item: tool.item.into(),
            count: 1,
            damage: 0,
            extra: None,
        };
        let Some(item) = self.game.engine(&item) else {
            return false;
        };
        if tool.name == "hoe" && self.use_stack(to, &item).is_some() {
            return true;
        }
        let at = beside(self.pos, to);
        let level = self.game.level;
        let Some(state) = level.block_state(&*self.game.host, at) else {
            return false;
        };
        let hard = self.game.host.block_states().destroy_speed(state);
        let there = self.game.native_block(at) != "minecraft:air";
        if !there || hard.is_none_or(|h| h < 0.0) || !breaks(tool, self.game, at) {
            return false;
        }
        let states = self.game.host.block_states();
        let harvests = states.requires_correct_tool(state) == Some(false)
            || states.is_correct_tool_for_drops(state, &item) == Some(true);
        let drops = level.destroy_block(self.game.host, at, harvests, Some(&item), true);
        let drops = match drops {
            Ok(drops) => drops.unwrap_or_default(),
            Err(error) => {
                log::error!("{TURTLE}: could not dig at {at:?}: {error:?}");
                return false;
            }
        };
        // A liquid's block leaves the liquid.
        if self.game.native_block(at) != "minecraft:air" {
            self.game.set_block(at, "minecraft:air");
        }
        for drop in drops {
            let drop = self.game.stack(&drop);
            self.keep_or_spill(drop);
        }
        true
    }

    /// The first creature within a block.
    fn creature(&self, to: Direction) -> Option<EntityRef> {
        let from = centre(self.pos);
        let step = step_to(to);
        let end = std::array::from_fn(|i| from[i] + step[i]);
        let host = &*self.game.host;
        let hits = self
            .game
            .level
            .ray_trace_entities(host, from, end, 0.5, None)?;
        let near = hits.into_iter().map(|hit| hit.entity);
        let mut near = near.filter(|e| e.is_alive(host) == Some(true));
        near.find(|e| {
            e.kind(host)
                .is_some_and(|kind| !LOOSE[..4].contains(&kind.id(host).as_str()))
        })
    }

    fn attack(&mut self, to: Direction, tool: &'static Upgrade) -> bool {
        let (Some(target), Some(player)) = (self.creature(to), self.player()) else {
            return false;
        };
        let level = self.game.level;
        let before = level.item_entities(&*self.game.host).unwrap_or_default();
        let by = Some(player.entity());
        let harm = tool.damage.unwrap_or(0) as f32;
        target.hurt(self.game.host, "minecraft:player_attack", harm, by, by);
        let before = before.iter().map(|(entity, _)| entity.id()).collect();
        self.turtle.hunt = Some((beside(self.pos, to), before));
        true
    }

    /// What a hit creature dropped goes into the turtle.
    fn loot(&mut self, at: [i32; 3], before: &[u32]) {
        let level = self.game.level;
        let items = level.item_entities(&*self.game.host).unwrap_or_default();
        for (entity, stack) in items {
            let near = entity.position(&*self.game.host).is_some_and(|there| {
                let middle = centre(at);
                (0..3).all(|i| (there[i] - middle[i]).abs() < 2.0)
            });
            if near && !before.contains(&entity.id()) {
                entity.discard(self.game.host);
                let stack = self.game.stack(&stack);
                self.keep_or_spill(stack);
            }
        }
    }

    fn player(&mut self) -> Option<PlayerRef> {
        let level = self.game.level;
        self.game.host.fake_player(level, NOBODY, "[ComputerCraft]")
    }

    /// Uses an item at the block or creature `to` that side. None: nothing came of it. Else the item after it, and
    /// the block beside which it was put.
    fn use_stack(&mut self, to: Direction, item: &ItemStack) -> Option<(Option<Stack>, [i32; 3])> {
        let player = self.player()?;
        let before = self.game.stack(item);
        // Its body stands well behind the turtle: a block is not put where someone stands.
        let (middle, step) = (centre(self.pos), step_to(to));
        let away = std::array::from_fn(|i| middle[i] - step[i] * 4.0);
        let behind = (away, look(to));
        let mut tries = Vec::new();
        let thrown = THROWN.iter().any(|kind| before.item.ends_with(kind));
        let hand = Hand::Main;
        let ahead = beside(self.pos, to);
        if let Some(target) = self.creature(to) {
            let location = [0.0; 3];
            let action = PlayerAction::InteractOn {
                hand,
                target,
                location,
            };
            tries.push((action, ahead, behind));
        }
        let back = to.opposite();
        let beyond = beside(ahead, to);
        let mut clicks = vec![(ahead, back), (beyond, back)];
        if matches!(to, Direction::Down | Direction::Up) {
            clicks.push((beyond, to));
        } else {
            clicks.push((beside(ahead, Direction::Down), Direction::Up));
            clicks.push((self.pos, to));
        }
        for (pos, face) in clicks {
            if !open(self.game, pos) {
                let (middle, out) = (centre(pos), step_to(face));
                let point = std::array::from_fn(|i| middle[i] + out[i] * 0.5);
                let hit = BlockHit::new(point, beside([0; 3], face), false);
                let action = PlayerAction::UseOn { hand, pos, hit };
                tries.push((action, beside(pos, face), behind));
                if thrown {
                    // It looks at that block from the space ahead.
                    let near = std::array::from_fn(|i| middle[i] + out[i] * 1.2);
                    let view = (near, look(face.opposite()));
                    tries.push((PlayerAction::UseItem { hand }, ahead, view));
                }
            }
        }
        for (action, at, (eye, [yaw, pitch])) in tries {
            // As if it sneaked: the item is used, not the block.
            let setup = PlayerActionSetup::new(Some(item.clone()), eye, yaw, pitch, true);
            let result = match player.perform_action_scoped(self.game.host, action, setup) {
                Ok(result) => result,
                Err(error) => {
                    log::error!("{TURTLE}: could not use {}: {error:?}", before.item);
                    continue;
                }
            };
            let after = result.held.as_ref().map(|s| self.game.stack(s));
            let changed = after.as_ref() != Some(&before);
            for other in &result.other {
                let other = self.game.stack(other);
                self.keep_or_spill(other);
            }
            if changed {
                return Some((after, at));
            }
        }
        None
    }

    fn place(&mut self, to: Direction, text: Option<&str>) -> bool {
        let selected = self.turtle.selected;
        let Some(item) = self.game.item_slot(self.pos, selected.into()) else {
            return false;
        };
        let sign = self.game.stack(&item).item.ends_with("sign");
        let Some((after, at)) = self.use_stack(to, &item) else {
            return false;
        };
        self.put(selected, after.as_ref());
        if let Some(text) = text.filter(|_| sign) {
            write_sign(self.game, at, text);
        }
        true
    }

    /// `drop`: into the container on that side, or out into the world.
    fn throw(&mut self, to: Direction, count: u32) -> bool {
        let Some(stack) = self.take(count) else {
            return false;
        };
        let at = beside(self.pos, to);
        // shortcut: containers that are blocks; a chest on a minecart gets the items on its tracks instead.
        if self
            .game
            .native_container_slots(at, to.opposite())
            .is_none()
        {
            self.spill(to, &stack);
            return true;
        }
        let had = stack.count;
        let rest = self.game.native_insert_item(at, to.opposite(), stack);
        let left = rest.as_ref().map_or(0, |s| s.count);
        if let Some(rest) = rest {
            self.keep_or_spill(rest);
        }
        left < had
    }

    fn suck(&mut self, to: Direction) -> bool {
        let at = beside(self.pos, to);
        if let Some(slots) = self.game.native_container_slots(at, to.opposite()) {
            for view in slots {
                let Some(stack) = view.stack else { continue };
                let took = self
                    .game
                    .native_extract_item(at, to.opposite(), view.slot, stack.count);
                if took == 0 {
                    continue;
                }
                let taken = Stack {
                    count: took,
                    ..stack
                };
                if let Some(rest) = self.keep(taken) {
                    let moved = rest.count < took;
                    if let Some(rest) = self.game.native_insert_item(at, to.opposite(), rest) {
                        self.spill(to, &rest);
                    }
                    return moved;
                }
                return true;
            }
            return false;
        }
        let level = self.game.level;
        let items = level.item_entities(&*self.game.host).unwrap_or_default();
        for (entity, stack) in items {
            let host = &*self.game.host;
            let inside = entity.bounding_box(host).is_some_and(|[low, high]| {
                (0..3).all(|i| high[i] > f64::from(at[i]) && low[i] < f64::from(at[i] + 1))
            });
            if inside && entity.is_alive(host) == Some(true) && stack.count() > 0 {
                let stack = self.game.stack(&stack);
                entity.discard(self.game.host);
                self.keep_or_spill(stack);
                self.pop();
                return true;
            }
        }
        false
    }

    fn refuel(&mut self, count: u32) -> bool {
        let Some(held) = self.game.item_slot(self.pos, self.turtle.selected.into()) else {
            return false;
        };
        let ticks = self.game.host.item_burn_time(held.item()).unwrap_or(0);
        let fuel = fuel_of(ticks as u32);
        if fuel == 0 {
            return false;
        }
        let Some(taken) = self.take(count) else {
            return false;
        };
        self.turtle.fuel += fuel * taken.count;
        if taken.item == "minecraft:lava_bucket" && taken.count > 0 {
            self.keep_or_spill(Stack {
                item: "minecraft:bucket".into(),
                ..taken
            });
        }
        true
    }

    fn transfer(&mut self, slot: u8, count: u32) -> bool {
        let Some(stack) = self.take(count) else {
            return false;
        };
        let had = stack.count;
        let Some(rest) = self.keep_in(stack, std::iter::once(slot)) else {
            return true;
        };
        let moved = rest.count < had;
        self.keep_or_spill(rest);
        moved
    }

    /// `TurtleInventoryCrafting.doCrafting`.
    fn craft(&mut self, count: u32) -> bool {
        let slots: [Option<Stack>; SLOTS] = std::array::from_fn(|i| self.slot(i as u8));
        let filled = slots.each_ref().map(Option::is_some);
        for grid in grids(&filled) {
            let one = |slot: usize| {
                let mut stack = slots[slot].clone()?;
                stack.count = 1;
                Some(stack)
            };
            let cells = grid.map(one);
            let Some((mut made, kept)) = self.game.craft(&cells) else {
                continue;
            };
            if count == 0 {
                return true;
            }
            let counts = grid.iter().filter_map(|slot| slots[*slot].as_ref());
            let least = counts.map(|s| s.count).min().unwrap_or(1);
            let times = least
                .min(self.most(&made) / made.count.max(1))
                .min(count)
                .max(1);
            made.count *= times;
            for (cell, slot) in grid.into_iter().enumerate() {
                let Some(mut stack) = slots[slot].clone() else {
                    continue;
                };
                stack.count -= times;
                self.put(slot as u8, Some(&stack));
                if let Some(mut left) = kept.get(cell).cloned().flatten() {
                    left.count *= times;
                    self.keep_or_spill(left);
                }
            }
            self.keep_or_spill(made);
            return true;
        }
        false
    }
}

/// `place` with a text: four lines of fifteen; one or two of them begin at the second.
fn write_sign(game: &mut Game, at: [i32; 3], text: &str) {
    let lines: Vec<&str> = text.split('\n').collect();
    let first = if lines.len() <= 2 { 1 } else { 0 };
    let mut messages = [const { String::new() }; 4];
    for (line, to) in lines.iter().zip(messages.iter_mut().skip(first)) {
        *to = line.chars().take(15).collect();
    }
    let level = game.level;
    let Some(sign) = game.host.block_entity(level, at) else {
        return;
    };
    let mut front = Compound::default();
    let messages = messages.map(|line| Tag::String(line.as_str().into()));
    front.insert("messages".into(), Tag::List(messages.into()));
    let mut data = Compound::default();
    data.insert("front_text".into(), Tag::Compound(front));
    if let Err(error) = sign.merge_data(game.host, data) {
        log::error!("{TURTLE}: a sign at {at:?} stayed empty: {error:?}");
    }
}
