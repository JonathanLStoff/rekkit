//! Project Table (`TileAdvBench`, `ContainerAdvBench`, `GuiAdvBench`, `SlotCraftRefill`).
//!
//! Tile layout (28 slots): 0..9 persistent 3x3 grid, 9 plan, 10..28 storage (18).
//! Container layout (29 slots, the order of the screen): 0..9 grid, 9 plan,
//! 10 craft result (computed, never stored), 11..29 storage.
//! Pure logic; the recipe lookup itself is the engine's and is passed in.
#![allow(clippy::needless_range_loop)]

use crate::{Inventory, ItemStack};

pub const BLOCK_ID: &str = "rustpower_2:project_table";
pub const BLANK_PLAN: &str = "rustpower_2:blank_plan";
pub const FULL_PLAN: &str = "rustpower_2:plan";

pub const TILE_SLOTS: usize = 28;
pub const GRID: usize = 9;
pub const PLAN_SLOT: usize = 9;
pub const STORAGE_START: usize = 10;
pub const STORAGE_SIZE: usize = 18;
pub const CONTAINER_SLOTS: usize = 29;
pub const CONTAINER_RESULT: usize = 10;
pub const CONTAINER_STORAGE_START: usize = 11;
/// `GuiAdvBench` "write plan" button area (x 18..=32, y 55..=69) and its event id.
pub const PLAN_BUTTON: [f32; 4] = [18.0, 55.0, 32.0, 69.0];
pub const EVENT_WRITE_PLAN: i32 = 1;
pub const SIZE: [f32; 2] = [176.0, 222.0];
pub const INVENTORY_ORIGIN: [f32; 2] = [8.0, 140.0];
pub const FULL_MASK: u32 = 511;

/// Slot positions in container order (grid, plan, result, storage).
pub fn slot_positions() -> Vec<[f32; 2]> {
    let mut v = Vec::with_capacity(CONTAINER_SLOTS);
    for i in 0..3 {
        for j in 0..3 {
            v.push([48.0 + j as f32 * 18.0, 18.0 + i as f32 * 18.0]);
        }
    }
    v.push([17.0, 36.0]);
    v.push([143.0, 36.0]);
    for i in 0..2 {
        for j in 0..9 {
            v.push([8.0 + j as f32 * 18.0, 90.0 + i as f32 * 18.0]);
        }
    }
    v
}

/// Tile slot -> container slot.
pub fn tile_to_container(tile: usize) -> usize {
    if tile < STORAGE_START {
        tile
    } else {
        tile + 1
    }
}

/// Container slot -> tile slot (`None` for the result slot).
pub fn container_to_tile(slot: usize) -> Option<usize> {
    match slot {
        CONTAINER_RESULT => None,
        s if s < CONTAINER_RESULT => Some(s),
        s => Some(s - 1),
    }
}

/// Container slots sided automation reaches: the storage rows only.
pub fn sided_container_slots() -> Vec<usize> {
    (CONTAINER_STORAGE_START..CONTAINER_SLOTS).collect()
}

/// Ore-dictionary-free item match (id and damage).
pub fn matches(a: &ItemStack, b: &ItemStack) -> bool {
    a.item_id == b.item_id && a.damage == b.damage
}

/// A written plan: the 9 ingredients (`requires`) and the crafted result.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    pub requires: [Option<ItemStack>; 9],
    pub result: Option<ItemStack>,
}

fn enc(s: &ItemStack) -> String {
    format!("{}@{}@{}", s.item_id, s.count, s.damage)
}

fn dec(s: &str) -> Option<ItemStack> {
    let mut p = s.rsplitn(3, '@');
    let damage = p.next()?.parse().ok()?;
    let count = p.next()?.parse().ok()?;
    let id = p.next()?;
    let mut st = ItemStack::new(id, count);
    st.damage = damage;
    Some(st)
}

