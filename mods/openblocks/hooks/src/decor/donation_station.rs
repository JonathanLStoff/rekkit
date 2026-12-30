//! The donation station in the world: the piggy it is drawn as, and the chests it lies in. Its slot
//! and its screen are `donation_station_screen`.

use mod_api::serde_json::json;
use mod_api::*;
use ox::base::config::settings;
use ox::base::facing::towards_player;
use ox::decor::donation_station::{PIGGY, TEXTURE, WEIGHT, is_loot, turn};
use rekkit_hooks::game::Game;
use rekkit_hooks::model_box::ModelBox;

use super::mirrored;

pub const STATION: &str = "openblocks:donation_station";

const FACING: &str = "facing";
const READY: &str = "ready";
const SPRITE: &str = "openblocks:models/piggy";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let entity = r
        .block_entity_type("donation_station")
        .blocks(&["donation_station"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Station) {
        log::error!("{STATION}: {error:?}");
    }
}

/// Asked when the tables load: a change of the setting counts from the next `/reload` on.
pub fn loot_table_load(event: &mut LootTableLoadEvent<'_>) {
    if !is_loot(event.id, settings().loot.donation_station) {
        return;
    }
    let entry = json!({ "type": "minecraft:item", "name": STATION, "weight": WEIGHT });
    let pool = event
        .table
        .get_mut("pools")
        .and_then(|pools| pools.get_mut(0));
    let entries = pool.and_then(|pool| pool.get_mut("entries"));
    match entries.and_then(|entries| entries.as_array_mut()) {
        Some(entries) => entries.push(entry),
        None => log::warn!("{} has no pool for {STATION}", event.id),
    }
}

struct Station;

#[mod_api::horizon_part]
impl BlockPart for Station {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = towards_player(event.context.yaw);
        Some(event.state.with(&level.block_states(), FACING, facing).ok())
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let mut game = Game::at(host, level).with_player(event.click.player, None);
        if game.is_sneaking() {
            return None;
        }
        game.open_menu(event.click.pos, player);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Station {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, _: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        // The engine gives a new block entity its slot with its first written tick.
        let nbt = &mut event.entity.nbt;
        if nbt.get(&READY.into()).is_none() {
            nbt.insert(READY.into(), Tag::Byte(1));
        } else {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let state = host.block_state_string(event.state).unwrap_or_default();
        let facing = state
            .split_once("facing=")
            .map_or("", |(_, rest)| rest.split([',', ']']).next().unwrap_or(""));
        let draw = &mut *event.draw;
        draw.push();
        // The model is made upside down.
        draw.translate([0.5, 1.0, 0.5]);
        draw.rotate_about([1.0, 0.0, 0.0], 180.0, [0.0; 3]);
        draw.rotate_about([0.0, 1.0, 0.0], turn(facing), [0.0; 3]);
        for part in &PIGGY {
            draw.push();
            draw.translate(part.pivot.map(|v| v / 16.0));
            let [x, y, z] = part.turn.map(f32::to_degrees);
            draw.rotate_about([0.0, 0.0, 1.0], z, [0.0; 3]);
            draw.rotate_about([0.0, 1.0, 0.0], y, [0.0; 3]);
            draw.rotate_about([1.0, 0.0, 0.0], x, [0.0; 3]);
            let shape = ModelBox {
                texture: [TEXTURE; 2],
                ..ModelBox::new(part.at, part.size, part.offset)
            };
            for (corners, uv) in mirrored(shape) {
                draw.quad(SPRITE, corners, uv, 0x00FF_FFFF);
            }
            draw.pop();
        }
        draw.pop();
    }
}
