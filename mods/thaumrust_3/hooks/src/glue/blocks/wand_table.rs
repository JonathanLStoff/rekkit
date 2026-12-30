//! What the arcane worktable and the infusion altar share: who looks into one, the result they are shown, shift-clicks,
//! using up the grid, and the wand that charges there. Both have the same slots in the same order.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use mod_api::*;
use rekkit_hooks::game::Stack;
use rekkit_hooks::{Game, bridge};
use tc::arcane_worktable::{GRID, OUTPUT, Route, SLOTS, Viewers, WAND, charge, player_slot, route};
use tc::hungry_chest::{Held, swallow};
use tc::items::wand_vis::{CastingWand, Charge, VIS};

use crate::glue::aura;
use crate::glue::items::casting_wand;

pub type Items = Vec<Option<ItemStack>>;

/// Slots for its menu only: hoppers neither fill nor empty it.
pub fn slots(menu: &str) -> ModContainer {
    ModContainer {
        slots: SLOTS,
        faces: Default::default(),
        inputs: Vec::new(),
        outputs: Vec::new(),
        menu: Some(menu.into()),
    }
}

/// A result as it stands in the output slot.
struct Shown {
    /// The slots it was made from; the output's own is left empty.
    from: Items,
    /// The viewers it is right for: another's research, discount or creative mode may give another one.
    entitled: Vec<u128>,
}

/// What is known of a table somebody looks into. Nothing of it is saved.
pub struct Open<X> {
    level: LevelRef,
    pos: [i32; 3],
    pub viewers: Viewers,
    /// Shift-clicks not done yet: the player and the menu slot.
    pub clicks: Vec<(u128, usize)>,
    shown: Option<Shown>,
    /// What only this kind of table remembers.
    pub own: X,
}

/// The tables of one kind that somebody looks into.
pub struct Tables<X> {
    open: Mutex<Vec<Open<X>>>,
    /// Players whose menu the server found open, with the menu's block.
    seen: Mutex<Vec<(u128, [i32; 3])>>,
}

impl<X: Default> Tables<X> {
    pub const fn new() -> Self {
        Self {
            open: Mutex::new(Vec::new()),
            seen: Mutex::new(Vec::new()),
        }
    }

    /// Runs `f` on the table's entry, a new one if there is none; entries without viewers go afterwards. `f` must not
    /// call the engine: it may ask [`Tables::check_pickup`], which takes the same lock.
    pub fn edit<R>(&self, level: LevelRef, pos: [i32; 3], f: impl FnOnce(&mut Open<X>) -> R) -> R {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let known = open.iter().position(|o| o.level == level && o.pos == pos);
        let at = known.unwrap_or_else(|| {
            open.push(Open {
                level,
                pos,
                viewers: Viewers::default(),
                clicks: Vec::new(),
                shown: None,
                own: X::default(),
            });
            open.len() - 1
        });
        let out = f(&mut open[at]);
        if open[at].viewers.is_empty() {
            open.swap_remove(at);
        }
        out
    }

    /// `mod_container_viewers`: nobody looks into it any more, or the block is gone.
    pub fn viewers(&self, host: &dyn Host, event: &ModContainerViewersEvent<'_>) {
        if event.viewers == 0
            && let Some(level) = host.level(event.dimension)
        {
            // Players at the same place in another dimension are asked again next tick.
            self.forget_seen(|_, pos| pos == event.pos);
            self.edit(level, event.pos, |open| open.viewers = Viewers::default());
        }
    }

    /// Without this, someone seen just before the menu closed would count as a viewer again.
    fn forget_seen(&self, gone: impl Fn(u128, [i32; 3]) -> bool) {
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        seen.retain(|&(player, pos)| !gone(player, pos));
    }

    /// `menu_closed`: this player looks into none now.
    pub fn closed(&self, event: &MenuClosedEvent) {
        self.forget_seen(|player, _| player == event.uuid);
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        for table in open.iter_mut() {
            table.viewers.left(event.uuid);
        }
        open.retain(|table| !table.viewers.is_empty());
    }

    /// `server_stopped`: the next world starts with none.
    pub fn stopped(&self) {
        let open = &mut *self.open.lock().unwrap_or_else(PoisonError::into_inner);
        open.clear();
        let seen = &mut *self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        seen.clear();
    }

