//! An elevator's ride: the client tells of the key, the server finds the elevator and moves the
//! player.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::transport::elevator::Colour;
use ox::transport::elevator_rotating::turns_to;
use ox::transport::elevator_search::{
    Action, Cell, Limits, Shaft, Way, cost, default_action, find, pay, rules,
};
use ox::transport::elevator_teleport::{Keys, lands, level_of, points, read, under, write};
use rekkit_hooks::game::Game;

use super::elevator::{ELEVATOR, ROTATING, colour_of};
use super::elevator_rotating::FACING;

const CHANNEL: &str = "openblocks:elevator";
const SOUND: &str = "openblocks:elevator.activate";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    r.add_payload(
        PayloadDeclaration::new(
            PayloadId(CHANNEL.into()),
            "1".into(),
            PayloadProtocol::Play,
            PayloadDirection::ToServer,
            true,
            HandlerThread::Main,
        ),
        Some(Arc::new(Rides)),
        None,
    );
}

static KEYS: LazyLock<Mutex<Keys>> = LazyLock::new(Mutex::default);

/// The jump or the sneak itself still happens, as in the original.
pub fn movement_input(host: &dyn ClientHost, event: &MovementInputEvent) {
    let pressed = KEYS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .pressed(event.jump, event.sneak);
    for way in pressed {
        if stands_on_elevator(host) != Some(true) {
            return;
        }
        let sent =
            host.queue_payload_to_server(&PayloadId(CHANNEL.into()), PayloadBytes(write(way)));
        // A server without the mod has no elevators that answer.
        if let Err(error) = sent {
            log::debug!("{CHANNEL}: {error:?}");
        }
    }
}

fn stands_on_elevator(host: &dyn ClientHost) -> Option<bool> {
    let player = host.local_player()?;
    let block = player
        .level(host)?
        .block_state(host, under(player.entity().position(host)?))?
        .block();
    Some(
        [ELEVATOR, ROTATING]
            .iter()
            .any(|id| host.block_key(id) == Some(block)),
    )
}

struct Rides;

impl IPayloadHandler for Rides {
    fn handle(
        &self,
        payload: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        // A client may send anything, and the player may be gone by now: neither is an error.
        if let (Some(way), Ok(player)) = (read(&payload.0), context.player())
            && let Ok(host) = context.server_host()
        {
            ride(host, player, way);
        }
        Ok(())
    }
}

fn ride(host: &mut dyn ServerHost, player: PlayerRef, way: Way) -> Option<()> {
    let entity = player.entity();
    let level = player.level(host)?;
    if entity.is_passenger(host) != Some(false) {
        return None;
    }
    let feet = entity.position(host)?;
    let from = under(feet);
    let [low, high] = entity.bounding_box(host)?;
    let tall = high[1] - low[1];

    let settings = settings();
    let settings = &settings.dropblock;
    let game = Game::at(host, level);
    let (lowest, height) = game.native_world_height();
    let column = Column {
        game: &game,
        x: from[0],
        z: from[2],
        heights: lowest..lowest.saturating_add(height),
        rules: rules_in_force(&game, &settings.special_block_rules),
        ignore_half_blocks: settings.ignore_half_blocks,
    };
    let Some(Cell::Elevator { colour, .. }) = column.cell(from[1]) else {
        return None;
    };
    let limits = Limits {
        reach: settings.reach(height),
        ignore_blocks: settings.ignore_all_blocks,
        max_in_the_way: settings.max_pass_through,
        small_blocks_have_room: settings.irregular_blocks_are_passable,
    };
    let stop = find(&column, from[1], way, colour, tall, &limits)?;

    let ratio = settings.elevator_xp_drain_ratio;
    if ratio != 0.0 && player.is_creative(host) != Some(true) {
        let experience = player.experience(host)?;
        let had = points(experience.level, experience.progress);
        let (levels, into) = level_of(pay(had, cost(ratio, feet[1], stop.y))?);
        player.set_experience_levels(host, levels);
        player.set_experience_points(host, into);
    }

    let [yaw, pitch] = entity.rotation(host)?;
    let turned = stop.turns_to.unwrap_or(yaw);
    let to = lands(feet, from, stop.y, settings.center_on_block);
    if entity.teleport_to(host, to, Some([turned, pitch])) {
        level.play_sound(host, SOUND, to, SoundSource::Players, 1.0, 1.0);
    }
    Some(())
}

/// The cells over and under an elevator.
struct Column<'a> {
    game: &'a Game<'a>,
    x: i32,
    z: i32,
    heights: std::ops::Range<i32>,
    rules: Arc<HashMap<String, Action>>,
    ignore_half_blocks: bool,
}

impl Column<'_> {
    fn at(&self, y: i32) -> [i32; 3] {
        [self.x, y, self.z]
    }
}

impl Shaft for Column<'_> {
    fn cell(&self, y: i32) -> Option<Cell> {
        let pos = self.at(y);
        if !self.heights.contains(&y) || !self.game.is_loaded(pos) {
            return None;
        }
        let host = &*self.game.host;
        let state = self.game.level.block_state(host, pos)?;
        let colour = || -> Colour { colour_of(state, &host.block_states()) };
        Some(match self.game.native_block(pos).as_str() {
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => Cell::Air,
            ELEVATOR => Cell::Elevator {
                colour: colour(),
                turns_to: None,
            },
            ROTATING => Cell::Elevator {
                colour: colour(),
                turns_to: self
                    .game
                    .native_block_property(pos, FACING)
                    .and_then(|facing| turns_to(&facing)),
            },
            _ => Cell::Block,
        })
    }

    fn collision(&self, y: i32) -> Option<[f64; 6]> {
        let host = &*self.game.host;
        let pos = self.at(y);
        let state = self.game.level.block_state(host, pos)?;
        let boxes = self
            .game
            .level
            .block_shape(host, state, pos, BlockShapeKind::Collision)?;
        boxes.into_iter().reduce(|a, b| {
            std::array::from_fn(|i| {
                if i < 3 {
                    a[i].min(b[i])
                } else {
                    a[i].max(b[i])
                }
            })
        })
    }

    fn action(&self, y: i32) -> Action {
        let pos = self.at(y);
        let rule = self.rules.get(&self.game.native_block(pos)).copied();
        rule.unwrap_or_else(|| {
            // Asked only for the setting: `isNormalCube`, which redstone conducts through.
            let full = !self.ignore_half_blocks
                || self.game.level.is_redstone_conductor(&*self.game.host, pos) == Some(true);
            default_action(self.ignore_half_blocks, full)
        })
    }
}

type Rules = Arc<HashMap<String, Action>>;

/// The rules last asked for, and the entries they were made from.
static RULES: LazyLock<Mutex<(Vec<String>, Rules)>> = LazyLock::new(Mutex::default);

fn rules_in_force(game: &Game, entries: &[String]) -> Rules {
    let mut kept = RULES.lock().unwrap_or_else(PoisonError::into_inner);
    if kept.0 != entries {
        let (made, problems) = rules(entries, |block| game.host.block_key(block).is_some());
        for problem in problems {
            log::warn!("{problem}");
        }
        *kept = (entries.to_vec(), Arc::new(made));
    }
    kept.1.clone()
}
