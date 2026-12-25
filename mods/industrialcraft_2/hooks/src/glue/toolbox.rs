//! The toolbox (`ItemToolbox`): used empty, it packs the single items, scaffolds and mining pipes of
//! the hotbar into itself, and used packed, it gives them back. Its items are kept in its custom
//! data, as a JSON list; a packed toolbox has damage 1, an unpacked one 0.

use super::items;
use ic2::barrel;
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};
use std::collections::HashMap;

const BOXES: &str = "boxes";
const PACKED: u32 = 1;
/// The most items one toolbox holds: the original reads eight boxes back.
const MOST: usize = 8;

/// A stored stack: item id, count, damage and its other components.
type Boxed = (String, u32, u32, Option<String>);

pub fn register(r: &mut dyn Registrar) {
    let toolbox = r.item_key("industrialcraft_2:toolbox");
    r.item_part(toolbox, Toolbox);
}

fn boxes_of(item: &ItemStack) -> Vec<Boxed> {
    bridge::custom_data(item)
        .get(BOXES)
        .and_then(|text| serde_json::from_str(text).ok())
        .unwrap_or_default()
}

fn set_boxes(item: &mut ItemStack, boxes: &[Boxed]) {
    let text = serde_json::to_string(boxes).unwrap_or_else(|_| "[]".to_string());
    let entry = HashMap::from([(BOXES.to_string(), text)]);
    bridge::set_custom_data(item, &entry, None);
}

/// `ItemToolbox.pack`: takes what fits from the hotbar into the toolbox in hand.
fn pack(game: &mut Game, held: &ItemStack) {
    let Some(player) = game.player() else {
        return;
    };
    let Ok(snapshot) = game
        .host
        .server_player_inventory(player, PlayerInventoryKind::Player)
    else {
        return;
    };
    let mut boxes = boxes_of(held);
    let before = boxes.len();
    for (slot, found) in snapshot.slots.iter().take(9).enumerate() {
        let Some(item) = found else {
            continue;
        };
        let id = game.item_id(item.item());
        let max = game.host.max_stack_size(item.item()).unwrap_or(64);
        if boxes.len() >= MOST || !barrel::can_store_in_toolbox(&id, max) {
            continue;
        }
        let taken = game.host.server_take_inventory_stack(
            player,
            PlayerInventoryKind::Player,
            slot as u32,
            item,
        );
        if taken.is_err() {
            continue;
        }
        let Stack {
            item,
            count,
            damage,
            extra,
        } = game.stack(item);
        boxes.push((item, count, damage, extra));
    }
    if boxes.len() > before {
        items::change_held(game, |toolbox| {
            set_boxes(toolbox, &boxes);
            toolbox.set_damage(PACKED);
        });
    }
}

/// `ItemToolbox.unpack`: gives the stored items back to the player; any that do not fit stay in.
fn unpack(game: &mut Game, held: &ItemStack) {
    let Some(player) = game.player() else {
        return;
    };
    let boxes = boxes_of(held);
    if boxes.is_empty() {
        return;
    }
    let mut kept = Vec::new();
    for boxed in boxes {
        let stack = Stack {
            item: boxed.0.clone(),
            count: boxed.1,
            damage: boxed.2,
            extra: boxed.3.clone(),
        };
        let given = match game.engine(&stack) {
            Some(item) => game
                .host
                .server_give_inventory_stack(player, PlayerInventoryKind::Player, &item)
                .is_ok(),
            None => false,
        };
        if !given {
            kept.push(boxed);
        }
    }
    let damage = if kept.is_empty() { 0 } else { PACKED };
    items::change_held(game, |toolbox| {
        set_boxes(toolbox, &kept);
        toolbox.set_damage(damage);
    });
}

struct Toolbox;

#[mod_api::horizon_part]
impl ItemPart for Toolbox {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if event.stack.damage() == 0 {
            pack(&mut game, event.stack);
        } else {
            unpack(&mut game, event.stack);
        }
        Some(InteractionResult::Success)
    }
}
