use super::{dig, tool_kind};
use crate::tool_data;
use ex::tools::block;
use mod_api::*;
use rekkit_hooks::Game;
use std::hash::{BuildHasher, Hasher};

pub struct Wielded;

#[mod_api::horizon_part]
impl ItemPart for Wielded {
    fn item_name(&self, host: &dyn Host, event: &mut ItemNameEvent<'_>) {
        super::tooltip::item_name(host, event);
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        super::placing::use_on(host, event)
    }

    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        super::effects::hit(host, event.stack, event.entity);
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        moss(host, event.stack, event.slot, event.selected);
        if !event.selected {
            return;
        }
        if tool_data::read(event.stack).is_some() {
            if let Some(fixed) = tool_data::with_rules(event.stack) {
                let Some(player) = host.acting_player().map(|p| p.uuid()) else {
                    return;
                };
                let Some(game) = Game::new(host) else {
                    return;
                };
                let held = game.stack(&fixed);
                game.with_player(player, None).set_held(&held);
            }
            return;
        }
        let Some(kind) = tool_kind(&*host, event.stack) else {
            return;
        };
        let Some(player) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let tool = tool_data::of(event.stack, &kind);
        let mut stack = event.stack.clone();
        tool_data::write(&mut stack, &tool);
        let Some(game) = Game::new(host) else {
            return;
        };
        let held = game.stack(&stack);
        game.with_player(player, None).set_held(&held);
    }
}

const MOSS_SKY_CHECK: u32 = 350;
const MOSS_DARK_CHECK: u32 = 1150;

fn moss(host: &mut dyn ServerHost, stack: &ItemStack, slot: i32, selected: bool) {
    let Some(kind) = tool_kind(&*host, stack) else {
        return;
    };
    let mut tool = tool_data::of(stack, &kind);
    let moss = tool.level("moss");
    if moss == 0 || tool.broken || tool.damage == 0 {
        return;
    }
    let Some(player) = host.acting_player().map(|p| p.uuid()) else {
        return;
    };
    let Some(game) = Game::new(host) else {
        return;
    };
    let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return;
    };
    let Some(at) = entity.position(&*game.host) else {
        return;
    };
    let pos = at.map(|c| c.floor() as i32);
    let sky = game.level.can_see_sky(&*game.host, pos) == Some(true);
    let check = if sky { MOSS_SKY_CHECK } else { MOSS_DARK_CHECK };
    if roll(check) >= moss {
        return;
    }
    tool.damage -= 1;
    let mut repaired = stack.clone();
    tool_data::write(&mut repaired, &tool);
    let mut game = game.with_player(player, None);
    let held = game.stack(&repaired);
    if selected {
        game.set_held(&held);
    } else if let Ok(slot) = usize::try_from(slot) {
        game.set_slot(slot, Some(&held));
    }
}

pub fn roll(n: u32) -> u32 {
    let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
    hasher.write_u32(n);
    (hasher.finish() % u64::from(n.max(1))) as u32
}

pub fn durability(host: &mut dyn ServerHost, event: &mut ItemDurabilityCancelEvent<'_>) {
    let Some(kind) = tool_kind(&*host, event.stack) else {
        return;
    };
    event.cancelled = true;
    if dig::extra_running() {
        return;
    }
    let Some(player) = event.player else {
        return;
    };
    let mut tool = tool_data::of(event.stack, &kind);
    let saved = block::saves_durability(tool.reinforced(), &mut |n| roll(n));
    if !saved {
        tool.damage = tool
            .damage
            .saturating_add(u32::try_from(event.amount).unwrap_or(0));
    }
    if tool.damage >= tool.durability() {
        tool.broken = true;
    }
    let mut stack = event.stack.clone();
    tool_data::write(&mut stack, &tool);
    let Some(game) = Game::new(host) else {
        return;
    };
    let held = game.stack(&stack);
    game.with_player(player, None).set_held(&held);
}