    /// `menu_still_valid`, asked each tick for everyone who has the menu open, however it was opened.
    pub fn still_valid(&self, event: &MenuStillValidEvent<'_>) {
        if event.valid {
            let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
            let entry = (event.player, event.pos);
            if !seen.contains(&entry) {
                seen.push(entry);
            }
        }
    }

    /// Takes out the players seen at this table since its last tick.
    pub fn take_seen(&self, game: &Game, pos: [i32; 3]) -> Vec<u128> {
        let mut here = Vec::new();
        self.seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|&(player, at)| {
                if at == pos {
                    here.push(player);
                }
                at != pos
            });
        // The menu's block has no level with it: the player's own tells which table it is.
        here.retain(|&player| {
            let player = game.host.player(player);
            player.and_then(|player| player.entity().level(&*game.host)) == Some(game.level)
        });
        here
    }

    /// `menu_quick_move`. Only notes the click for the next tick: the engine writes the clicked stack back over its
    /// slot after this hook, and a stack cannot be empty, so nothing can be moved out of a slot here.
    pub fn note_click(&self, host: &dyn ServerHost, event: &MenuQuickMoveEvent<'_>) {
        // A guest is always the acting player; the engine may leave the world's owner unnamed.
        let owner = || host.player(host.players().singleplayer_profile()?.uuid);
        if let Some(player) = host.acting_player().or_else(owner)
            && let Some(level) = player.entity().level(host)
        {
            let player = player.uuid();
            self.edit(level, event.pos, |open| {
                open.viewers.seen(player);
                open.clicks.push((player, event.slot));
            });
        }
    }

    /// `menu_slot_pickup`: refuses a result that the slots do not make any more, and one that is not this player's.
    /// A client of another computer's game knows of no table and leaves it to the server.
    pub fn check_pickup(&self, event: &mut MenuSlotPickupEvent<'_>) {
        if event.container != MenuContainer::Main || event.slot != OUTPUT {
            return;
        }
        let context = event.context;
        let (Some(player), Some(pos)) = (context.player, context.pos) else {
            return;
        };
        let open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        let mut own = open
            .iter()
            .filter(|open| open.pos == pos && open.viewers.iter().any(|viewer| viewer == player));
        if let Some(open) = own.next() {
            let current = open.shown.as_ref().is_some_and(|shown| {
                let now = |slot| context.slot(MenuContainer::Main, slot);
                shown.entitled.contains(&player)
                    && (WAND..SLOTS).all(|slot| shown.from[slot].as_ref() == now(slot))
            });
            event.may_pickup &= current;
        }
    }

    /// Puts the right result into the output, none if nobody looks, and remembers what it was made from. `result`
    /// gives what the slots make for a player.
    pub fn refresh(
        &self,
        game: &mut Game,
        pos: [i32; 3],
        items: &mut [Option<ItemStack>],
        result: impl Fn(&mut Game, &[Option<ItemStack>], u128) -> Option<ItemStack>,
    ) {
        let viewers = self.edit(game.level, pos, |open| open.viewers.clone());
        items[OUTPUT] = None;
        let made = viewers.last().and_then(|last| result(game, items, last));
        let shown = made.is_some().then(|| Shown {
            entitled: viewers
                .iter()
                .filter(|&player| {
                    Some(player) == viewers.last() || result(game, items, player) == made
                })
                .collect(),
            from: items.to_vec(),
        });
        self.edit(game.level, pos, |open| open.shown = shown);
        items[OUTPUT] = made;
    }
}

/// What one craft makes, and what each cell of the grid keeps.
pub struct Made {
    pub output: ItemStack,
    pub kept: Vec<Option<Stack>>,
}

/// Uses up the grid for one craft and pays its vis. What a cell keeps goes to the player, else back into its emptied
/// cell, else to the player's feet (`SlotCraftingArcaneWorkbench#a`, `SlotCraftingInfusionWorkbench#a`). `game` has the
/// player.
pub fn consume(
    game: &mut Game,
    items: &mut [Option<ItemStack>],
    wand_left: Option<i32>,
    kept: Vec<Option<Stack>>,
) {
    for cell in &mut items[GRID] {
        *cell = cell.take().and_then(|stack| stack.shrink(1));
    }
    if let (Some(left), Some(wand)) = (wand_left, &mut items[WAND]) {
        set_vis(wand, left);
    }
    for (cell, kept) in items[GRID].iter_mut().zip(kept) {
        let Some(kept) = kept else {
            continue;
        };
        if game.give_whole(&kept) {
            continue;
        }
        if cell.is_none() {
            *cell = game.engine(&kept);
        } else {
            game.give(&kept);
        }
    }
}

