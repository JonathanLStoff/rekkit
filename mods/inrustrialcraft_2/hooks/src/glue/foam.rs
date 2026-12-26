//! The CF sprayer (`ItemSprayer`) and construction foam: what it sprays, what the foam becomes.

use super::kit;
use ic2::energy::cable::Kind;
use mod_api::*;
use rekkit_hooks::Game;
use std::sync::Mutex;

type Pos = [i32; 3];

const SPRAYER: &str = "inrustrialcraft_2:cf_sprayer";
const PACK: &str = "inrustrialcraft_2:cf_backpack";
const FOAM: &str = "inrustrialcraft_2:construction_foam";
const WALL: &str = "inrustrialcraft_2:construction_foam_wall";
const FOAMED_CABLE: &str = "inrustrialcraft_2:foamed_cable";
const SCAFFOLD: &str = "inrustrialcraft_2:scaffold";
const AIR: &str = "minecraft:air";
/// The bare copper cable: the only cable the foam takes (`copperCableBlock`).
const COPPER: &str = "uninsulated_copper_cable";
/// `ItemSprayer#getSprayMass`: how many places one spray covers.
const MASS: usize = 13;
/// What a spray costs in damage, unless a pellet from the pack pays for it.
const SPRAY_COST: i32 = 100;
/// The sprayer sprays no further than this damage without a pellet (`itemstack.j() > 1501`).
const REFUSED_ABOVE: u32 = 1501;
/// `ItemArmorCFPack` max damage: its damage counts the pellets it has spent.
const PELLETS: u32 = 260;
/// The offsets of the six faces, in the order `directions` indexes them.
const STEPS: [Pos; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];

/// Foam blocks that may harden, by the random tick they had. Drained in `tick`, which has a server.
static CHECK: Mutex<Vec<(LevelDimension, Pos)>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(SPRAYER);
    r.item_part(item, Sprayer);
    for name in [FOAM, FOAMED_CABLE] {
        let block = r.block_key(name);
        r.block_part(block, Foam);
    }
}

/// Foam hardens (`BlockFoam`, and the foam round a cable: `TileEntityCable`): the random tick queues it, `tick` rolls the light.
pub fn tick(host: &mut dyn ServerHost) {
    let waiting = CHECK.lock().map(|mut check| std::mem::take(&mut *check));
    for (dimension, pos) in waiting.unwrap_or_default() {
        let Some(level) = host.level(dimension.key().id()) else {
            continue;
        };
        let mut game = Game::at(host, level);
        if !soft(&game, pos) {
            continue;
        }
        // The light the original reads: the brighter of block and sky light.
        let (block, sky) = game.native_light(pos);
        // The original looks every 500 ticks and a random tick comes every 4096 / 3: so 1000 * 1500 / 4096.
        let roll = kit::roll(&mut game, 366);
        if u32::from(block.max(sky)) * 6 >= roll {
            harden(&mut game, pos);
        }
    }
}

/// Loose foam, or a cable in foam that is still soft.
fn soft(game: &Game, pos: Pos) -> bool {
    match game.native_block(pos).as_str() {
        FOAM => true,
        FOAMED_CABLE => game.native_block_property(pos, "hard").as_deref() == Some("false"),
        _ => false,
    }
}

fn harden(game: &mut Game, pos: Pos) {
    if game.native_block(pos) == FOAMED_CABLE {
        game.native_set_block_property(pos, "hard", "true");
    } else {
        game.set_block(pos, WALL);
        game.native_set_block_property(pos, "color", "light_gray");
    }
}

struct Foam;

#[mod_api::horizon_part]
impl BlockPart for Foam {
    fn random_tick(&self, _: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        if let Ok(mut check) = CHECK.lock() {
            check.push((event.dimension, [x, y, z]));
        }
        Flow::Continue
    }

    /// `BlockFoam` and `BlockCable` with sand: soft foam hardens at once, and one sand is used.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        if game.item_id(held.item()) != "minecraft:sand" {
            return None;
        }
        let pos = event.click.pos;
        if !soft(&game, pos) || !game.consume_held() {
            return None;
        }
        harden(&mut game, pos);
        Some(InteractionResult::Success)
    }
}

struct Sprayer;

#[mod_api::horizon_part]
impl ItemPart for Sprayer {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let look = game.look()?;
        let pellet = take_pellet(&mut game);
        let damage = game.held().map_or(0, |held| held.damage);
        if !pellet && damage > REFUSED_ABOVE {
            return None;
        }
        let [x, y, z] = event.pos;
        let [dx, dy, dz] = event.face;
        let sprayed = if game.native_block(event.pos) == SCAFFOLD {
            // On scaffolds the foam goes every way.
            spray(&mut game, event.pos, [true; 6], is_scaffold)
        } else {
            let start = [x + dx, y + dy, z + dz];
            spray(&mut game, start, directions(look), takes_foam)
        };
        if !sprayed {
            return None;
        }
        if !pellet {
            game.damage_held(SPRAY_COST);
        }
        Some(InteractionResult::Success)
    }
}

