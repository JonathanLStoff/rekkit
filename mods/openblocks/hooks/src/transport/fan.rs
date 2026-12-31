//! The fan in the world. The server pushes what is not a player; each client pushes its own player,
//! for a player's movement is their client's.

use mod_api::*;
use ox::base::config::settings;
use ox::transport::fan::{Fan, power};
use ox::transport::fan_push::{Wind, reach};
use rekkit_hooks::game::Game;

use super::fan_render;
use crate::base::carries::carries;

pub const FAN: &str = "openblocks:fan";

const ANGLE: &str = "angle";
const POWER: &str = "power";

/// The original's player on a client is placed by the eyes, not by the feet, so the cone meets them
/// there.
const EYES: f64 = 1.62;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let entity = r.block_entity_type("fan").blocks(&["fan"]).build();
    if let Err(error) = r.block_entity_part(&entity, FanPart) {
        log::error!("{FAN}: {error:?}");
    }
}

struct FanPart;

#[mod_api::horizon_part]
impl BlockPart for FanPart {
    /// Only on top of a solid block, clicked from above. It stays when that block goes.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = event.context.pos;
        let stands = carries(level, [x, y - 1, z], BlockFace::Up);
        if event.context.face == Direction::Up && stands {
            None
        } else {
            Some(None)
        }
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(angle) = event.placer.and_then(|placer| placer.head_yaw(host)) else {
            return;
        };
        let mut game = Game::at(host, event.level);
        game.native_with_mod_block_entity(event.pos, |entity| {
            let fan = Fan {
                angle,
                ..read(&entity.nbt)
            };
            write(&mut entity.nbt, fan);
        });
        game.sync(event.pos);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FanPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        write(&mut nbt, Fan::default());
        Some(nbt)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        write(&mut sent, read(&event.entity.nbt));
        Some(sent)
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let mut fan = read(&event.entity.nbt);
        // Read every tick, not only when a neighbour changes: a changed setting shows at once.
        let by_redstone = settings().fan.is_redstone_activated;
        let signal = if by_redstone {
            game.native_neighbor_signal(pos)
        } else {
            0
        };
        let now = power(by_redstone, signal);
        if now != fan.power {
            fan.power = now;
            write(&mut event.entity.nbt, fan);
            game.sync(pos);
            *event.reply = BlockEntityTickReply::Changed;
        }
        blow(&mut game, pos, fan);
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let fan = read(&event.entity.nbt);
        let Some(player) = host.local_player() else {
            return;
        };
        let now = player
            .level(host)
            .and_then(|level| level.game_time(host))
            .unwrap_or(0);
        fan_render::turn(event.pos, fan, now);
        let Some(wind) = wind(event.pos, fan) else {
            return;
        };
        if player.is_creative(host) == Some(true) {
            return;
        }
        let push = player
            .entity()
            .position(host)
            .and_then(|[x, y, z]| wind.push([x, y + EYES, z]));
        if let Some([x, z]) = push {
            host.push_player([x as f32, 0.0, z as f32]);
        }
    }
}

fn wind(pos: [i32; 3], fan: Fan) -> Option<Wind> {
    let settings = settings();
    Wind::of(pos, fan, settings.fan.fan_force, settings.fan.fan_range)
}

/// Pushes every entity in the wind but the players.
fn blow(game: &mut Game, pos: [i32; 3], fan: Fan) {
    let Some(wind) = wind(pos, fan) else {
        return;
    };
    let (low, high) = reach(pos, settings().fan.fan_range);
    let found = game.level.entities_in(&*game.host, low, high);
    for entity in found.unwrap_or_default() {
        let push = entity
            .position(&*game.host)
            .and_then(|position| wind.push(position));
        let Some([x, z]) = push else {
            continue;
        };
        let kind = entity.kind(&*game.host);
        if kind.is_some_and(|kind| kind.id(&*game.host).as_str() != "minecraft:player") {
            entity.push(game.host, [x, 0.0, z]);
        }
    }
}

pub fn read(nbt: &Compound) -> Fan {
    let angle = match nbt.get(&ANGLE.into()) {
        Some(Tag::Float(bits)) => Some(f32::from_bits(*bits)),
        _ => None,
    };
    let power = match nbt.get(&POWER.into()) {
        Some(Tag::Byte(power)) => Some(*power),
        _ => None,
    };
    Fan::read(angle, power)
}

fn write(nbt: &mut Compound, fan: Fan) {
    nbt.insert(ANGLE.into(), Tag::Float(fan.angle.to_bits()));
    nbt.insert(POWER.into(), Tag::Byte(fan.power));
}
