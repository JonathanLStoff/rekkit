use crate::tools::{self, ACTIONS, Action, FE, MAX_FE};
use mod_api::*;
use mrfs::ID;
use rekkit_hooks::bridge::{custom_data, custom_data_text, set_custom_data};
use rekkit_hooks::{Game, Stack};
use std::collections::HashMap;

pub const MULTITOOL: &str = "mrfs:multitool";
const MODE: &str = "mffs_mode";
const CRYSTAL_MAX: i64 = 5_000_000;
pub const CARD_MAX: i64 = 10_000_000;
const CHARGED: [(&str, i64); 8] = [
    ("multitool", MAX_FE),
    ("wrench", MAX_FE),
    ("switch", MAX_FE),
    ("debugger", MAX_FE),
    ("personal_id_writer", MAX_FE),
    ("field_transporter", MAX_FE),
    ("force_power_crystal", CRYSTAL_MAX),
    ("power_card", CARD_MAX),
];

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(&format!("{ID}:multitool"));
    r.item_part(key, Multitool);
}

fn mode_of(data: &HashMap<String, String>) -> usize {
    data.get(MODE)
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0)
        % ACTIONS.len()
}

pub fn action(stack: &Stack) -> Action {
    ACTIONS[mode_of(&custom_data_text(stack.extra.as_deref()))]
}

fn capacity(game: &Game, stack: &ItemStack) -> Option<i64> {
    let item = game.stack(stack).item;
    CHARGED
        .iter()
        .find(|(name, _)| format!("{ID}:{name}") == item)
        .map(|(_, max)| *max)
}

fn sync_bar(game: &Game, stack: &mut ItemStack, fe: i64, max: i64) {
    if game.stack(stack).item != format!("{ID}:force_power_crystal") {
        return;
    }
    stack.set_damage((100 - fe * 100 / max) as u32);
}

pub fn charge_in(game: &Game, stack: &mut ItemStack, offered: i64) -> i64 {
    let Some(max) = capacity(game, stack) else {
        return 0;
    };
    let mut data = custom_data(stack);
    let have = tools::fe_of(&data);
    let taken = offered.clamp(0, (max - have).max(0));
    if taken > 0 {
        data.insert(FE.to_owned(), (have + taken).to_string());
        set_custom_data(stack, &data, None);
        sync_bar(game, stack, have + taken, max);
    }
    taken
}

pub fn drain_out(game: &Game, stack: &mut ItemStack, wanted: i64) -> i64 {
    let Some(max) = capacity(game, stack) else {
        return 0;
    };
    let mut data = custom_data(stack);
    let have = tools::fe_of(&data);
    let taken = wanted.clamp(0, have.max(0));
    if taken > 0 {
        data.insert(FE.to_owned(), (have - taken).to_string());
        set_custom_data(stack, &data, None);
        sync_bar(game, stack, have - taken, max);
    }
    taken
}

struct Multitool;

#[mod_api::horizon_part]
impl ItemPart for Multitool {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if !game.is_sneaking() {
            return None;
        }
        let held = game.held()?.clone();
        let mut data = custom_data_text(held.extra.as_deref());
        let next = (mode_of(&data) + 1) % ACTIONS.len();
        data.insert(MODE.to_owned(), next.to_string());
        let stack = tools::write(&mut game, None, &held, &data)?;
        game.set_held(&stack);
        Some(InteractionResult::Success)
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let held = game.held()?.clone();
        let action = self::action(&held);
        tools::act(&mut game, action, event.pos, event.face, event.player)
            .then_some(InteractionResult::Success)
    }
}
