use mod_api::*;
use rekkit_hooks::Game;

const WOOD_RAIL: &str = "tconstruct:wood_rail";
const CART: &str = "minecraft:minecart";
const SPEED_CAP: f64 = 0.3;

pub(crate) fn entity_tick(host: &mut dyn ServerHost, entity: u32) {
    let Some(handle) = host.entity(entity) else {
        return;
    };
    let Some([x, y, z]) = handle.position(&*host) else {
        return;
    };
    if !handle
        .kind(&*host)
        .is_some_and(|kind| kind.id(&*host) == CART)
    {
        return;
    }
    let feet = [x.floor() as i32, y.floor() as i32, z.floor() as i32];
    let Some(game) = Game::new(host) else {
        return;
    };
    if game.native_block(feet) != WOOD_RAIL {
        return;
    }
    let Some([vx, vy, vz]) = handle.velocity(&*game.host) else {
        return;
    };
    let speed = (vx * vx + vz * vz).sqrt();
    if speed <= SPEED_CAP {
        return;
    }
    let scale = SPEED_CAP / speed;
    handle.set_velocity(game.host, [vx * scale, vy, vz * scale]);
}
