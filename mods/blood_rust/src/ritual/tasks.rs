use super::world::nausea;
use super::{Ctx, Ritual, Rune, RuneKind};
use crate::reagent::Reagent;
use crate::sigil::growth;
use crate::world::{Act, Cell, Class, Pos, Slot};
use rekkit_core::inventory::ItemStack;
use std::collections::HashSet;
use RuneKind::{Air, Dusk, Earth, Fire, Water};

const fn rune(x: i32, y: i32, z: i32, kind: RuneKind) -> Rune {
    Rune {
        offset: [x, y, z],
        kind,
    }
}

const CONTAINER: &str = "blood_rust:spectral_container";

fn is_air(cell: &Cell) -> bool {
    matches!(
        cell.id.as_str(),
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}

fn add(a: Pos, x: i32, y: i32, z: i32) -> Pos {
    [a[0] + x, a[1] + y, a[2] + z]
}

fn around(pos: Pos, reach: f64) -> ([f64; 3], [f64; 3]) {
    let centre = pos.map(|c| f64::from(c) + 0.5);
    (centre.map(|c| c - reach), centre.map(|c| c + reach))
}

fn same(a: &ItemStack, b: &ItemStack) -> bool {
    a.item_id == b.item_id && a.damage == b.damage && a.extra == b.extra
}

fn plan(inv: &mut [Slot], stack: &ItemStack) -> (Vec<(u32, u32)>, u32) {
    let mut left = stack.count;
    let mut puts = Vec::new();
    for empty in [false, true] {
        for (i, slot) in inv.iter_mut().enumerate() {
            let room = match slot {
                None if empty => stack.max_stack_size,
                Some(held) if !empty && same(held, stack) => {
                    stack.max_stack_size.saturating_sub(held.count)
                }
                _ => 0,
            };
            let put = left.min(room);
            if put == 0 {
                continue;
            }
            let held = slot.as_ref().map_or(0, |s| s.count);
            let mut now = stack.clone();
            now.count = held + put;
            *slot = Some(now);
            puts.push((i as u32, put));
            left -= put;
        }
    }
    (puts, left)
}

fn insert(ctx: &mut Ctx<'_, '_>, pos: Pos, stack: &ItemStack, puts: &[(u32, u32)]) {
    for &(slot, count) in puts {
        let mut part = stack.clone();
        part.count = count;
        ctx.world.act(Act::InsertItem {
            pos,
            slot,
            stack: part,
        });
    }
}

pub struct Zephyr;

const ZEPHYR: &[Rune] = &[
    rune(2, 0, 0, Air),
    rune(-2, 0, 0, Air),
    rune(0, 0, 2, Air),
    rune(0, 0, -2, Air),
    rune(1, 1, 1, Air),
    rune(1, 1, -1, Air),
    rune(-1, 1, 1, Air),
    rune(-1, 1, -1, Air),
    rune(1, -1, 0, Air),
    rune(-1, -1, 0, Air),
    rune(0, -1, 1, Air),
    rune(0, -1, -1, Air),
];

impl Ritual for Zephyr {
    fn id(&self) -> &'static str {
        "ritual_zephyr"
    }
    fn layout(&self) -> &'static [Rune] {
        ZEPHYR
    }
    fn activation_cost(&self) -> i32 {
        25_000
    }
    fn refresh_cost(&self) -> i32 {
        5
    }
    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let chest = add(ctx.pos, 0, 1, 0);
        let Some(mut inv) = ctx.world.view.inventory(chest) else {
            return;
        };
        if ctx.essence() < self.refresh_cost() * 100 {
            nausea(ctx);
            return;
        }
        let (min, max) = around(ctx.pos, 10.0);
        let reductus = Reagent::Reductus.id();
        let mut hold = ctx.drain_reagent(reductus, 1, false);
        let mut count = 0;
        for body in ctx.world.view.bodies(min, max) {
            if body.class != Class::Item {
                continue;
            }
            hold = hold && ctx.drain_reagent(reductus, 1, false);
            if hold && body.age < 60 {
                continue;
            }
            let Some(stack) = ctx.world.view.item(body.id) else {
                continue;
            };
            let (puts, left) = plan(&mut inv, &stack);
            if puts.is_empty() {
                continue;
            }
            insert(ctx, chest, &stack, &puts);
            let rest = (left > 0).then(|| {
                let mut rest = stack;
                rest.count = left;
                rest
            });
            ctx.world.act(Act::SetStack {
                body: body.id,
                stack: rest,
            });
            count += 1;
            if hold {
                ctx.drain_reagent(reductus, 1, true);
            }
        }
        if count > 0 {
            ctx.syphon(self.refresh_cost() * count.min(100));
        }
    }
}

