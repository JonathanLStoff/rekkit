//! The solar helmet, the static boots and the nightvision goggles.

use super::armour::{Body, Piece, add_effect, remove_effect, wearer};
use super::kit;
use ic2::energy::electric_item;
use ic2::gear::worn;
use rekkit_hooks::Game;

/// `ItemArmorElectric`'s charge of a worn electric piece or pack; EU taken from the item.
fn charge_piece(piece: &mut Piece, eu: i32) {
    let Some(spec) = electric_item::spec(&piece.id) else {
        return;
    };
    let held = kit::charge_of(&piece.item);
    // Java `ElectricItem.charge(chest, n, Integer.MAX_VALUE, true, false)`: no tier limit.
    let took = electric_item::charge(spec, held, eu, i32::MAX, true);
    if took > 0 {
        kit::set_charge(&mut piece.item, held + took);
        piece.dirty = true;
    }
}

/// Day, as the solar generator counts it, and no rain.
fn is_sunny(game: &Game) -> bool {
    let day = (0..12_542).contains(&game.native_day_time().rem_euclid(24_000));
    day && game.native_weather().0 < 0.2
}

fn sees_sky(game: &Game, body: &Body) -> bool {
    let above = body.position.map(|c| c.floor() as i32);
    let above = [above[0], above[1] + 2, above[2]];
    game.level.can_see_sky(&*game.host, above).unwrap_or(false)
}

/// The nightvision goggles: 1 EU a tick, blindness under open sky, night vision under a roof.
pub(super) fn nightvision(game: &mut Game, body: &Body, head: &mut Piece) {
    let sees = sees_sky(game, body);
    let charge = kit::charge_of(&head.item);
    // The light under the open sky: full by day; the dark and the rain take it below what blinds.
    let light = if is_sunny(game) { 15 } else { 4 };
    let Some(sight) = worn::nightvision(charge, sees, light) else {
        return;
    };
    kit::set_charge(&mut head.item, charge - sight.eu);
    head.dirty = true;
    if let Some((potion, ticks)) = sight.add {
        add_effect(game, body, potion, ticks, 0);
    }
    if let Some(potion) = sight.remove {
        remove_effect(game, body, potion);
    }
}

/// The solar helmet: 1 EU a tick into the electric chest item, while the sun is up and the sky is open.
pub(super) fn solar(game: &mut Game, body: &Body, chest: &mut Option<Piece>) {
    let sun = is_sunny(game) && sees_sky(game, body);
    let electric = chest
        .as_ref()
        .is_some_and(|piece| electric_item::spec(&piece.id).is_some());
    if let Some(piece) = chest.as_mut() {
        charge_piece(piece, worn::solar_eu(electric, sun));
    }
}

/// The static boots: the electric chest item charges as the player walks (`worn::static_walk`).
pub(super) fn static_boots(game: &Game, body: &Body, chest: &mut Option<Piece>) {
    let not_walking = body.entity.is_passenger(&*game.host).unwrap_or(false) || body.in_water;
    let electric = chest
        .as_ref()
        .is_some_and(|piece| electric_item::spec(&piece.id).is_some());
    let eu = wearer(body.key, |w| {
        worn::static_walk(
            &mut w.walk,
            body.position[0],
            body.position[2],
            not_walking,
            electric,
        )
    });
    if let Some(piece) = chest.as_mut() {
        charge_piece(piece, eu);
    }
}
