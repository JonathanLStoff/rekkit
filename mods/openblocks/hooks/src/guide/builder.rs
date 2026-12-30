//! The builder guide puts the player's block into its shape (`TileEntityBuilderGuide`).

use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use mod_api::*;
use ox::guide::block_model::Orientation;
use ox::guide::builder::{self, Build, SPARKS, line, spark};
use rekkit_hooks::game::Game;

use super::block_entity::{BUILDER, read, read_state};
use crate::world::acts;

/// The portal's sparks and a block's crumbs.
static TRAIL: OnceLock<[ParticleKey; 2]> = OnceLock::new();

/// How many cells one click tries. The original goes on to the last one with an item that fits
/// nowhere, a torch in the air, which in a large shape holds the game up.
const TRIES: usize = 256;
/// From how far the stand-in reaches for a cell. The original asks for no distance.
const ARM: f64 = 3.0;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let keys = ["minecraft:portal", "minecraft:block"].map(|name| r.particle_key(name));
    let _ = TRAIL.set(keys);
}

/// A click that waits for the end of its tick: the engine lets nobody use an item while the game
/// still handles a click.
struct Waiting {
    dimension: String,
    player: u128,
    pos: [i32; 3],
    /// Where the guide was clicked, from its low corner, and on which side.
    point: [f64; 3],
    face: [i32; 3],
    item: ItemKey,
}

static WAITING: Mutex<Vec<Waiting>> = Mutex::new(Vec::new());

fn waiting() -> MutexGuard<'static, Vec<Waiting>> {
    WAITING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Nothing carries over into the next world.
pub fn server_stopped() {
    waiting().clear();
}

/// A click with a block on a builder guide that has power.
pub fn build(
    host: &mut dyn ServerHost,
    level: LevelRef,
    click: &BlockClick<'_>,
    stands: Orientation,
) -> Option<()> {
    let pos = click.pos;
    let item = click.stack?.item();
    let mut game = Game::at(host, level).with_player(click.player, None);
    let above = [pos[0], pos[1] + 1, pos[2]];
    let obsidian = game.native_block(above) == "minecraft:obsidian";
    match builder::build(true, game.is_creative(), obsidian)? {
        Build::Fill => fill(&mut game, pos, stands, item)?,
        Build::One => waiting().push(Waiting {
            dimension: level.dimension().id(&*game.host)?.to_string(),
            player: click.player,
            pos,
            point: std::array::from_fn(|i| click.hit.point[i] - f64::from(pos[i])),
            face: click.hit.face,
            item,
        }),
    }
    Some(())
}

pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    if waiting().is_empty() {
        return;
    }
    let Some(dimension) = level.dimension().id(host).map(|id| id.to_string()) else {
        return;
    };
    let now: Vec<_> = waiting()
        .extract_if(.., |click| click.dimension == dimension)
        .collect();
    for click in now {
        let mut game = Game::at(host, level).with_player(click.player, None);
        place_next(&mut game, &click);
    }
}

fn cells(game: &mut Game, pos: [i32; 3], stands: Orientation) -> Option<Vec<[i32; 3]>> {
    let guide = game.native_with_mod_block_entity(pos, |entity| read(&entity.nbt))?;
    let cells = guide.cells(stands, true);
    let in_world = |cell: &[i32; 3]| std::array::from_fn(|i| pos[i] + cell[i]);
    Some(cells.iter().map(in_world).collect())
}

/// Every cell becomes the block, whatever was there.
fn fill(game: &mut Game, pos: [i32; 3], stands: Orientation, item: ItemKey) -> Option<()> {
    let block = game.host.item_block(item)?;
    let state = BlockState::of(&game.host.block_states(), block, &[]).ok()?;
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    for cell in cells(game, pos, stands)? {
        if game.is_loaded(cell) {
            let _ = game.level.set_block(game.host, cell, state, flags);
        }
    }
    Some(())
}

/// The first empty cell that takes the player's block gets it.
fn place_next(game: &mut Game, click: &Waiting) -> Option<()> {
    let state = game.level.block_state(&*game.host, click.pos)?;
    let (stands, active) = read_state(&game.host.block_states(), state);
    // Since the click it may have been broken or lost its power.
    if !active || game.native_block(click.pos) != BUILDER {
        return None;
    }
    let free: Vec<_> = cells(game, click.pos, stands)?
        .into_iter()
        .filter(|cell| is_free(game, *cell))
        .take(TRIES)
        .collect();
    let cell = free
        .into_iter()
        .find(|cell| place(game, click, *cell) == Some(true))?;
    trail(game, click.pos, cell);
    Some(())
}

fn is_free(game: &Game, cell: [i32; 3]) -> bool {
    let air = |state| game.host.block_states().is_air(state) == Some(true);
    game.is_loaded(cell) && game.level.block_state(&*game.host, cell).is_some_and(air)
}

/// The player's block placed in `cell` as if they had clicked there as they clicked the guide;
/// whether it stands. The engine lets no mod use an item for a real player, so a stand-in with the
/// player's stack and look does it.
fn place(game: &mut Game, click: &Waiting, cell: [i32; 3]) -> Option<bool> {
    let player = game.host.player(click.player)?;
    if player.level(&*game.host)? != game.level {
        return None;
    }
    let living = game.host.living(player.entity())?;
    // The player may have changed hands since the click.
    let stack = living.hand_item(&*game.host, Hand::Main)?;
    if stack.item() != click.item {
        return None;
    }
    let point: [f64; 3] = std::array::from_fn(|i| click.point[i] + f64::from(cell[i]));
    let look = game.look()?;
    let (sin, cos) = f64::from(look[0]).to_radians().sin_cos();
    let (down, flat) = f64::from(look[1]).to_radians().sin_cos();
    let way = [-sin * flat, -down, cos * flat];
    let eye = std::array::from_fn(|i| point[i] - ARM * way[i]);
    let action = PlayerAction::UseOn {
        hand: Hand::Main,
        pos: cell,
        hit: BlockHit::new(point, click.face, false),
    };
    let done = acts::as_player(game, action, stack, eye, look)?;
    let placed = !is_free(game, cell);
    if !game.is_creative() {
        let _ = living.set_hand_item(game.host, Hand::Main, done.held);
        for stack in done.other {
            let _ = game.level.pop_resource(game.host, click.pos, stack);
        }
    }
    Some(placed)
}

/// Sparks and crumbs of the placed block along the line from the guide.
fn trail(game: &mut Game, from: [i32; 3], to: [i32; 3]) {
    let Some([portal, crumbs]) = TRAIL.get() else {
        return;
    };
    let level = game.level;
    let placed = level.block_state(&*game.host, to);
    let places = level.with_random(game.host, |random| {
        let mut places = Vec::new();
        for cell in line(from, to) {
            for _ in 0..SPARKS {
                places.push(spark(cell, [(); 3].map(|()| random.next_double())));
            }
        }
        places
    });
    for (kind, state) in [(portal, None), (crumbs, placed)] {
        let options = ParticleOptions::simple(*kind);
        let places = places.as_deref().unwrap_or_default();
        level.send_particles_at(game.host, &options, state, places, [0.0; 3], 0.0, 1);
    }
}