/// `ItemArmorCFPack#getCFPellet`: the pack on the chest spends one pellet, if it has one left.
fn take_pellet(game: &mut Game) -> bool {
    let Some(living) = kit::player(game) else {
        return false;
    };
    let Some(pack) = living.equipment(&*game.host, EquipmentSlot::Chest) else {
        return false;
    };
    if game.item_id(pack.item()) != PACK {
        return false;
    }
    let mut stack = game.stack(&pack);
    if stack.damage + 1 >= PELLETS {
        return false;
    }
    stack.damage += 1;
    let Some(pack) = game.engine(&stack) else {
        return false;
    };
    if let Err(error) = living.set_equipment(game.host, EquipmentSlot::Chest, Some(pack)) {
        log::error!("the pack was not changed: {error:?}");
        return false;
    }
    true
}

/// `calculateDirectionsFromPlayer`: which of the six faces (down, up, north, south, west, east)
/// the player sprays at, from their yaw and pitch.
fn directions([yaw, pitch]: [f32; 2]) -> [bool; 6] {
    let yaw = yaw.rem_euclid(360.0);
    let mut sides = [true; 6];
    if (-65.0..=65.0).contains(&pitch) {
        sides[2] = !((300.0..=360.0).contains(&yaw) || (0.0..=60.0).contains(&yaw));
        sides[5] = !(30.0..=150.0).contains(&yaw);
        sides[3] = !(120.0..=240.0).contains(&yaw);
        sides[4] = !(210.0..=330.0).contains(&yaw);
    }
    if pitch <= -40.0 {
        sides[0] = false;
    }
    if pitch >= 40.0 {
        sides[1] = false;
    }
    sides
}

/// `sprayFoam`: from `start`, foam on up to `MASS` places that `takes` it, spreading through the
/// faces the player sprays at. Nothing changes unless `start` takes foam. A scaffold drops.
fn spray(
    game: &mut Game,
    start: Pos,
    directions: [bool; 6],
    takes: fn(&Game, Pos) -> bool,
) -> bool {
    if !takes(game, start) {
        return false;
    }
    let mut check = vec![start];
    let mut place = Vec::new();
    let mut mass = MASS;
    let mut next = 0;
    while next < check.len() && mass > 0 {
        let at = check[next];
        next += 1;
        if takes(game, at) {
            place.push(at);
            spread(game, at, directions, &mut check);
            mass -= 1;
        }
    }
    for at in place {
        let cable = Kind::from_id(&game.native_block(at)).filter(|kind| kind.name() == COPPER);
        if let Some(kind) = cable {
            game.set_block(at, FOAMED_CABLE);
            game.native_set_block_property(at, "cable", kind.name());
            game.native_set_block_property(at, "hard", "false");
            game.native_set_block_property(at, "color", "light_gray");
        } else {
            let scaffold = is_scaffold(game, at);
            game.set_block(at, FOAM);
            if scaffold {
                game.pop_resource(at, kit::made(SCAFFOLD, 1));
            }
        }
    }
    true
}

/// `addAdjacentSpacesOnList`: the faces it may spray at, taken in a random order, join the check.
fn spread(game: &mut Game, at: Pos, directions: [bool; 6], check: &mut Vec<Pos>) {
    for side in shuffled(game) {
        let next = step(at, side);
        if directions[side] && !check.contains(&next) {
            check.push(next);
        }
    }
}

/// `generateRngSpread`: sixteen random swaps of the six faces.
fn shuffled(game: &mut Game) -> [usize; 6] {
    let mut order = [0, 1, 2, 3, 4, 5];
    for _ in 0..16 {
        let first = kit::roll(game, 6) as usize;
        let second = kit::roll(game, 6) as usize;
        order.swap(first, second);
    }
    order
}

/// `canPlaceBlockAt` of the foam: air or foam already there, or the bare copper cable it foams.
/// Other replaceable blocks are not counted yet.
fn takes_foam(game: &Game, at: Pos) -> bool {
    let id = game.native_block(at);
    id == AIR || id == FOAM || Kind::from_id(&id).is_some_and(|kind| kind.name() == COPPER)
}

fn is_scaffold(game: &Game, at: Pos) -> bool {
    game.native_block(at) == SCAFFOLD
}

fn step([x, y, z]: Pos, side: usize) -> Pos {
    let [dx, dy, dz] = STEPS[side];
    [x + dx, y + dy, z + dz]
}
