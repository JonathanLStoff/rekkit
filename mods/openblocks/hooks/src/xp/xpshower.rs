//! The XP shower in the world: it pulls XP juice from the block it hangs on and lets it fall as
//! orbs, with a spray of it on the clients.

use std::sync::OnceLock;

use mod_api::*;
use ox::base::config::settings;
use ox::xp::liquid_xp::xp_to_liquid;
use ox::xp::tank_fluid::stored;
use ox::xp::xpjuice;
use ox::xp::xpshower::{SIZE, behind, orbs, pour, works_at};
use ox::xp::xpshower_render::sprays;
use rekkit_hooks::game::Game;

use super::{tank, xp_orb_no_fly};

const SHOWER: &str = "openblocks:xpshower";
const FACING: &str = "facing";
/// When orbs came last, in ticks of the level.
const POURED: &str = "poured";

static SPRAY: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let _ = SPRAY.set(r.particle_key("openblocks:xp_spray"));
    let entity = r
        .block_entity_type("xpshower")
        .blocks(&["xpshower"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Shower) {
        log::error!("{SHOWER}: {error:?}");
    }
}

struct Shower;

/// What is in its tank. The original saves it beside the block's own data, not under a name.
fn buffer(data: &Compound) -> u32 {
    let held = tank::saved(data, SIZE);
    if held.fluid_id() == Some(xpjuice::ID) {
        held.amount_mb()
    } else {
        0
    }
}

fn keep(data: &mut Compound, mb: u32) {
    tank::save(data, &stored(xpjuice::ID, mb.into(), SIZE));
}

fn poured(data: &Compound) -> Option<i64> {
    match data.get(&POURED.into()) {
        Some(Tag::Long(at)) => Some(*at),
        _ => None,
    }
}

#[mod_api::horizon_part]
impl BlockPart for Shower {
    /// It faces away from the wall it is put on, and goes on no floor or ceiling.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = match event.context.face {
            Direction::North => "north",
            Direction::South => "south",
            Direction::West => "west",
            Direction::East => "east",
            _ => return Some(None),
        };
        Some(event.state.with(&level.block_states(), FACING, facing).ok())
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Shower {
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
        let mut data = Compound::default();
        keep(&mut data, 0);
        Some(data)
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let now = game.game_time();
        // Asked each time: the original remembers the answer, and forgets it with the chunk, so
        // that a loaded shower stays off until a block beside it changes.
        if !works_at(now) || game.native_neighbor_signal(pos) > 0 {
            return;
        }
        let had = buffer(&event.entity.nbt);
        let holds = had + pull(&mut game, pos, SIZE.saturating_sub(had));
        let ratio = settings().features.xp_to_liquid_ratio;
        let (points, mut left) = pour(holds, ratio);
        let [x, y, z] = pos.map(f64::from);
        // The original's orb lies around its place, not on it. With a block under the shower that
        // would put it into that block.
        let under = [x + 0.25, y - 0.25, z + 0.25, x + 0.75, y, z + 0.75];
        let free = game.level.has_collisions(&*game.host, under) == Some(false);
        let low = if free { y - 0.25 } else { y };
        let mut fell = false;
        for value in orbs(points) {
            let at = [x + 0.5, low, z + 0.5];
            if xp_orb_no_fly::spawn(game.host, game.level, at, value).is_some() {
                fell = true;
            } else {
                left += xp_to_liquid(u32::from(value.unsigned_abs()), ratio);
            }
        }
        if left != had {
            keep(&mut event.entity.nbt, left);
            *event.reply = BlockEntityTickReply::Changed;
        }
        if fell {
            event.entity.nbt.insert(POURED.into(), Tag::Long(now));
            *event.reply = BlockEntityTickReply::Changed;
            game.sync(pos);
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        if let Some(at) = poured(&event.entity.nbt) {
            sent.insert(POURED.into(), Tag::Long(at));
        }
        Some(sent)
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let (Some(last), Some(&spray)) = (poured(&event.entity.nbt), SPRAY.get()) else {
            return;
        };
        let level = host.local_player().and_then(|player| player.level(host));
        let Some(now) = level.and_then(|level| level.game_time(host)) else {
            return;
        };
        if sprays(now, last, host.graphics_options().particles) {
            let [x, y, z] = event.pos.map(f64::from);
            let at = [x + 0.5, y + 0.4, z + 0.5];
            // How it scatters and falls is in the particle's own file.
            host.add_particle(&ParticleOptions::simple(spray), at, [0.0; 3]);
        }
    }
}

/// Takes up to `mb` of XP juice, and nothing else, out of the block behind the shower.
fn pull(game: &mut Game, pos: [i32; 3], mb: u32) -> u32 {
    let facing = game.native_block_property(pos, FACING);
    let Some(step) = facing.as_deref().and_then(behind) else {
        return 0;
    };
    let front = match step {
        [0, _, -1] => Direction::South,
        [0, _, _] => Direction::North,
        [-1, ..] => Direction::East,
        _ => Direction::West,
    };
    let wall = std::array::from_fn(|i| pos[i] + step[i]);
    let Some(key) = game.host.fluid_key(xpjuice::ID).filter(|_| mb > 0) else {
        return 0;
    };
    let Some(tanks) = game.level.capability(game.host, &FLUIDS, wall, Some(front)) else {
        return 0;
    };
    let juice = FluidResource::of(&FluidStack::new(key, 1));
    let taken = game
        .host
        .transaction(|host, tx| Ok::<_, ()>(tanks.extract_any(host, tx, &juice, mb)));
    taken.unwrap_or(0)
}
