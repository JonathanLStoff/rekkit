use super::linking::{chat, edit_held, read_link, read_pages, set_age, set_link, write_slot};
use crate::ages;
use ex::linking::options::LinkOptions;
use mod_api::*;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub const ID: &str = "mystcraft:agebook";

pub fn bound(stack: &ItemStack) -> bool {
    super::linking::read_age(stack).is_some_and(|slot| ages::spec(slot).is_some())
}

fn fresh(host: &dyn ServerHost, stack: &ItemStack) -> Option<(usize, LinkOptions)> {
    let pages = read_pages(stack);
    let symbols: Vec<&str> = pages.iter().map(String::as_str).collect();
    let seed = rekkit_hooks::bridge::custom_data(stack)
        .remove("mystcraft_seed")
        .and_then(|text| text.parse::<i64>().ok())
        .unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_nanos() as i64)
        });
    let spec = ex::age::build(&symbols, seed);
    let name = spec.name.clone();
    let slot = ages::bind(host, spec)?;
    let link = LinkOptions {
        dimension: ages::dimension(slot),
        name,
        age: Some(slot),
        ..LinkOptions::default()
    };
    Some((slot, link))
}

pub fn bind(host: &mut dyn ServerHost, event: &UseItemEvent<'_>) -> Option<String> {
    if bound(event.stack) {
        return None;
    }
    let Some((slot, link)) = fresh(&*host, event.stack) else {
        log::warn!(
            "mystcraft: age book refused: no free age slot or the age table could not be saved"
        );
        chat(
            host,
            event.player,
            "No free age slot: this book cannot be linked yet.",
        );
        return None;
    };
    let title = link.name.clone();
    let done = edit_held(host, event.player, event.stack, |item| {
        set_age(item, slot);
        set_link(item, &link);
    });
    if !done {
        ages::release(&*host, slot);
        return None;
    }
    Some(title)
}

static RETRY_IN: AtomicU32 = AtomicU32::new(0);

const RETRY_TICKS: u32 = 200;

pub fn tick(host: &mut dyn ServerHost, event: &InventoryTickEvent<'_>) {
    if event.slot < 0 || bound(event.stack) || !ages::has_free_slot() {
        return;
    }
    let waiting = RETRY_IN.load(Ordering::Relaxed);
    if waiting > 0 {
        RETRY_IN.store(waiting - 1, Ordering::Relaxed);
        return;
    }
    let Some(player) = host.acting_player().map(|p| p.uuid()) else {
        return;
    };
    let Some((slot, link)) = fresh(&*host, event.stack) else {
        RETRY_IN.store(RETRY_TICKS, Ordering::Relaxed);
        return;
    };
    let mut item = event.stack.clone();
    set_age(&mut item, slot);
    set_link(&mut item, &link);
    write_slot(host, player, event.slot, &item);
}

pub fn tooltip(event: &mut ItemTooltipEvent<'_>) {
    let Some(link) = read_link(event.stack) else {
        return;
    };
    event.lines.push((
        Text::translate("tooltip.mystcraft.agebook", vec![Text::literal(link.name)]),
        0xFFAA_AAAA,
    ));
}