impl Plan {
    /// `result|slot=stack;slot=stack` for the entity's string map.
    pub fn encode(&self) -> String {
        let r = self.result.as_ref().map(enc).unwrap_or_default();
        let req: Vec<String> = self
            .requires
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.as_ref().map(|s| format!("{i}={}", enc(s))))
            .collect();
        format!("{r}|{}", req.join(";"))
    }

    /// The plan item's tooltip (`ItemPlan`): what it makes, and how many of what it takes.
    pub fn lines(&self) -> Vec<String> {
        let name = |s: &ItemStack| {
            let path = s.item_id.split_once(':').map_or(&*s.item_id, |(_, p)| p);
            let word = |w: &str| w[..1].to_uppercase() + &w[1..];
            let words = path.split('_').filter(|w| w.is_ascii() && !w.is_empty());
            words.map(word).collect::<Vec<_>>().join(" ")
        };
        let made = self.result.iter().map(|r| format!("{} Plan", name(r)));
        let mut lines: Vec<String> = made.collect();
        let mut needs: Vec<(&ItemStack, u32)> = Vec::new();
        for want in self.requires.iter().flatten() {
            match needs.iter_mut().find(|(s, _)| matches(s, want)) {
                Some((_, n)) => *n += 1,
                None => needs.push((want, 1)),
            }
        }
        lines.extend(needs.iter().map(|(s, n)| format!("{n} x {}", name(s))));
        lines
    }

    pub fn decode(text: &str) -> Option<Plan> {
        let (r, req) = text.split_once('|')?;
        let mut plan = Plan {
            result: if r.is_empty() { None } else { dec(r) },
            ..Plan::default()
        };
        for part in req.split(';').filter(|p| !p.is_empty()) {
            let (i, s) = part.split_once('=')?;
            let i: usize = i.parse().ok()?;
            if i < 9 {
                plan.requires[i] = dec(s);
            }
        }
        Some(plan)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectTable {
    /// 28 tile slots.
    pub inv: Inventory,
    /// Data of the full plan in slot 9 (the item stack carries no NBT here).
    pub plan: Option<Plan>,
    /// Facing from the placer's yaw (`TileAdvBench.onBlockPlaced`).
    pub rotation: u8,
}

impl Default for ProjectTable {
    fn default() -> Self {
        Self::new()
    }
}

impl ProjectTable {
    pub fn new() -> Self {
        Self {
            inv: Inventory::new(TILE_SLOTS),
            plan: None,
            rotation: 0,
        }
    }

    /// `floor(yaw * 4 / 360 + 0.5) & 3`.
    pub fn rotation_from_yaw(yaw: f32) -> u8 {
        ((yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3) as u8
    }

    pub fn place(&mut self, yaw: f32) {
        self.rotation = Self::rotation_from_yaw(yaw);
    }

    fn at(&self, i: usize) -> Option<&ItemStack> {
        self.inv.slots[i].as_ref()
    }

    fn plan_items(&self) -> Option<&[Option<ItemStack>; 9]> {
        match self.at(PLAN_SLOT) {
            Some(p) if p.item_id == FULL_PLAN => self.plan.as_ref().map(|p| &p.requires),
            _ => None,
        }
    }

    /// First storage slot (tile index) holding a stack matching `a`.
    pub fn find_match(&self, a: &ItemStack) -> Option<usize> {
        (STORAGE_START..STORAGE_START + STORAGE_SIZE)
            .find(|&i| self.at(i).is_some_and(|t| t.count > 0 && matches(a, t)))
    }

    /// Bit i set when grid cell i is filled, not demanded by the plan, or
    /// coverable from storage (`getSatisfyMask`).
    pub fn satisfy_mask(&self) -> u32 {
        let items = self.plan_items();
        let mut bits = 0u32;
        for i in 0..GRID {
            if self.at(i).is_some() || items.is_none_or(|p| p[i].is_none()) {
                bits |= 1 << i;
            }
        }
        if bits == FULL_MASK {
            return FULL_MASK;
        }
        let Some(items) = items else { return bits };
        for i in 0..STORAGE_SIZE {
            let Some(test) = self.at(STORAGE_START + i) else {
                continue;
            };
            if test.count == 0 {
                continue;
            }
            let mut sc = test.count;
            for j in 0..GRID {
                if bits & (1 << j) == 0 && self.at(j).is_none() {
                    if let Some(want) = &items[j] {
                        if matches(want, test) {
                            bits |= 1 << j;
                            sc -= 1;
                            if sc == 0 {
                                break;
                            }
                        }
                    }
                }
            }
        }
        bits
    }

    /// The 3x3 handed to the recipe lookup: the grid, with plan cells that
    /// are empty filled from a matching storage stack (`ContainerAdvBench.a(la)`).
    /// `Java` only did this when the match index was above 0, always true here.
    pub fn crafting_grid(&self) -> [Option<ItemStack>; 9] {
        let items = self.plan_items();
        std::array::from_fn(|i| {
            let mut s = self.at(i).cloned();
            if s.is_none() {
                if let Some(want) = items.and_then(|p| p[i].as_ref()) {
                    if let Some(j) = self.find_match(want) {
                        s = self.at(j).cloned();
                    }
                }
            }
            s
        })
    }

    /// The result slot content: only when every cell is satisfied.
    pub fn craft_result(
        &self,
        lookup: impl Fn(&[Option<ItemStack>; 9]) -> Option<ItemStack>,
    ) -> Option<ItemStack> {
        if self.satisfy_mask() == FULL_MASK {
            lookup(&self.crafting_grid())
        } else {
            None
        }
    }

    /// `SlotCraftRefill.isLastUse`: true when taking the result once more
    /// could not be repeated from the grid and storage.
    pub fn is_last_use(&self) -> bool {
        let mut bits = 0u32;
        for i in 0..GRID {
            match self.at(i) {
                None => bits |= 1 << i,
                Some(s) if s.max_stack_size <= 1 || s.count > 1 => bits |= 1 << i,
                _ => {}
            }
        }
        if bits == FULL_MASK {
            return false;
        }
        for i in 0..STORAGE_SIZE {
            let Some(test) = self.at(STORAGE_START + i) else {
                continue;
            };
            if test.count == 0 {
                continue;
            }
            let mut sc = test.count;
            for j in 0..GRID {
                if bits & (1 << j) == 0 {
                    if let Some(st) = self.at(j) {
                        if matches(st, test) {
                            bits |= 1 << j;
                            sc -= 1;
                            if sc == 0 {
                                break;
                            }
                        }
                    }
                }
            }
        }
        bits != FULL_MASK
    }

    fn take_one(&mut self, slot: usize) -> Option<ItemStack> {
        let s = self.inv.slots[slot].as_mut()?;
        let mut one = s.clone();
        one.count = 1;
        s.count -= 1;
        if s.count == 0 {
            self.inv.slots[slot] = None;
        }
        Some(one)
    }

    /// Pays for the result the player took (`SlotCraftRefill.a`): plan cells that were empty
    /// from storage, every filled cell one of its own. What an ingredient leaves (`rest`, a
    /// bucket) takes its place, and unless this was the last use the cells refill from storage.
    /// Returns what found no room.
    pub fn on_craft_taken(&mut self, rest: &[Option<ItemStack>; 9]) -> Vec<ItemStack> {
        let plan: Option<[Option<ItemStack>; 9]> = self.plan_items().cloned();
        let cur: Vec<Option<ItemStack>> = (0..GRID).map(|i| self.at(i).cloned()).collect();
        let last = self.is_last_use();
        let mut spill = Vec::new();
        for i in 0..GRID {
            let want = plan.as_ref().and_then(|p| p[i].as_ref());
            let from = match (&cur[i], want) {
                (Some(_), _) => Some(i),
                (None, Some(want)) => self.find_match(want),
                (None, None) => None,
            };
            let Some(from) = from else { continue };
            self.take_one(from);
            let Some(left) = &rest[i] else { continue };
            match &mut self.inv.slots[from] {
                slot @ None => *slot = Some(left.clone()),
                Some(_) => spill.push(left.clone()),
            }
        }
        if last {
            return spill;
        }
        for i in 0..GRID {
            let Some(c) = &cur[i] else { continue };
            if plan.as_ref().is_some_and(|p| p[i].is_some()) {
                continue;
            }
            let left = self.at(i).cloned();
            let Some(idx) = self.find_match(c) else {
                continue;
            };
            if left.is_none() {
                self.inv.slots[i] = self.take_one(idx);
            } else if left == rest[i] && left.as_ref().is_some_and(|l| !matches(l, c)) {
                // The empty bucket goes where the next full one was.
                self.inv.slots.swap(i, idx);
            }
        }
        spill
    }

    /// `GuiEvent 1`: writes the plan when a blank plan sits in the plan slot.
    /// `result` is the current craft result; nothing happens without one.
    pub fn write_plan(&mut self, result: Option<ItemStack>) -> bool {
        let blank = self.at(PLAN_SLOT).is_some_and(|p| p.item_id == BLANK_PLAN);
        if !blank || result.is_none() {
            return false;
        }
        let requires = std::array::from_fn(|i| {
            self.at(i).map(|s| {
                let mut one = s.clone();
                one.count = 1;
                one
            })
        });
        self.plan = Some(Plan { requires, result });
        self.inv.slots[PLAN_SLOT] = Some(ItemStack::new(FULL_PLAN, 1).with_max_stack(1));
        true
    }

    /// Items dropped when broken: slots 0..27 (the original skips slot 27).
    pub fn removal_drops(&self) -> Vec<ItemStack> {
        self.inv.slots[..27]
            .iter()
            .flatten()
            .filter(|s| s.count > 0)
            .cloned()
            .collect()
    }

    /// Stack limit of the tile.
    pub fn set_slot(&mut self, slot: usize, stack: Option<ItemStack>) {
        self.inv.slots[slot] = stack.map(|mut s| {
            s.count = s.count.min(64);
            s
        });
        if self.plan.is_some() && self.at(PLAN_SLOT).is_none_or(|p| p.item_id != FULL_PLAN) {
            self.plan = None;
        }
    }

    /// Entity items in container order (result slot left empty).
    pub fn to_container_items(&self) -> Vec<Option<ItemStack>> {
        let mut v = vec![None; CONTAINER_SLOTS];
        for (t, s) in self.inv.slots.iter().enumerate() {
            v[tile_to_container(t)] = s.clone();
        }
        v
    }

    pub fn from_container_items(items: &[Option<ItemStack>], plan: Option<Plan>) -> Self {
        let mut t = Self::new();
        for (c, s) in items.iter().enumerate().take(CONTAINER_SLOTS) {
            if let Some(ti) = container_to_tile(c) {
                t.inv.slots[ti] = s.clone();
            }
        }
        t.plan = plan;
        t
    }

    pub fn save(&self, nbt: &mut std::collections::HashMap<String, String>) {
        nbt.insert("rotation".into(), self.rotation.to_string());
        match &self.plan {
            Some(p) => nbt.insert("plan".into(), p.encode()),
            None => nbt.remove("plan"),
        };
    }

    pub fn load_meta(&mut self, nbt: &std::collections::HashMap<String, String>) {
        self.rotation = nbt
            .get("rotation")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        self.plan = nbt.get("plan").and_then(|p| Plan::decode(p));
    }
}

/// What the engine's recipe lookup makes of a grid.
#[derive(Debug, Clone, Default)]
pub struct Crafting {
    pub result: Option<ItemStack>,
    /// What each cell's ingredient leaves behind.
    pub rest: [Option<ItemStack>; 9],
}

/// What a `step` leaves to the caller.
#[derive(Debug, Default)]
pub struct Stepped {
    /// Items that found no room, to drop.
    pub spill: Vec<ItemStack>,
    /// The plan just written, to keep on the plan item in `PLAN_SLOT`.
    pub wrote: Option<Plan>,
}

/// The result on offer in the result slot, not paid for yet.
const SHOWN: &str = "shown";
/// Set by the screen's button, until the next step writes the plan.
const WRITE: &str = "write_plan";

/// Keeps the result slot of the block entity in step with its grid, as `ContainerAdvBench`
/// does on each change. The slot is a real one, so a result in it that shrank or went was
/// taken, and is paid for now. Only a table someone has `open` offers a result; a closed or
/// broken one takes its offer back. `plan` is what the plan item in its slot says.
pub fn step(
    e: &mut crate::ModBlockEntity,
    open: bool,
    plan: Option<Plan>,
    lookup: impl Fn(&[Option<ItemStack>; 9]) -> Crafting,
) -> Stepped {
    let mut out = Stepped::default();
    if e.items.len() < CONTAINER_SLOTS {
        return out;
    }
    let mut t = ProjectTable::from_container_items(&e.items, plan);
    let shown = e.nbt.remove(SHOWN);
    let shown: Option<ItemStack> = shown.and_then(|v| serde_json::from_str(&v).ok());
    let slot = e.items[CONTAINER_RESULT].take();
    let same = |a: &ItemStack, b: &ItemStack| a.item_id == b.item_id && a.count == b.count;
    let (paid, left) = match (shown, slot) {
        (Some(shown), Some(slot)) if same(&shown, &slot) => (false, None),
        (Some(_), slot) => (true, slot),
        // The rest of a stack already paid for.
        (None, slot) => (false, slot),
    };
    if paid {
        let made = lookup(&t.crafting_grid());
        out.spill = t.on_craft_taken(&made.rest);
    }
    let result = t.craft_result(|grid| lookup(grid).result);
    if e.nbt.remove(WRITE).is_some() && t.write_plan(result.clone()) {
        out.wrote = t.plan.clone();
    }
    let blank = t.at(PLAN_SLOT).is_some_and(|p| p.item_id == BLANK_PLAN);
    let items = t.to_container_items();
    for (i, item) in items.into_iter().enumerate() {
        e.items[i] = item;
    }
    let offer = result.filter(|_| open && left.is_none());
    if let Some(text) = offer.as_ref().and_then(|s| serde_json::to_string(s).ok()) {
        e.nbt.insert(SHOWN.into(), text);
    }
    e.data = vec![i32::from(blank && offer.is_some())];
    e.items[CONTAINER_RESULT] = left.or(offer);
    out
}

/// What a plan asks for in an empty cell of the grid (`GuiAdvBench`).
#[derive(Debug, Clone, PartialEq)]
pub struct Ghost {
    pub item: ItemStack,
    /// The cell, from the screen's top left.
    pub at: [f32; 2],
    /// What is laid over it, as ARGB: the panel's grey, or red for what storage lacks.
    pub veil: u32,
}

const VEIL: u32 = 0x808B_8B8B;
const VEIL_LACKING: u32 = 0x998B_0E0E;

pub fn ghosts(items: &[Option<ItemStack>], plan: Plan) -> Vec<Ghost> {
    if items.len() < CONTAINER_SLOTS {
        return Vec::new();
    }
    let cells = slot_positions();
    let t = ProjectTable::from_container_items(items, Some(plan));
    let mask = t.satisfy_mask();
    let wanted = t.plan_items().into_iter().flatten().enumerate();
    wanted
        .filter(|(i, _)| t.at(*i).is_none())
        .filter_map(|(i, item)| {
            Some(Ghost {
                item: item.clone()?,
                at: cells[i],
                veil: if mask >> i & 1 != 0 {
                    VEIL
                } else {
                    VEIL_LACKING
                },
            })
        })
        .collect()
}

/// The menu button a shift-click on the result sends.
pub const EVENT_CRAFT_MANY: i32 = 2;

/// How many of `item` still fit in `slots`.
pub fn room(slots: &[Option<ItemStack>], item: &ItemStack) -> u32 {
    let most = item.max_stack_size;
    let free = slots.iter().map(|slot| match slot {
        None => most,
        Some(s) if s.can_merge(item) => most.saturating_sub(s.count),
        Some(_) => 0,
    });
    free.sum()
}

/// A press by the player with entity id `player`, where the engine does not say who pressed.
pub fn craft_many_by(player: i32) -> i32 {
    PRESSED_BY + player
}

/// The player of such a press.
pub fn pressed_by(id: i32) -> Option<i32> {
    (id >= PRESSED_BY).then(|| id - PRESSED_BY)
}

const PRESSED_BY: i32 = 1 << 16;

/// Whether a press at `at` on the screen is on the result slot.
pub fn on_result(at: [f32; 2]) -> bool {
    let slot = slot_positions()[CONTAINER_RESULT];
    (0..2).all(|i| (slot[i] - 1.0..slot[i] + 17.0).contains(&at[i]))
}

/// A shift-click on the result (`ContainerAdvBench.mergeCrafting`): makes it again and again, up
/// to a stack, while `give` finds room for it, and stops short of what would empty the grid.
/// Returns what found no room in the table.
pub fn craft_many(
    e: &mut crate::ModBlockEntity,
    plan: Option<&Plan>,
    lookup: impl Fn(&[Option<ItemStack>; 9]) -> Crafting,
    mut give: impl FnMut(&ItemStack) -> bool,
) -> Vec<ItemStack> {
    let mut spill = Vec::new();
    let offer = e.items.get(CONTAINER_RESULT).cloned().flatten();
    let Some(first) = offer.filter(|_| e.nbt.contains_key(SHOWN)) else {
        return spill;
    };
    let most = match first.max_stack_size {
        0 | 1 => 16,
        n => n,
    };
    let mut made = 0;
    while made < most {
        let next = e.items[CONTAINER_RESULT].clone();
        let Some(item) = next.filter(|i| i.item_id == first.item_id) else {
            break;
        };
        if !give(&item) {
            break;
        }
        made += item.count;
        e.items[CONTAINER_RESULT] = None;
        spill.extend(step(e, true, plan.cloned(), &lookup).spill);
        if ProjectTable::from_container_items(&e.items, plan.cloned()).is_last_use() {
            break;
        }
    }
    spill
}

/// The screen's button: the next step writes the plan.
pub fn ask_plan(nbt: &mut std::collections::HashMap<String, String>) {
    nbt.insert(WRITE.into(), "1".into());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Four planks make a table, a milk bucket makes cake and leaves its bucket.
    fn lookup(grid: &[Option<ItemStack>; 9]) -> Crafting {
        let has = |i: usize, id: &str| grid[i].as_ref().is_some_and(|s| s.item_id == id);
        let mut out = Crafting::default();
        if [0, 1, 3, 4].iter().all(|&i| has(i, "minecraft:oak_planks")) {
            out.result = st("minecraft:crafting_table", 1);
        } else if has(0, "minecraft:milk_bucket") {
            out.result = st("minecraft:cake", 2);
            out.rest[0] = st("minecraft:bucket", 1);
        }
        out
    }

    fn table(slots: &[(usize, &str, u32)]) -> crate::ModBlockEntity {
        let mut items = vec![None; 36];
        for &(i, id, n) in slots {
            items[i] = st(id, n);
        }
        crate::ModBlockEntity {
            id: BLOCK_ID.into(),
            items,
            ..Default::default()
        }
    }

    fn counts(e: &crate::ModBlockEntity, slots: &[usize]) -> Vec<u32> {
        let count = |&i: &usize| e.items[i].as_ref().map_or(0, |s| s.count);
        slots.iter().map(count).collect()
    }

    #[test]
    fn a_plan_shows_what_it_wants_in_empty_cells() {
        let p = "minecraft:oak_planks";
        let mut plan = Plan::default();
        for i in [0, 1, 3] {
            plan.requires[i] = st(p, 1);
        }
        // One lies in the grid, and storage has one for the two others.
        let e = table(&[
            (0, p, 1),
            (PLAN_SLOT, FULL_PLAN, 1),
            (CONTAINER_STORAGE_START, p, 1),
        ]);
        let seen: Vec<_> = ghosts(&e.items, plan)
            .into_iter()
            .map(|g| (g.at, g.veil))
            .collect();
        assert_eq!(seen, [([66.0, 18.0], VEIL), ([48.0, 36.0], VEIL_LACKING)]);
    }

    #[test]
    fn a_shift_click_makes_as_many_as_fit() {
        let p = "minecraft:oak_planks";
        let make = |give: u32| {
            let mut e = table(&[(0, p, 5), (1, p, 5), (3, p, 5), (4, p, 5)]);
            step(&mut e, true, None, lookup);
            let mut got = 0;
            craft_many(&mut e, None, lookup, |s| {
                got += s.count;
                got <= give
            });
            (got.min(give), counts(&e, &[0, 1, 3, 4, CONTAINER_RESULT]))
        };
        // The last of the planks stay, as in the original.
        assert_eq!(make(64), (4, vec![1, 1, 1, 1, 1]));
        // No room for a third.
        assert_eq!(make(2), (2, vec![3, 3, 3, 3, 1]));
        assert!(on_result([150.0, 40.0]) && !on_result([130.0, 40.0]));
        assert_eq!(pressed_by(craft_many_by(7)), Some(7));
        assert_eq!(pressed_by(EVENT_CRAFT_MANY), None);
        let slots = [None, st(p, 60), st("minecraft:dirt", 1)];
        assert_eq!(room(&slots, &ItemStack::new(p, 1)), 68);
    }

    #[test]
    fn a_taken_result_is_paid_for_once_and_refills_from_storage() {
        let p = "minecraft:oak_planks";
        let mut e = table(&[(0, p, 1), (1, p, 1), (3, p, 1), (4, p, 1), (11, p, 5)]);
        step(&mut e, true, None, lookup);
        assert_eq!(counts(&e, &[0, 10, 11]), [1, 1, 5]);
        // Nothing happens while it lies there.
        step(&mut e, true, None, lookup);
        assert_eq!(counts(&e, &[0, 10, 11]), [1, 1, 5]);
        e.items[10] = None;
        step(&mut e, true, None, lookup);
        assert_eq!(counts(&e, &[0, 1, 3, 4, 10, 11]), [1, 1, 1, 1, 1, 1]);
        // One plank in storage cannot repeat it: the last use leaves the grid empty.
        e.items[10] = None;
        step(&mut e, true, None, lookup);
        assert_eq!(counts(&e, &[0, 1, 3, 4, 10, 11]), [0, 0, 0, 0, 0, 1]);
    }

    #[test]
    fn a_closed_table_takes_its_offer_back() {
        let p = "minecraft:oak_planks";
        let mut e = table(&[(0, p, 1), (1, p, 1), (3, p, 1), (4, p, 1)]);
        step(&mut e, true, None, lookup);
        assert_eq!(counts(&e, &[10]), [1]);
        step(&mut e, false, None, lookup);
        assert_eq!(counts(&e, &[0, 1, 3, 4, 10]), [1, 1, 1, 1, 0]);
        // Taken in the tick it closes: paid all the same.
        step(&mut e, true, None, lookup);
        e.items[10] = None;
        step(&mut e, false, None, lookup);
        assert_eq!(counts(&e, &[0, 1, 3, 4, 10]), [0, 0, 0, 0, 0]);
    }

    #[test]
    fn half_a_result_is_paid_in_full_and_the_bucket_stays() {
        let mut e = table(&[
            (0, "minecraft:milk_bucket", 1),
            (12, "minecraft:milk_bucket", 1),
        ]);
        step(&mut e, true, None, lookup);
        e.items[10] = st("minecraft:cake", 1);
        step(&mut e, true, None, lookup);
        assert_eq!(e.items[0], st("minecraft:milk_bucket", 1));
        assert_eq!(e.items[12], st("minecraft:bucket", 1));
        assert_eq!(e.items[10], st("minecraft:cake", 1));
        // The other half was paid for: taking it costs nothing.
        e.items[10] = None;
        step(&mut e, true, None, lookup);
        assert_eq!(e.items[0], st("minecraft:milk_bucket", 1));
        assert_eq!(counts(&e, &[10]), [2]);
    }

    #[test]
    fn a_written_plan_crafts_from_storage() {
        let p = "minecraft:oak_planks";
        let mut e = table(&[
            (0, p, 1),
            (1, p, 1),
            (3, p, 1),
            (4, p, 1),
            (9, BLANK_PLAN, 1),
            (11, p, 8),
        ]);
        step(&mut e, true, None, lookup);
        assert_eq!(e.data, [1]);
        ask_plan(&mut e.nbt);
        let plan = step(&mut e, true, None, lookup).wrote;
        assert_eq!(e.items[9].as_ref().unwrap().item_id, FULL_PLAN);
        assert_eq!(e.data, [0]);
        let lines = plan.as_ref().unwrap().lines();
        assert_eq!(lines, ["Crafting Table Plan", "4 x Oak Planks"]);
        for i in [0, 1, 3, 4] {
            e.items[i] = None;
        }
        step(&mut e, true, plan.clone(), lookup);
        assert_eq!(counts(&e, &[10]), [1]);
        e.items[10] = None;
        step(&mut e, true, plan, lookup);
        assert_eq!(counts(&e, &[0, 1, 3, 4, 10, 11]), [0, 0, 0, 0, 1, 4]);
    }

    fn st(id: &str, n: u32) -> Option<ItemStack> {
        Some(ItemStack::new(id, n))
    }

    #[test]
    fn layout_matches_contract() {
        let p = slot_positions();
        assert_eq!(p.len(), 29);
        assert_eq!(p[0], [48.0, 18.0]);
        assert_eq!(p[9], [17.0, 36.0]);
        assert_eq!(p[10], [143.0, 36.0]);
        assert_eq!(p[11], [8.0, 90.0]);
        assert_eq!(p[28], [152.0, 108.0]);
    }

    #[test]
    fn index_mapping_roundtrips() {
        for t in 0..TILE_SLOTS {
            assert_eq!(container_to_tile(tile_to_container(t)), Some(t));
        }
        assert_eq!(container_to_tile(CONTAINER_RESULT), None);
    }

    #[test]
    fn rotation_from_yaw() {
        assert_eq!(ProjectTable::rotation_from_yaw(0.0), 0);
        assert_eq!(ProjectTable::rotation_from_yaw(90.0), 1);
        assert_eq!(ProjectTable::rotation_from_yaw(-90.0), 3);
    }

    #[test]
    fn plan_roundtrip_and_write() {
        let mut t = ProjectTable::new();
        t.inv.slots[0] = st("minecraft:stick", 4);
        t.inv.slots[PLAN_SLOT] = st(BLANK_PLAN, 1);
        assert!(!t.write_plan(None));
        assert!(t.write_plan(st("minecraft:torch", 4)));
        assert_eq!(t.at(PLAN_SLOT).unwrap().item_id, FULL_PLAN);
        let plan = t.plan.clone().unwrap();
        assert_eq!(plan.requires[0].as_ref().unwrap().count, 1);
        assert_eq!(Plan::decode(&plan.encode()), Some(plan));
        let mut nbt = Default::default();
        t.save(&mut nbt);
        let mut u = ProjectTable::from_container_items(&t.to_container_items(), None);
        u.load_meta(&nbt);
        assert_eq!(u, ProjectTable { rotation: 0, ..t });
    }

    #[test]
    fn plan_satisfied_from_storage() {
        let mut t = ProjectTable::new();
        t.inv.slots[PLAN_SLOT] = st(FULL_PLAN, 1);
        let mut req: [Option<ItemStack>; 9] = Default::default();
        req[4] = st("minecraft:stick", 1);
        t.plan = Some(Plan {
            requires: req,
            result: st("minecraft:torch", 4),
        });
        assert_ne!(t.satisfy_mask(), FULL_MASK);
        t.inv.slots[STORAGE_START + 3] = st("minecraft:stick", 2);
        assert_eq!(t.satisfy_mask(), FULL_MASK);
        let grid = t.crafting_grid();
        assert_eq!(grid[4].as_ref().unwrap().item_id, "minecraft:stick");
        let r = t.craft_result(|g| g[4].as_ref().map(|_| ItemStack::new("minecraft:torch", 4)));
        assert_eq!(r.unwrap().count, 4);
        t.on_craft_taken(&Default::default());
        assert_eq!(t.at(STORAGE_START + 3).unwrap().count, 1);
    }

    #[test]
    fn craft_refills_grid_from_storage() {
        let mut t = ProjectTable::new();
        t.inv.slots[0] = st("minecraft:stick", 1);
        t.inv.slots[STORAGE_START] = st("minecraft:stick", 3);
        assert!(!t.is_last_use());
        t.on_craft_taken(&Default::default());
        assert_eq!(t.at(0).unwrap().count, 1);
        assert_eq!(t.at(STORAGE_START).unwrap().count, 2);
        t.inv.slots[STORAGE_START] = None;
        assert!(t.is_last_use());
    }

    #[test]
    fn removal_skips_slot_27() {
        let mut t = ProjectTable::new();
        t.inv.slots[26] = st("minecraft:dirt", 1);
        t.inv.slots[27] = st("minecraft:dirt", 1);
        assert_eq!(t.removal_drops().len(), 1);
    }
}
