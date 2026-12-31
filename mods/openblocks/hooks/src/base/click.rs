//! Ends a click at the block that took it.
//!
//! What a block does is the server's to decide, and the engine tells the client nothing of it: the
//! client would go on and use the off hand too, so that a torch in it is placed at every machine
//! that is opened.

use mod_api::*;
use ox::base::click::{Takes, takes};
use ox::base::config::settings;
use ox::decor::flag::{self, clicked};
use ox::paint::canvas::Click;
use ox::paint::paintcan::Dip;
use ox::xp::tank::drink;
use ox::xp::xpjuice;

use crate::paint::{canvas, paint_brush, paintcan};
use crate::transport::elevator;
use crate::xp::tank;

const BUCKET: &str = "minecraft:bucket";
const FACING: &str = "facing";

pub fn use_item_on_block(host: &HostSide, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    let HostSide::Client(host) = host else {
        return Flow::Continue;
    };
    // An off hand's click comes only when the main hand did nothing.
    if event.phase != UsePhase::Block || event.click.hand != Hand::Main {
        return Flow::Continue;
    }
    if is_taken(&**host, event.click) != Some(true) {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Success;
    Flow::Cancel
}

/// Whether the server will find something to do, by what the client knows.
fn is_taken(host: &dyn ClientHost, click: &BlockClick<'_>) -> Option<bool> {
    let level = host.client_session().client_level()?;
    let how = takes(&level.block(host, click.pos)?.id(host))?;
    let sneaks = || {
        let player = host.local_player()?;
        player.entity().is_shift_key_down(host)
    };
    let data = || host.block_entity(level, click.pos)?.data(host);
    let held = click.stack.map(|stack| stack.item().id(host));
    let held = held.as_deref();
    Some(match how {
        Takes::Always => true,
        Takes::Standing => sneaks() != Some(true),
        Takes::Dye => !elevator::colours(host, click.stack?.item()).is_empty(),
        Takes::Flag => {
            let state = level.block_state(host, click.pos)?;
            let states = host.block_states();
            let facing = state.property(&states, FACING).ok().flatten()?;
            let turns = clicked(facing, sneaks()?) == flag::Click::Turns;
            held.is_none() || !turns
        }
        Takes::PaintCan => {
            let brush = held == Some(paint_brush::BRUSH);
            paintcan::read(&data()?).clicked(brush) != Dip::Nothing
        }
        Takes::Canvas => {
            let mut canvas = canvas::read(&data()?);
            let side = canvas::side_of(click.hit.face)?;
            !held.is_some_and(canvas::is_tool) && canvas.click(side, sneaks()?) != Click::Passed
        }
        Takes::Tank => {
            let Some(stack) = click.stack else {
                let own = tank::read(&data()?);
                let ratio = settings().features.xp_to_liquid_ratio;
                let juice = own.fluid_id() == Some(xpjuice::ID);
                return Some(juice && drink(own.amount_mb(), 1, ratio).is_some());
            };
            held == Some(BUCKET) || host.bucket_fluid(stack.item()).is_some()
        }
    })
}