pub struct Harvest;

const HARVEST: &[Rune] = &[
    rune(1, 0, 1, Dusk),
    rune(1, 0, -1, Dusk),
    rune(-1, 0, -1, Dusk),
    rune(-1, 0, 1, Dusk),
    rune(2, 0, 0, Earth),
    rune(-2, 0, 0, Earth),
    rune(0, 0, 2, Earth),
    rune(0, 0, -2, Earth),
    rune(3, 0, 1, Earth),
    rune(3, 0, -1, Earth),
    rune(-3, 0, 1, Earth),
    rune(-3, 0, -1, Earth),
    rune(1, 0, 3, Earth),
    rune(-1, 0, 3, Earth),
    rune(1, 0, -3, Earth),
    rune(-1, 0, -3, Earth),
    rune(2, 0, 3, Water),
    rune(3, 0, 2, Water),
    rune(2, 0, -3, Water),
    rune(-3, 0, 2, Water),
    rune(-2, 0, 3, Water),
    rune(3, 0, -2, Water),
    rune(-2, 0, -3, Water),
    rune(-3, 0, -2, Water),
];

impl Harvest {
    fn ripe(ctx: &Ctx<'_, '_>, pos: Pos, cell: &Cell) -> bool {
        if let Some(under) = growth::broken_over(&cell.id) {
            return (1..=under).all(|d| {
                let below = ctx.world.view.block(add(pos, 0, -d, 0));
                below.is_some_and(|b| b.id == cell.id)
            });
        }
        growth::crop(&cell.id)
            .is_some_and(|(age, _)| cell.state.get("age").is_some_and(|a| a.as_str() == age))
    }
}

impl Ritual for Harvest {
    fn id(&self) -> &'static str {
        "ritual_harvest"
    }
    fn layout(&self) -> &'static [Rune] {
        HARVEST
    }
    fn activation_cost(&self) -> i32 {
        20_000
    }
    fn refresh_cost(&self) -> i32 {
        20
    }
    fn crystal_level(&self) -> u8 {
        1
    }
    fn period(&self) -> u64 {
        5
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        if ctx.essence() < self.refresh_cost() * 100 {
            nausea(ctx);
            return;
        }
        let under = ctx.world.view.block(add(ctx.pos, 0, -1, 0));
        let range = match under.as_ref().map(|c| c.id.as_str()) {
            Some("minecraft:diamond_block") => 15,
            Some("minecraft:gold_block") => 10,
            Some("minecraft:iron_block") => 6,
            _ => 4,
        };
        let min = add(ctx.pos, -range, -4, -range);
        let max = add(ctx.pos, range, 4, range);
        let mut count = 0;
        for (pos, cell) in ctx.world.cells_in(min, max, min).cells {
            if Self::ripe(ctx, pos, &cell)
                && ctx.may_change(pos)
                && ctx.world.act(Act::Harvest { pos })
            {
                count += 1;
            }
        }
        if count > 0 {
            ctx.syphon(self.refresh_cost() * count.min(100));
        }
    }
}

pub struct Ellipsoid;

