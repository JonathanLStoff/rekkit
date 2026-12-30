//! The crystal capacitor (`TileCrystalCapacitor`): its exchange with the aura, and its vis on the item.

use crate::glue::aura;
use crate::glue::tooltip::GREY;
use mod_api::*;
use rekkit_hooks::{Game, bridge};
use tc::aura::node::NodeChange;
use tc::crystal_capacitor::{AMOUNT, BLOCK, PERIOD, STORED, exchange, is_due, tooltip};

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, Capacitor);
    let entity = r.block_entity_type("crystal_capacitor");
    let entity = entity.blocks(&["crystal_capacitor"]).build();
    if let Err(error) = r.block_entity_part(&entity, CapacitorEntity) {
        log::error!("{BLOCK}: {error:?}");
    }
    let item = r.item_key(BLOCK);
    r.item_part(item, Capacitor);
}

/// The vis in a placed capacitor's data, for its tick and for what draws it.
pub fn stored(nbt: &Compound) -> i16 {
    bridge::nbt(nbt)
        .get(STORED)
        .and_then(|vis| vis.parse().ok())
        .unwrap_or(0)
}

fn store(nbt: &mut Compound, vis: i16) {
    nbt.insert(STORED.into(), Tag::Short(vis));
}

/// The vis an item holds, if it says so.
fn amount(stack: &ItemStack) -> Option<i16> {
    bridge::custom_data(stack).get(AMOUNT)?.parse().ok()
}

/// The loot table copies the vis to the item, also when it is 0: without it, an empty capacitor stacks with
/// new ones.
pub fn block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    if level.state_block(event.state) != Some(BLOCK) {
        return;
    }
    for drop in event.drops.iter_mut() {
        if amount(&drop.stack) == Some(0) {
            bridge::remove_custom_data(&mut drop.stack, AMOUNT);
        }
    }
}

/// The item of a capacitor with this vis, like the one its loot table gives.
fn item(host: &dyn Host, vis: i16) -> Option<ItemStack> {
    let mut stack = ItemStack::new(host.item_key(&Identifier::parse(BLOCK).ok()?)?, 1)?;
    if let Some(patch) = components(vis)
        && let Err(error) = stack.apply_components(&patch)
    {
        log::error!("a crystal capacitor lost its {vis} vis: {error:?}");
    }
    Some(stack)
}

/// What an item with this vis has beyond a new one's components.
fn components(vis: i16) -> Option<Compound> {
    let data = [(AMOUNT.into(), Tag::Short(vis))].into();
    (vis > 0).then(|| [("minecraft:custom_data".into(), Tag::Compound(data))].into())
}

struct Capacitor;

#[mod_api::horizon_part]
impl BlockPart for Capacitor {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(vis) = event.stack.and_then(amount) else {
            return;
        };
        let mut game = Game::at(host, event.level);
        game.native_with_mod_block_entity(event.pos, |entity| store(&mut entity.nbt, vis));
        game.sync(event.pos);
    }

    /// A creative break asks no loot table, but the original drops the capacitor then too
    /// (`BlockCrystal:171-187`). The removal is left to the game.
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let player = event.player_ref(&*host)?;
        if player.is_creative(&*host) != Some(true) {
            return None;
        }
        let level = host.level(host.dimension())?;
        let nbt = host.block_entity(level, event.pos)?.data(&*host)?;
        let drop = item(&*host, stored(&nbt))?;
        if let Err(error) = level.pop_resource(host, event.pos, drop) {
            log::error!("the capacitor broken at {:?} is lost: {error:?}", event.pos);
        }
        None
    }
}

struct CapacitorEntity;

#[mod_api::horizon_part]
impl BlockPart for CapacitorEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for CapacitorEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        store(&mut nbt, 0);
        Some(nbt)
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let level = host.level(host.dimension());
        let Some(now) = level.and_then(|level| level.game_time(&*host)) else {
            return;
        };
        // The low bits are enough to measure a wait.
        let now = now as i32;
        if !is_due(now, event.entity.data.first().copied()) {
            return;
        }
        let centre = event.pos.map(|at| f64::from(at) + 0.5);
        let keys = aura::within_base(host, centre);
        if keys.is_empty() {
            // As in the original, the wait starts only once there is a node.
            return;
        }
        let nodes: Vec<_> = keys
            .into_iter()
            .filter_map(|key| aura::node(host, key))
            .map(|node| (node.key, node.level, node.base))
            .collect();

        *event.reply = BlockEntityTickReply::Changed;
        event.entity.data = vec![now.wrapping_add(PERIOD)];
        let mut vis = stored(&event.entity.nbt);
        let Some((key, change)) = exchange(&mut vis, nodes) else {
            return;
        };
        if aura::change(host, key, &NodeChange::level(change)) {
            store(&mut event.entity.nbt, vis);
            host.block_entity_sync(event.pos);
        }
    }

    /// The clients get the vis, for the colour of the crystals.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }
}

#[mod_api::horizon_part]
impl ItemPart for Capacitor {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(line) = amount(event.stack).and_then(tooltip) {
            event.lines.push((Text::literal(line), GREY));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dropped_item_has_the_vis_unless_empty() {
        let patch = components(37).unwrap();
        let Some(Tag::Compound(data)) = patch.get(&"minecraft:custom_data".into()) else {
            panic!("{patch:?}");
        };
        assert_eq!(data.get(&AMOUNT.into()), Some(&Tag::Short(37)));
        assert_eq!(components(0), None);
    }

    #[test]
    fn reads_the_vis_whatever_number_a_command_wrote() {
        let mut nbt = Compound::default();
        assert_eq!(stored(&nbt), 0);
        store(&mut nbt, 42);
        assert_eq!(nbt.get(&STORED.into()), Some(&Tag::Short(42)));
        assert_eq!(stored(&nbt), 42);
        nbt.insert(STORED.into(), Tag::Int(97));
        assert_eq!(stored(&nbt), 97);
    }
}
