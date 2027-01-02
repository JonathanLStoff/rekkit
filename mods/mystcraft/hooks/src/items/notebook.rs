use super::linking::{PAGES, read_pages};
use super::notebook_menu;
use mod_api::*;
use rekkit_hooks::{Game, bridge};
use std::collections::HashMap;

pub const ID: &str = "mystcraft:notebook";
const RANDOM: &str = "mystcraft_random";

pub struct Open;

#[mod_api::horizon_part]
impl ItemPart for Open {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        notebook_menu::open(host, event.player)?;
        Some(InteractionResult::Success)
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(holder) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let Ok(slot) = usize::try_from(event.slot) else {
            return;
        };
        let Some(range) = bridge::custom_data(event.stack).remove(RANDOM) else {
            return;
        };
        let Some(mut game) = Game::new(host).map(|game| game.with_player(holder, None)) else {
            return;
        };
        if game.item_id(event.stack.item()) != ID {
            return;
        }
        let Some(json) = fill_pages(&range) else {
            return;
        };
        let mut filled = event.stack.clone();
        bridge::set_custom_data(
            &mut filled,
            &HashMap::from([(PAGES.to_owned(), json)]),
            None,
        );
        bridge::remove_custom_data(&mut filled, RANDOM);
        let held = game.stack(&filled);
        game.set_slot(slot, Some(&held));
    }
}

fn fill_pages(range: &str) -> Option<String> {
    let mut state = seed();
    let (lo, hi) = range.split_once('-')?;
    let (lo, hi): (usize, usize) = (lo.trim().parse().ok()?, hi.trim().parse().ok()?);
    if hi < lo {
        return None;
    }
    let count = lo + next(&mut state, (hi - lo + 1) as u64) as usize;
    let mut pool: Vec<(&'static str, f32)> = ex::symbols::all()
        .filter(|s| s.rarity > 0.0)
        .map(|s| (s.id, s.rarity))
        .collect();
    let mut picked: Vec<String> = Vec::new();
    while picked.len() < count && !pool.is_empty() {
        let total: f32 = pool.iter().map(|(_, w)| w).sum();
        let mut roll = next(&mut state, 1 << 24) as f32 / (1u32 << 24) as f32 * total;
        let mut index = pool.len() - 1;
        for (i, (_, weight)) in pool.iter().enumerate() {
            if roll < *weight {
                index = i;
                break;
            }
            roll -= weight;
        }
        picked.push(pool.remove(index).0.to_owned());
    }
    ::serde_json::to_string(&picked).ok()
}

fn seed() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    nanos | 1
}

fn next(state: &mut u64, n: u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state % n.max(1)
}

pub fn tooltip(event: &mut ItemTooltipEvent<'_>) {
    let pages = read_pages(event.stack).len();
    event.lines.push((
        Text::translate(
            "tooltip.mystcraft.notebook",
            vec![Text::literal(pages.to_string())],
        ),
        0xFFAA_AAAA,
    ));
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(ID);
    r.item_part(item, Open);
}