const ELLIPSOID: [Rune; 36] = [
    rune(-1, 0, -1, Dusk),
    rune(-1, 0, 1, Dusk),
    rune(1, 0, -1, Dusk),
    rune(1, 0, 1, Dusk),
    rune(4, 0, 0, Fire),
    rune(5, 0, 0, Fire),
    rune(5, 0, -1, Fire),
    rune(5, 0, -2, Fire),
    rune(-4, 0, 0, Fire),
    rune(-5, 0, 0, Fire),
    rune(-5, 0, 1, Fire),
    rune(-5, 0, 2, Fire),
    rune(0, 0, 4, Air),
    rune(0, 0, 5, Air),
    rune(1, 0, 5, Air),
    rune(2, 0, 5, Air),
    rune(0, 0, -4, Air),
    rune(0, 0, -5, Air),
    rune(-1, 0, -5, Air),
    rune(-2, 0, -5, Air),
    rune(3, 0, 1, Earth),
    rune(3, 0, 2, Earth),
    rune(3, 0, 3, Earth),
    rune(2, 0, 3, Earth),
    rune(-3, 0, -1, Earth),
    rune(-3, 0, -2, Earth),
    rune(-3, 0, -3, Earth),
    rune(-2, 0, -3, Earth),
    rune(1, 0, -3, Water),
    rune(2, 0, -3, Water),
    rune(3, 0, -3, Water),
    rune(3, 0, -2, Water),
    rune(-1, 0, 3, Water),
    rune(-2, 0, 3, Water),
    rune(-3, 0, 3, Water),
    rune(-3, 0, 2, Water),
];

fn on_shell(at: Pos, size: Pos) -> bool {
    let value = |grow: f64| {
        let [x, y, z] = size.map(|s| f64::from(s) + grow);
        let [i, j, k] = at.map(f64::from);
        let sum = (i * y * z).powi(2) + (j * x * z).powi(2) + (k * x * y).powi(2);
        (sum, (x * y * z).powi(2))
    };
    let (inner, inside) = value(-0.5);
    let (outer, outside) = value(0.5);
    inner > inside && outer < outside
}

impl Ritual for Ellipsoid {
    fn id(&self) -> &'static str {
        "ritual_ellipsoid"
    }
    fn layout(&self) -> &'static [Rune] {
        &ELLIPSOID
    }
    fn activation_cost(&self) -> i32 {
        25_000
    }
    fn refresh_cost(&self) -> i32 {
        0
    }
    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        const COST: i32 = 5;
        let above = ctx.world.view.inventory(add(ctx.pos, 0, 1, 0));
        let Some(above) = above.filter(|inv| inv.len() >= 3) else {
            return;
        };
        let size: Pos = std::array::from_fn(|a| above[a].as_ref().map_or(0, |s| s.count as i32));
        if ctx.essence() < COST {
            nausea(ctx);
            return;
        }
        let from = add(ctx.pos, 0, -1, 0);
        let Some(below) = ctx.world.view.inventory(from) else {
            return;
        };

        let found = below.iter().enumerate().find_map(|(slot, held)| {
            let held = held.as_ref().filter(|s| s.extra.is_none())?;
            let block = ctx.world.view.block_of_item(&held.item_id)?;
            Some((slot as u32, block))
        });
        let Some((slot, block)) = found else {
            return;
        };
        let [xs, ys, zs] = size;
        let [mut i, mut j, mut k] = match ctx.stone.cursor {
            Some(at) => std::array::from_fn(|a| at[a].clamp(-size[a], size[a])),
            None => [-xs, -ys, -zs],
        };
        let lowest = ctx.world.view.height().0;
        let mut count = 10;
        let mut placed = false;
        while j <= ys {
            if ctx.pos[1] + j < lowest {
                j += 1;
                continue;
            }
            while i <= xs {
                while k <= zs {
                    if on_shell([i, j, k], size) {
                        if placed || count <= 0 {
                            ctx.stone.cursor = Some([i, j, k]);
                            return;
                        }
                        count -= 1;
                        let pos = add(ctx.pos, i, j, k);
                        if ctx.world.view.block(pos).is_some_and(|c| is_air(&c))
                            && ctx.may_change(pos)
                            && ctx.world.act(Act::Place {
                                pos,
                                block: block.clone(),
                                from,
                                slot,
                            })
                        {
                            placed = true;
                            ctx.syphon(COST);
                        }
                    }
                    k += 1;
                }
                k = -zs;
                i += 1;
            }
            ctx.stone.cursor = Some([-xs, j + 1, k]);
            return;
        }
        ctx.stone.cursor = Some([-xs, -ys, -zs]);
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Flood {
    seen: HashSet<Pos>,
    queue: Vec<Pos>,
    containers: Vec<Pos>,
}

