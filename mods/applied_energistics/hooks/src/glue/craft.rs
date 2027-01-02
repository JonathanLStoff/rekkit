//! Crafting in the game: patterns as items, recipes, and what an interface or bus hands to its neighbours.

use super::devices::{Bus, INTERFACE_ORDER};
use super::net::Access;
use super::stores::{put, slots};
use super::{SIDES, item_of, name_of, ore, stack_of};
use ae::assembler::Processors;
use ae::crafting::{Network, Pattern, Place};
use ae::item::{Item, Stack, add};
use ae::network::{Pos, beside};
use rekkit_hooks::{Game, bridge};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::ops::Range;

pub const ENCODED: &str = "encoded_pattern";
const DATA: &str = "pattern";
/// Units for a craft.
const CRAFT: f32 = 8.0;

/// What an encoded pattern holds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Encoded {
    #[serde(rename = "in")]
    pub grid: [Option<Item>; 9],
    #[serde(rename = "out")]
    pub output: Stack,
}

pub fn read(item: &Item) -> Option<Encoded> {
    if name_of(&item.id) != Some(ENCODED) {
        return None;
    }
    decode(&bridge::custom_data_text(item.extra.as_deref()))
}

/// The pattern in an item's custom data.
pub fn decode(data: &HashMap<String, String>) -> Option<Encoded> {
    ::serde_json::from_str(data.get(DATA)?).ok()
}

/// The pattern item of a recipe.
pub fn write(game: &Game, pattern: &Encoded) -> Option<Stack> {
    let plain = Item::plain(&super::id(ENCODED));
    let mut stack = game.engine(&item_of(&plain, 1))?;
    let text = ::serde_json::to_string(pattern).ok()?;
    bridge::set_custom_data(&mut stack, &[(DATA.to_string(), text)].into(), None);
    Some(stack_of(&game.stack(&stack)))
}

/// The patterns in some slots of the block at `pos`.
pub fn patterns(game: &Game, pos: Pos, range: Range<usize>, place: Place) -> Vec<Pattern> {
    let slots = slots(game, pos);
    let items = slots.iter().take(range.end).skip(range.start).flatten();
    items
        .filter_map(|stack| read(&stack.item))
        .map(|p| Pattern {
            grid: p.grid,
            output: p.output,
            place,
        })
        .collect()
}

/// What a grid of items makes, and what its cells keep.
pub fn recipe(game: &Game, grid: &[Option<Item>]) -> Option<(Stack, Vec<Stack>)> {
    let cells: Vec<_> = grid
        .iter()
        .map(|cell| Some(item_of(cell.as_ref()?, 1)))
        .collect();
    let (made, kept) = game.craft(&cells)?;
    let kept = kept.iter().flatten().map(stack_of).collect();
    Some((stack_of(&made), kept))
}

/// Another item of the network that does the work of cell `cell`: another damage, or the same ore.
pub fn substitute(
    access: &mut Access<'_, '_, '_>,
    grid: &[Option<Item>],
    cell: usize,
    output: &Item,
    listed: &[Stack],
) -> Option<Item> {
    let wanted = grid[cell].as_ref()?;
    let tag = ore(access.world.0, &wanted.id);
    let game = &access.world.0;
    let mut like = listed.iter().map(|s| &s.item).filter(|item| {
        **item != *wanted && (item.id == wanted.id || tag.is_some() && ore(game, &item.id) == tag)
    });
    like.find(|item| {
        let mut other = grid.to_vec();
        other[cell] = Some((*item).clone());
        recipe(game, &other).is_some_and(|(made, _)| made.item == *output)
    })
    .cloned()
}

