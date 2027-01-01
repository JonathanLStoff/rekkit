use ex::ranged::{self, Ammo};
use mod_api::*;
use rekkit_hooks::bridge::{custom_data, set_custom_data};
use rekkit_hooks::{Game, Stack};
use std::collections::HashMap;

pub const BREAK_PERCENT: f32 = 0.5;
pub const AMOUNT_KEY: &str = "tconstruct_ammo";
pub const DURABILITY_KEY: &str = "tconstruct_ammo_durability";

const TOOLTIP_COLOUR: u32 = 0xFFAA_AAAA;
const PLAYER_SLOTS: usize = 36;
const HOTBAR_SLOTS: usize = 9;

pub fn item_id(ammo: Ammo) -> &'static str {
    match ammo {
        Ammo::Arrow => "tconstruct:arrow",
        Ammo::Bolt => "tconstruct:bolt",
        Ammo::Javelin => "tconstruct:javelin",
    }
}

pub fn ammo_of(item: &str) -> Option<Ammo> {
    match item {
        "tconstruct:arrow" | "tconstruct:throwing_knife" | "tconstruct:shuriken" => {
            Some(Ammo::Arrow)
        }
        "tconstruct:bolt" => Some(Ammo::Bolt),
        "tconstruct:javelin" => Some(Ammo::Javelin),
        _ => None,
    }
}

pub fn stored(stack: &ItemStack) -> Option<u32> {
    custom_data(stack).get(AMOUNT_KEY)?.parse().ok()
}

pub fn set_durability(stack: &mut ItemStack, durability: u32) {
    let mut entries = custom_data(stack);
    entries.insert(DURABILITY_KEY.to_owned(), durability.to_string());
    set_custom_data(stack, &entries, None);
}

pub fn durability_in(entries: &HashMap<String, String>) -> u32 {
    entries
        .get(DURABILITY_KEY)
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

pub fn tooltip(event: &mut ItemTooltipEvent<'_>) {
    let Some(ammo) = crate::tables::id_of(event.stack.item()).and_then(ammo_of) else {
        return;
    };
    let count = stored(event.stack).unwrap_or(event.stack.count());
    let most = ranged::ammo_cap(durability_in(&custom_data(event.stack)), ammo);
    event
        .lines
        .push((Text::literal(format!("{count} / {most}")), TOOLTIP_COLOUR));
}

pub fn forget(stack: &mut ItemStack) {
    let mut entries = custom_data(stack);
    entries.remove(AMOUNT_KEY);
    set_custom_data(stack, &entries, None);
}

fn amount(game: &Game<'_>, stack: &Stack) -> u32 {
    game.engine(stack)
        .as_ref()
        .and_then(stored)
        .unwrap_or(stack.count)
}

fn with_amount(game: &Game<'_>, stack: &Stack, amount: u32) -> Option<Stack> {
    let mut engine = game.engine(stack)?;
    let stackable = game.host.max_stack_size(engine.item()).unwrap_or(1) > 1;
    let mut entries = custom_data(&engine);
    entries.insert(AMOUNT_KEY.to_owned(), amount.to_string());
    set_custom_data(&mut engine, &entries, None);
    Some(Stack {
        count: if stackable { amount.max(1) } else { 1 },
        ..game.stack(&engine)
    })
}

fn kind_data(game: &Game<'_>, stack: &Stack) -> Option<HashMap<String, String>> {
    let mut entries = custom_data(&game.engine(stack)?);
    entries.remove(AMOUNT_KEY);
    Some(entries)
}

fn search_order() -> Vec<usize> {
    let mut slots: Vec<usize> = (0..PLAYER_SLOTS).collect();
    slots.sort_by_key(|&slot| ranged::search_rank(slot < HOTBAR_SLOTS, false));
    slots
}

pub fn peek(game: &mut Game<'_>, ammo: Ammo) -> Option<Stack> {
    let id = item_id(ammo);
    for slot in search_order() {
        let Some(found) = game.slot(slot) else {
            continue;
        };
        if found.item == id && ranged::can_shoot(amount(game, &found)) {
            return Some(Stack {
                item: id.to_string(),
                count: 1,
                damage: 0,
                extra: None,
            });
        }
    }
    None
}

pub fn take(game: &mut Game<'_>, ammo: Ammo) -> Option<Stack> {
    let id = item_id(ammo);
    for slot in search_order() {
        let Some(found) = game.slot(slot) else {
            continue;
        };
        let left = amount(game, &found);
        if found.item != id || !ranged::can_shoot(left) {
            continue;
        }
        let rest = with_amount(game, &found, left - 1)?;
        game.set_slot(slot, Some(&rest));
        let mut thrown = game.engine(&found)?;
        let mut entries = custom_data(&thrown);
        entries.remove(AMOUNT_KEY);
        set_custom_data(&mut thrown, &entries, None);
        return Some(Stack {
            count: 1,
            ..game.stack(&thrown)
        });
    }
    None
}

pub fn spend(game: &Game<'_>, held: &Stack) -> Option<Stack> {
    with_amount(game, held, amount(game, held).saturating_sub(1))
}

pub fn refill(game: &mut Game<'_>, landed: &Stack) -> Option<Stack> {
    let Some(ammo) = ammo_of(&landed.item) else {
        return Some(landed.clone());
    };
    let Some(landed_data) = kind_data(game, landed) else {
        return Some(landed.clone());
    };
    let cap = ranged::ammo_cap(durability_in(&landed_data), ammo);
    let mut left = landed.count;
    for slot in search_order() {
        if left == 0 {
            break;
        }
        let Some(found) = game.slot(slot) else {
            continue;
        };
        if found.item != landed.item || kind_data(game, &found).as_ref() != Some(&landed_data) {
            continue;
        }
        let have = amount(game, &found);
        if have >= cap {
            continue;
        }
        let (total, rest) = ranged::ammo_fill_stack(have, cap, left);
        let Some(filled) = with_amount(game, &found, total) else {
            continue;
        };
        game.set_slot(slot, Some(&filled));
        left = rest;
    }
    (left > 0).then(|| Stack {
        count: left,
        ..landed.clone()
    })
}