pub struct Evaporation;

const EVAPORATION: [Rune; 36] = {
    let mut runes = ELLIPSOID;
    let mut i = 0;
    while i < runes.len() {
        runes[i].kind = Dusk;
        i += 1;
    }
    runes
};

const SPREAD: u32 = 4_000;

impl Ritual for Evaporation {
    fn id(&self) -> &'static str {
        "ritual_evaporation"
    }
    fn layout(&self) -> &'static [Rune] {
        &EVAPORATION
    }
    fn activation_cost(&self) -> i32 {
        20_000
    }
    fn refresh_cost(&self) -> i32 {
        0
    }
    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let under = ctx.world.view.block(add(ctx.pos, 0, -1, 0));
        let range = match under.as_ref().map(|c| c.id.as_str()) {
            Some("minecraft:diamond_block") => 30,
            Some("minecraft:gold_block") => 20,
            Some("minecraft:iron_block") => 15,
            _ => 10,
        };
        let centre = ctx.pos;
        let mut flood = ctx.stone.flood.take().unwrap_or_else(|| Flood {
            seen: HashSet::from([centre]),
            queue: vec![centre],
            containers: Vec::new(),
        });
        let mut looked = 0;
        while looked < SPREAD {
            let Some(at) = flood.queue.pop() else {
                break;
            };
            for (axis, step) in [(0, -1), (0, 1), (1, -1), (1, 1), (2, -1), (2, 1)] {
                let mut next = at;
                next[axis] += step;
                if (next[axis] - centre[axis]).abs() > range || flood.seen.contains(&next) {
                    continue;
                }
                if !ctx.world.budget.spend_cell() {
                    flood.queue.push(at);
                    ctx.stone.flood = Some(flood);
                    return;
                }
                looked += 1;
                let Some(cell) = ctx.world.view.block(next) else {
                    continue;
                };
                let container = cell.id == CONTAINER;
                if container || is_air(&cell) {
                    flood.seen.insert(next);
                    flood.queue.push(next);
                    if container {
                        flood.containers.push(next);
                    }
                }
            }
        }
        if flood.queue.is_empty() {
            while let Some(pos) = flood.containers.pop() {
                if ctx.may_change(pos) && !ctx.world.set(pos, "minecraft:air") {
                    flood.containers.push(pos);
                    ctx.stone.flood = Some(flood);
                    return;
                }
            }
            ctx.world.act(Act::Stop { pos: centre });
            return;
        }
        ctx.stone.flood = Some(flood);
    }
}

pub struct FullStomach;

const FULL_STOMACH: &[Rune] = &[
    rune(0, 0, 3, Fire),
    rune(0, 0, -3, Fire),
    rune(3, 0, 0, Fire),
    rune(-3, 0, 0, Fire),
    rune(1, 0, 1, Air),
    rune(1, 0, -1, Air),
    rune(-1, 0, -1, Air),
    rune(-1, 0, 1, Air),
    rune(2, 0, 1, Air),
    rune(2, 0, -1, Air),
    rune(-2, 0, -1, Air),
    rune(-2, 0, 1, Air),
    rune(1, 0, 2, Air),
    rune(1, 0, -2, Air),
    rune(-1, 0, -2, Air),
    rune(-1, 0, 2, Air),
    rune(4, 0, 4, Water),
    rune(4, 0, -4, Water),
    rune(-4, 0, -4, Water),
    rune(-4, 0, 4, Water),
    rune(4, 0, 3, Earth),
    rune(3, 0, 4, Earth),
    rune(-4, 0, 3, Earth),
    rune(3, 0, -4, Earth),
    rune(-4, 0, -3, Earth),
    rune(-3, 0, -4, Earth),
    rune(4, 0, -3, Earth),
    rune(-3, 0, 4, Earth),
];

