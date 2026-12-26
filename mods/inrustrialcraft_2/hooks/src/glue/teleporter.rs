//! The teleporter (`TileEntityTeleporter`): it has no buffer; the storage blocks beside it pay for
//! each body it sends. The rules are in `ic2::field::teleporter`.

use super::fields::FieldWorld;
use super::{eu, items};
use ic2::field::teleporter::{Teleporter, Transmitter};
use mod_api::*;
use rekkit_hooks::{Entity, Game, bridge, machine};
use std::collections::HashMap;

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("teleporter")
        .blocks(&["teleporter"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, TeleporterBlock) {
        log::error!("inrustrialcraft_2:teleporter: {error:?}");
    }
    eu::joins(r, &entity, eu::nowhere);
    let transmitter = r.item_key("inrustrialcraft_2:frequency_transmitter");
    r.item_part(transmitter, TransmitterItem);
}

fn link(item: &ItemStack) -> Transmitter {
    let data = bridge::custom_data(item);
    let part = |key: &str| data.get(key).and_then(|value| value.parse().ok());
    Transmitter {
        target_set: items::flag(item, "targetSet"),
        target: ["targetX", "targetY", "targetZ"].map(|key| part(key).unwrap_or(0)),
    }
}

fn keep(game: &mut Game, link: &Transmitter) {
    let [x, y, z] = link.target;
    let entries = HashMap::from([
        ("targetX".to_string(), x.to_string()),
        ("targetY".to_string(), y.to_string()),
        ("targetZ".to_string(), z.to_string()),
    ]);
    items::change_held(game, |item| {
        items::set_flag(item, "targetSet", link.target_set);
        bridge::set_custom_data(item, &entries, None);
    });
}

/// The frequency transmitter (`ItemFrequencyTransmitter`).
struct TransmitterItem;

#[mod_api::horizon_part]
impl ItemPart for TransmitterItem {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut link = link(event.stack);
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let mut world = FieldWorld::new(&mut game);
        link.use_on(&mut world, event.pos, 0)?;
        keep(world.into_inner(), &link);
        game.answer()
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut link = link(event.stack);
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() {
            return Some(InteractionResult::Success);
        }
        let mut world = FieldWorld::new(&mut game);
        link.unlink(&mut world, 0)?;
        keep(world.into_inner(), &link);
        Some(InteractionResult::Success)
    }
}

struct TeleporterBlock;

#[mod_api::horizon_part]
impl BlockPart for TeleporterBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for TeleporterBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        super::kit::ticked(host, event, tick);
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let state = host.block_state_string(event.state);
        let active = state.is_some_and(|state| state.contains("active=true"));
        super::kit::hum(
            host,
            event.pos,
            active,
            "machines.teleporter.tele_charged_loop",
        );
    }
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut state = machine::load::<Teleporter>(&entity.nbt).unwrap_or_default();
    let mut world = FieldWorld::new(game);
    let sent = state.tick(&mut world, pos);
    let game = world.into_inner();
    if sent {
        super::kit::sound(game, pos, "machines.teleporter.tele_use");
    }
    super::kit::set_active(game, pos, state.active);
    machine::store(&mut entity.nbt, &state);
}
