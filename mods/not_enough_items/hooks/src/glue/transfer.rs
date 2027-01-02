//! Fast transfer (`NEIController.mouseScrolled`, `FastTransferManger.transferItem` and `retrieveItem`, and the drop-key
//! branch of `NEIController.handleSlotClick`). The wheel over a container slot moves one item to the other zone (up) or
//! pulls one from it (down); the drop key over a slot throws its stack. The clicks are queued and sent on the client tick
//! through `MenuRef::click`, so the engine's prediction and the server's checks still apply.
//! Already in vanilla, not done here: shift-click, shift-drag, double-click.
//! Not ported: the mass transfer of a held stack (`performMassTransfer`), and the shift-left throw outside the window.
//! shortcut: the other zone is the player's slots for a container slot and the container's for a player slot; the first
//! slot there with room for the same item, else an empty one, takes the item, instead of the original's simulated shift-click.
//! shortcut: output slots are not moved by the wheel; a carried stack stops the wheel and the drop key.
//! shortcut: the drop key is read as Q (`key.keyboard.q`), not as the player's bound key.

use super::state;
use mod_api::*;
use std::sync::Mutex;

/// Clicks queued by the wheel or the drop key, each for the menu it was made on.
static QUEUE: Mutex<Vec<(MenuRef, Vec<MenuClick>)>> = Mutex::new(Vec::new());

/// The menu and the slot under the pointer, when a transfer may run: the survival container only (the creative
/// screen is refused) and nothing on the cursor. Over the item panel the engine's hit test finds no menu slot.
fn hovered(host: &dyn ClientHost) -> Option<(MenuRef, usize)> {
    if !state::open().is_some_and(|open| open.id == "inventory") {
        return None;
    }
    let menu = host.screen_menu()?;
    let slot = menu.hovered_slot(host)?;
    if matches!(menu.carried(host), Some(Some(_))) {
        return None;
    }
    Some((menu, slot))
}

/// The zone of a slot: `Some(true)` for the player's slots, `Some(false)` for the container's, None for the rest.
fn zone(kind: &MenuSlotKind) -> Option<bool> {
    match kind {
        MenuSlotKind::Player(_) => Some(true),
        MenuSlotKind::Storage => Some(false),
        _ => None,
    }
}

/// The first slot of zone `want` whose stack `take` accepts (None meaning empty).
fn find(
    host: &dyn ClientHost,
    menu: MenuRef,
    kinds: &[MenuSlotKind],
    want: bool,
    take: impl Fn(Option<&ItemStack>) -> bool,
) -> Option<usize> {
    (0..kinds.len()).find(|&i| {
        zone(&kinds[i]) == Some(want)
            && match menu.slot(host, i) {
                Some(stack) => take(stack.as_ref()),
                None => false,
            }
    })
}

/// One item from `from` to `to` (`moveOneItem`): take the stack, put one on `to`, put the rest back.
fn move_one(from: usize, to: usize) -> Vec<MenuClick> {
    vec![
        MenuClick::Pickup {
            slot: Some(from),
            button: MouseButton::Left,
        },
        MenuClick::Pickup {
            slot: Some(to),
            button: MouseButton::Right,
        },
        MenuClick::Pickup {
            slot: Some(from),
            button: MouseButton::Left,
        },
    ]
}

/// The wheel over a container slot: up moves one item to the other zone, down pulls one from it.
/// Returns whether the wheel was used, so the screen does not scroll.
pub fn scroll(host: &dyn ClientHost, wheel: f64) -> bool {
    let Some((menu, slot)) = hovered(host) else {
        return false;
    };
    let Some(kinds) = menu.slot_kinds(host) else {
        return false;
    };
    let Some(Some(held)) = menu.slot(host, slot) else {
        return false;
    };
    let Some(here) = kinds.get(slot).and_then(zone) else {
        return false;
    };
    let same = |s: &ItemStack| s.same_item(&held) && s.same_components(&held);
    let room = |s: &ItemStack| s.count() < host.max_stack_size(s.item()).unwrap_or(1);
    let clicks = if wheel > 0.0 {
        // A stack with room first, then an empty slot, as a shift-click fills them.
        let Some(to) = find(host, menu, &kinds, !here, |s| {
            s.is_some_and(|s| same(s) && room(s))
        })
        .or_else(|| find(host, menu, &kinds, !here, |s| s.is_none())) else {
            return false;
        };
        move_one(slot, to)
    } else {
        if !room(&held) {
            return true;
        }
        let Some(from) = find(host, menu, &kinds, !here, |s| s.is_some_and(same)) else {
            return false;
        };
        move_one(from, slot)
    };
    queue(menu, clicks);
    true
}

/// The drop key held over a container slot (`NEIController` branch 6): the stack is picked up, dropped outside with the
/// button (left: the whole stack, right: one) and the rest put back. Shift-left throws the whole stack.
/// Returns whether the press was used, so the slot does not get it.
pub fn press(host: &dyn ClientHost, button: i32, modifiers: u32) -> bool {
    if !host.is_key_down("key.keyboard.q") {
        return false;
    }
    let Some((menu, slot)) = hovered(host) else {
        return false;
    };
    let clicks = if button == 0 && modifiers & 1 != 0 {
        vec![MenuClick::Throw {
            slot,
            whole_stack: true,
        }]
    } else {
        let drop = if button == 0 {
            MouseButton::Left
        } else {
            MouseButton::Right
        };
        vec![
            MenuClick::Pickup {
                slot: Some(slot),
                button: MouseButton::Left,
            },
            MenuClick::Pickup {
                slot: None,
                button: drop,
            },
            MenuClick::Pickup {
                slot: Some(slot),
                button: MouseButton::Left,
            },
        ]
    };
    queue(menu, clicks);
    true
}

fn queue(menu: MenuRef, clicks: Vec<MenuClick>) {
    if let Ok(mut queue) = QUEUE.lock() {
        queue.push((menu, clicks));
    }
}

/// Sends the queued clicks, on the client tick.
pub fn flush(host: &mut dyn ClientHost) {
    let pending: Vec<(MenuRef, Vec<MenuClick>)> = QUEUE
        .lock()
        .map(|mut queue| std::mem::take(&mut *queue))
        .unwrap_or_default();
    for (menu, clicks) in pending {
        menu.click(host, &clicks);
    }
}