impl Ritual for FullStomach {
    fn id(&self) -> &'static str {
        "ritual_full_stomach"
    }
    fn layout(&self) -> &'static [Rune] {
        FULL_STOMACH
    }
    fn activation_cost(&self) -> i32 {
        100_000
    }
    fn refresh_cost(&self) -> i32 {
        100
    }
    fn crystal_level(&self) -> u8 {
        1
    }
    fn period(&self) -> u64 {
        20
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let (min, max) = around(ctx.pos, 16.0);
        let mut players = ctx.world.view.bodies(min, max);
        players.retain(|b| b.class == Class::Player);
        if ctx.essence() < self.refresh_cost().saturating_mul(players.len() as i32) {
            nausea(ctx);
            return;
        }
        let above = add(ctx.pos, 0, 1, 0);
        let below = add(ctx.pos, 0, -1, 0);
        let found = match ctx.world.view.inventory(above) {
            Some(inv) => Some((above, inv)),
            None => ctx.world.view.inventory(below).map(|inv| (below, inv)),
        };
        let Some((chest, mut inv)) = found else {
            return;
        };
        let mut count = 0;
        for player in players {
            let Some(saturation) = ctx.world.view.saturation(player.id) else {
                continue;
            };
            for (slot, held) in inv.iter_mut().enumerate() {
                let Some(stack) = held.as_mut().filter(|s| s.count > 0) else {
                    continue;
                };
                let Some((_, food)) = ctx.world.view.food(&stack.item_id) else {
                    continue;
                };
                if food + saturation > 20.0 {
                    continue;
                }
                stack.count -= 1;
                ctx.world.act(Act::Saturate {
                    body: player.id,
                    saturation: food + saturation,
                });
                ctx.world.act(Act::TakeItem {
                    pos: chest,
                    slot: slot as u32,
                    count: 1,
                });
                count += 1;
                break;
            }
        }
        ctx.syphon(self.refresh_cost() * count);
    }
}

pub struct Crafting;

const CRAFTING: &[Rune] = &[
    rune(1, 1, 1, Earth),
    rune(1, 1, -1, Earth),
    rune(-1, 1, -1, Earth),
    rune(-1, 1, 1, Earth),
    rune(1, 1, 0, Earth),
    rune(-1, 1, 0, Earth),
    rune(0, 1, -1, Earth),
    rune(0, 1, 1, Earth),
    rune(0, 1, 0, Air),
    rune(1, -1, 2, Fire),
    rune(2, -1, 1, Fire),
    rune(1, -1, -2, Fire),
    rune(-2, -1, 1, Fire),
    rune(-1, -1, 2, Fire),
    rune(2, -1, -1, Fire),
    rune(-1, -1, -2, Fire),
    rune(-2, -1, -1, Fire),
    rune(1, -1, 1, Fire),
    rune(1, -1, -1, Fire),
    rune(-1, -1, -1, Fire),
    rune(-1, -1, 1, Fire),
    rune(-1, -1, 0, Earth),
    rune(1, -1, 0, Earth),
    rune(0, -1, -1, Earth),
    rune(0, -1, 0, Fire),
    rune(0, -1, 1, Water),
];

