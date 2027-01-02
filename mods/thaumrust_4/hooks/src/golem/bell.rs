use super::{SIDES, golem, keep};
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::bridge;
use std::collections::HashMap;
use tc::golem::{Golem, Marker, Side, Upgrade};

const LINK: &str = "golem";
const ORB: &str = "random.orb";

pub(super) struct Bell;

pub(super) fn link(game: &mut Game<'_>, id: u32, stack: &ItemStack) -> bool {
    let Some(entity) = game.host.entity(id) else {
        return false;
    };
    let mut held = stack.clone();
    let data = HashMap::from([(LINK.to_owned(), id.to_string())]);
    bridge::set_custom_data(&mut held, &data, None);
    game.set_held(&game.stack(&held));
    if let Some(at) = entity.position(&*game.host) {
        game.play_sound(ORB, at, 0.7, 1.0);
    }
    true
}

fn linked(stack: &ItemStack) -> Option<u32> {
    bridge::custom_data(stack).get(LINK)?.parse().ok()
}

fn mark(golem: &mut Golem, pos: [i32; 3], side: Side, sneak: bool) {
    let order = golem.upgrades.contains(&Some(Upgrade::Order));
    let Some(i) = golem
        .markers
        .iter()
        .position(|m| m.pos == pos && m.side == side)
    else {
        golem.markers.push(Marker {
            pos,
            side,
            colour: None,
        });
        return;
    };
    let colour = golem.markers[i].colour;
    match colour {
        Some(c) if order && !sneak && c < 15 => golem.markers[i].colour = Some(c + 1),
        None if order && !sneak => golem.markers[i].colour = Some(0),
        _ => {
            golem.markers.remove(i);
        }
    }
}

#[mod_api::horizon_part]
impl ItemPart for Bell {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let id = linked(event.stack)?;
        let entity = host.entity(id)?;
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let side = SIDES
            .into_iter()
            .find(|side| side.offset() == event.face)
            .unwrap_or_default();
        let sneak = game.is_sneaking();
        let mut found = golem(&mut *game.host, id);
        mark(&mut found, event.pos, side, sneak);
        keep(game.host, id, found);
        if let Some(at) = entity.position(&*game.host) {
            game.play_sound(ORB, at, 0.7, 1.0);
        }
        Some(InteractionResult::Success)
    }
}