fn set_vis(wand: &mut ItemStack, vis: i32) {
    let entry = HashMap::from([(VIS.to_string(), vis.to_string())]);
    bridge::set_custom_data(wand, &entry, None);
}

/// Puts what fits of `stack` into the player's slots of `order`, or nothing if `whole` and not all fits. The number
/// left over.
pub fn put(
    game: &mut Game,
    player: PlayerRef,
    order: &[u32],
    stack: &ItemStack,
    whole: bool,
) -> u32 {
    let count = stack.count();
    let Some(own) = player.inventory_slots(&*game.host) else {
        return count;
    };
    let kind = ItemResource::of(stack);
    let held: Vec<Option<Held>> = order
        .iter()
        .map(|slot| {
            let (_, there) = own.iter().find(|(at, _)| at == slot)?;
            Some(Held {
                alike: kind.matches(there),
                count: there.count(),
            })
        })
        .collect();
    let max = game.host.max_stack_size(stack.item()).unwrap_or(1);
    let meal = swallow(&held, count, max);
    if whole && meal.left > 0 {
        return count;
    }
    let mut left = meal.left;
    for (at, new) in meal.slots {
        let before = held[at].map_or(0, |held| held.count);
        let slot = order[at];
        if let Err(error) = player.set_inventory_slot(game.host, slot, kind.to_stack(new)) {
            log::error!("slot {slot} of a player was not changed: {error:?}");
            left += new - before;
        }
    }
    left
}

/// One shift-click on a slot of the menu. `craft` makes the result as often as it fits into these slots of the player.
pub fn shift_click(
    game: &mut Game,
    items: &mut [Option<ItemStack>],
    (player, slot): (u128, usize),
    craft: impl FnOnce(&mut Game, PlayerRef, &[u32], &mut [Option<ItemStack>]),
) {
    let Some(who) = game.host.player(player) else {
        return;
    };
    game.player = Some(player);
    let own = player_slot(slot);
    let stack = match own {
        Some(own) => who.inventory_slots(&*game.host).and_then(|slots| {
            let mut slots = slots.into_iter();
            slots.find(|(at, _)| *at == own).map(|(_, stack)| stack)
        }),
        None => items.get(slot).cloned().flatten(),
    };
    let is_wand = stack
        .as_ref()
        .is_some_and(|stack| CastingWand::from_id(&game.item_id(stack.item())).is_some());
    let left = match (route(slot, is_wand), stack) {
        (Some(Route::Craft(order)), _) => return craft(game, who, &order, items),
        (Some(Route::Player(order)), Some(stack)) => {
            let left = put(game, who, &order, &stack, false);
            if left == stack.count() {
                return;
            }
            ItemResource::of(&stack).to_stack(left)
        }
        (Some(Route::Wand), Some(stack)) if items[WAND].is_none() => {
            items[WAND] = Some(stack);
            None
        }
        _ => return,
    };
    let Some(own) = own else {
        items[slot] = left;
        return;
    };
    if let Err(error) = who.set_inventory_slot(game.host, own, left) {
        log::error!("slot {own} of a player was not emptied: {error:?}");
        // The wand must not be in both places.
        if is_wand && route(slot, true) == Some(Route::Wand) {
            items[WAND] = None;
        }
    }
}

/// Charges the wand that lies there from the closest node.
pub fn charge_wand(game: &mut Game, pos: [i32; 3], wand: &mut ItemStack) {
    let Some(kind) = CastingWand::from_id(&game.item_id(wand.item())) else {
        return;
    };
    match charge(kind, casting_wand::vis(wand), game.game_time()) {
        Charge::Nothing => {}
        Charge::Fill(vis) => set_vis(wand, vis),
        Charge::Draw(vis) => {
            if aura::draw_vis(game.host, pos.map(f64::from), 1, true) {
                set_vis(wand, vis);
            }
        }
    }
}