impl Ritual for Crafting {
    fn id(&self) -> &'static str {
        "ritual_crafting"
    }
    fn layout(&self) -> &'static [Rune] {
        CRAFTING
    }
    fn activation_cost(&self) -> i32 {
        15_000
    }
    fn refresh_cost(&self) -> i32 {
        10
    }
    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let potentia = Reagent::Potentia.id();
        let fast = ctx.drain_reagent(potentia, 2, false);
        if !fast && !ctx.world.tick.is_multiple_of(4) {
            return;
        }
        if ctx.essence() < self.refresh_cost() {
            nausea(ctx);
            return;
        }
        let slot = (ctx.stone.var1 >> 1) + (ctx.stone.var1 & 1);
        ctx.stone.var1 = slot << 1;

        let mut grid: Vec<Slot> = vec![None; 9];
        for (space, cell) in grid.iter_mut().enumerate() {
            let (x, z) = (space as i32 % 3 - 1, space as i32 / 3 - 1);
            let (x, z) = match ctx.stone.facing {
                1 => (x, z),
                2 => (z, -x),
                3 => (-x, -z),
                4 => (-z, x),
                _ => return,
            };
            let inv = ctx.world.view.inventory(add(ctx.pos, x, 2, z));
            *cell = inv
                .and_then(|inv| inv.get(slot as usize).cloned().flatten())
                .map(|mut stack| {
                    stack.count = 1;
                    stack
                });
        }
        if grid.iter().all(Option::is_none) {
            ctx.stone.var1 = 0;
            return;
        }
        let failed = (slot << 1) | 1;
        let Some((output, kept)) = ctx.world.view.craft(&grid) else {
            ctx.stone.var1 = failed;
            return;
        };

        let sides = [(0, -2), (2, 0), (0, 2), (-2, 0)];
        let out = match ctx.stone.facing {
            1 => 2,
            2 => 3,
            3 => 0,
            _ => 1,
        };
        let pos = ctx.pos;
        let at = |side: usize| add(pos, sides[side].0, -1, sides[side].1);
        let out_pos = at(out);
        let Some(mut out_inv) = ctx.world.view.inventory(out_pos) else {
            return;
        };
        let (puts, left) = plan(&mut out_inv, &output);
        if left > 0 {
            ctx.stone.var1 = failed;
            return;
        }
        let mut inputs: Vec<(Pos, Vec<Slot>)> = Vec::new();
        let virtus = ctx.drain_reagent(Reagent::Virtus.id(), 2, false);
        for side in (0..4).filter(|&s| s != out).chain(virtus.then_some(out)) {
            if let Some(inv) = ctx.world.view.inventory(at(side)) {
                inputs.push((at(side), inv));
            }
        }

        let mut taken: Vec<(Pos, u32, ItemStack, usize)> = Vec::new();
        for (cell, need) in grid.iter().enumerate() {
            let Some(need) = need else {
                continue;
            };
            let found = inputs.iter_mut().find_map(|(pos, inv)| {
                let (i, held) = inv
                    .iter_mut()
                    .enumerate()
                    .find(|(_, s)| s.as_ref().is_some_and(|s| s.count > 0 && same(s, need)))?;
                held.as_mut()?.count -= 1;
                Some((*pos, i as u32, held.clone()?, cell))
            });
            let Some(found) = found else {
                ctx.stone.var1 = failed;
                return;
            };
            taken.push(found);
        }
        for (pos, slot, _, _) in &taken {
            ctx.world.act(Act::TakeItem {
                pos: *pos,
                slot: *slot,
                count: 1,
            });
        }
        insert(ctx, out_pos, &output, &puts);
        let mut refilled: HashSet<(Pos, u32)> = HashSet::new();
        for (pos, slot, _, cell) in &taken {
            let Some(rest) = kept.get(*cell).cloned().flatten() else {
                continue;
            };
            let emptied = taken
                .iter()
                .filter(|t| t.0 == *pos && t.1 == *slot)
                .all(|t| t.2.count == 0);
            if emptied && refilled.insert((*pos, *slot)) {
                ctx.world.act(Act::InsertItem {
                    pos: *pos,
                    slot: *slot,
                    stack: rest,
                });
            } else {
                let at = add(ctx.pos, 0, 1, 0).map(|c| f64::from(c) + 0.5);
                ctx.world.act(Act::SpawnItem { stack: rest, at });
            }
        }

        ctx.syphon(self.refresh_cost());
        if fast {
            ctx.drain_reagent(potentia, 2, true);
        }
        if virtus && taken.iter().any(|t| t.0 == out_pos) {
            ctx.drain_reagent(Reagent::Virtus.id(), 2, true);
        }
    }
}
