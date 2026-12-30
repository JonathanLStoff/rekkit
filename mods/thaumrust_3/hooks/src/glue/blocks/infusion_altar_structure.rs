//! The infusion altar's shape: a casting wand makes it of four arcane stones, and it turns back when a part goes.
//!
//! The altar's block entity belongs to `infusion_altar`. It asks [`first`] which part holds the slots, and calls
//! [`throw_out`] when that part is removed.

use crate::glue::items::casting_wand;
use crate::glue::{net_effects, research};
use mod_api::*;
use std::sync::OnceLock;
use tc::infusion_altar::structure::{
    ALTAR, Cell, FIZZ, PART, Part, RESEARCH, SMOKE, STONE, VIS, fits, fizz_pitch, squares, stands,
    thrown,
};
use tc::items::wand_vis::CastingWand;

static LARGE_SMOKE: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = LARGE_SMOKE.set(r.particle_key("minecraft:large_smoke"));
    let altar = r.block_key(ALTAR);
    r.block_part(altar, Formed);
    for wand in CastingWand::ALL {
        let item = r.item_key(wand.id());
        r.item_part(item, OnStone);
    }
}

/// The part of an altar that stands at `pos`.
fn part(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Part> {
    if level.block(host, pos)?.id(host) != ALTAR {
        return None;
    }
    Part::from_name(&level.block_property(host, pos, PART)?)
}

/// The north-west part, which holds the slots, of the altar that has any part at `pos`.
pub fn first(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<[i32; 3]> {
    let first = part(host, level, pos)?.first(pos);
    (part(host, level, first) == Some(Part::NorthWest)).then_some(first)
}

/// For the block entity's `pre_remove_side_effects`: drops the grid and the wand, never the result.
pub fn throw_out(event: &mut PreRemoveSideEffectsEvent<'_>) {
    event.drops.extend(thrown(&event.entity.items));
}

fn is_stone(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    level
        .block(host, pos)
        .is_some_and(|block| block.id(host) == STONE)
}

/// `WandManager#createInfusionWorkbench`. None when nothing was made.
fn make_altar(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<()> {
    let level = host.level(click.dimension.key().id())?;
    if !is_stone(host, level, click.pos) || !research::is_complete(host, click.player, RESEARCH) {
        return None;
    }
    let player = host.player(click.player)?;
    // Before the vis is paid: without its states there is nothing to make.
    let mut states = Vec::with_capacity(Part::ALL.len());
    for part in Part::ALL {
        states.push((part, host.block_state_id(&part.state())?));
    }
    let wand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    let first = squares(click.pos).into_iter().find(|first| {
        fits(*first, |pos| is_stone(host, level, pos))
            && casting_wand::spend(host, player, &wand, VIS)
    })?;
    // Without telling the neighbours: a part that hears of a change before all four stand turns back.
    for (part, state) in states {
        let pos = part.at(first);
        if let Err(error) = level.set_block(host, pos, state, BlockUpdateFlags::CLIENTS) {
            log::error!("the altar's part at {pos:?} was not made: {error:?}");
        }
    }
    for part in Part::ALL {
        net_effects::block_sparkle(
            host,
            player.entity(),
            part.at(first),
            0,
            net_effects::SPARKLES,
        );
    }
    Some(())
}

/// A casting wand used on arcane stone (`ItemWandCasting#onItemUseFirst`).
struct OnStone;

#[mod_api::horizon_part]
impl ItemPart for OnStone {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        make_altar(host, event.click).map(|()| InteractionResult::SuccessServer)
    }

    /// Ends the click on the client too, where it can make an altar, so that the off hand is not used after it.
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Client(host) = host else {
            return None;
        };
        let level = host.level(host.dimension())?;
        let square = is_stone(&*host, level, event.pos)
            && squares(event.pos)
                .into_iter()
                .any(|first| fits(first, |pos| is_stone(&*host, level, pos)));
        (square && research::client_is_complete(host, RESEARCH))
            .then_some(InteractionResult::Success)
    }
}

/// What the altar's part sees at a place.
fn cell(level: &dyn LevelHost, pos: [i32; 3]) -> Cell {
    // An unloaded place reads as air.
    if !level.is_loaded(pos) {
        return Cell::Unknown;
    }
    let part = level
        .block_state(pos)
        .filter(|state| level.state_block(*state) == Some(ALTAR))
        .and_then(|state| Part::from_name(level.state_property(state, PART)?));
    part.map_or(Cell::Other, Cell::Part)
}

/// Smoke and a fizz where a part turned back.
fn fizzle(level: &mut dyn LevelWriteHost, pos: [i32; 3]) {
    let Some(mut random) = level.random() else {
        return;
    };
    let corner = pos.map(f64::from);
    let puffs: [[f64; 3]; SMOKE] =
        std::array::from_fn(|_| corner.map(|at| at + f64::from(random.next_float())));
    let pitch = fizz_pitch([random.next_float(), random.next_float()]);
    level.set_random(random);
    if let Some(smoke) = LARGE_SMOKE.get() {
        let smoke = ParticleOptions::simple(*smoke);
        for at in puffs {
            level.send_particles(&smoke, None, at, [0.0; 3], 0.0, 1);
        }
    }
    let (sound, volume) = FIZZ;
    level.play_sound(sound, corner, SoundSource::Blocks as usize, volume, pitch);
}

struct Formed;

#[mod_api::horizon_part]
impl BlockPart for Formed {
    /// `BlockInfusionWorkbench:145-196`. The stone's own update tells the parts beside it, so the far corner
    /// follows.
    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let BlockPos { x, y, z } = event.pos;
        let pos = [x, y, z];
        // As it is now: an update before this one may have turned it back already.
        let Cell::Part(part) = cell(level, pos) else {
            return;
        };
        if stands(part, pos, |at| cell(level, at)) {
            return;
        }
        let Some(stone) = level.block_state_id(STONE) else {
            log::error!("{STONE} has no state");
            return;
        };
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        if level.set_block(pos, stone, flags) {
            fizzle(level, pos);
        }
    }
}