/// Takes one craft's ingredients; `Err`: what was lacking, with everything put back.
pub fn collect(
    access: &mut Access<'_, '_, '_>,
    grid: &[Option<Item>],
    output: &Item,
) -> Result<Vec<Option<Item>>, Vec<Stack>> {
    let mut taken: Vec<Option<Item>> = vec![None; grid.len()];
    let mut lacking = Vec::new();
    let mut listed = None;
    for (cell, wanted) in grid.iter().enumerate() {
        let Some(wanted) = wanted else { continue };
        if access.extract(wanted, 1) == 1 {
            taken[cell] = Some(wanted.clone());
            continue;
        }
        let listed = &*listed.get_or_insert_with(|| access.list());
        let other = substitute(access, grid, cell, output, listed);
        match other.filter(|other| access.extract(other, 1) == 1) {
            Some(other) => taken[cell] = Some(other),
            None => add(&mut lacking, &wanted.many(1)),
        }
    }
    if lacking.is_empty() {
        return Ok(taken);
    }
    for item in taken.iter().flatten() {
        access.insert(item, 1);
    }
    Err(lacking)
}

pub struct Works<'n, 's, 'a, 'g> {
    pub access: &'n mut Access<'s, 'a, 'g>,
    pub patterns: &'n [Pattern],
    pub processors: &'n mut [Processors],
    pub buses: &'n [Bus],
    pub at: Pos,
}

impl Works<'_, '_, '_, '_> {
    /// The containers a block hands items to, and the side each is reached by.
    fn targets(&self, from: Pos) -> Vec<(Pos, usize)> {
        match self.buses.iter().find(|b| b.pos == from) {
            Some(bus) => vec![(beside(from, bus.side), bus.side ^ 1)],
            None => INTERFACE_ORDER
                .iter()
                .map(|side| (beside(from, *side), side ^ 1))
                .filter(|(at, _)| self.access.world.0.native_block(*at) != super::id("interface"))
                .collect(),
        }
    }
}

impl Network for Works<'_, '_, '_, '_> {
    fn patterns(&self) -> &[Pattern] {
        self.patterns
    }

    fn start(&mut self, chamber: usize) -> bool {
        self.processors
            .get_mut(chamber)
            .is_some_and(Processors::start)
    }

    fn make(&mut self, pattern: usize) -> Result<(), Vec<Stack>> {
        let pattern = &self.patterns[pattern];
        let access = &mut *self.access;
        if !access.power.has(CRAFT) {
            return Err(Vec::new());
        }
        let taken = collect(access, &pattern.grid, &pattern.output.item)?;
        let made = recipe(access.world.0, &taken)
            .filter(|(made, _)| access.room(&made.item, made.count) == made.count);
        let Some((made, kept)) = made else {
            for item in taken.iter().flatten() {
                access.insert(item, 1);
            }
            return Err(Vec::new());
        };
        access.power.take(CRAFT);
        access.insert(&made.item, made.count);
        for stack in kept {
            let left = stack.count - access.insert(&stack.item, stack.count);
            if left > 0 {
                let [x, y, z] = self.at;
                let above = [x, y + 1, z];
                access
                    .world
                    .0
                    .pop_resource(above, item_of(&stack.item, left));
            }
        }
        Ok(())
    }

    fn count(&mut self, item: &Item) -> i64 {
        self.access.count(item)
    }

    fn take(&mut self, item: &Item, count: i64) -> i64 {
        self.access.extract(item, count)
    }

    fn put_back(&mut self, item: &Item, count: i64) {
        self.access.insert(item, count);
    }

    fn can_push(&mut self, to: Pos, stack: &Stack) -> bool {
        self.targets(to).into_iter().any(|(at, side)| {
            let game = &mut *self.access.world.0;
            put(game, at, SIDES[side], &stack.item, 1, false) == 1
        })
    }

    fn push(&mut self, to: Pos, stack: &Stack) -> i64 {
        let mut left = stack.count;
        for (at, side) in self.targets(to) {
            if left > 0 {
                let game = &mut *self.access.world.0;
                left -= put(game, at, SIDES[side], &stack.item, left, true);
            }
        }
        stack.count - left
    }

    fn power(&mut self, units: f32) -> bool {
        self.access.power.take(units)
    }
}
