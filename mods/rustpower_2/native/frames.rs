// The frame motor: on a redstone pulse, with 60 V or more, the frame in front of it and what
// sticks to it moves one block, a quarter turn clockwise of the motor's front (up or down for
// a motor facing them: east). The domain's solver picks the blocks.

use super::power::{conductor, exchange, put_conductor};
use super::rp2;
use super::world::{facing, is_air, offset, powered};
use rp2::Direction;
use rp2::core::spatial::WorldCoord;
use rp2::machine::frame::{DEFAULT_FRAME_LINK_SIZE, FrameLink, FrameSolver, FrameWorld};

type Game<'a> = super::super::Game<'a>;
type Entity = super::super::ModBlockEntity;

fn is_frame(block: &str) -> bool {
    matches!(
        block,
        "rustpower_2:frame" | "rustpower_2:frame_tube" | "rustpower_2:frame_redstone_tube"
    )
}

/// The solver's view. It counts heights from 0, so `y` is shifted by the world's floor.
struct View<'a, 'b> {
    game: &'a Game<'b>,
    floor: i32,
}

impl View<'_, '_> {
    fn pos(&self, wc: WorldCoord) -> [i32; 3] {
        [wc.x, wc.y + self.floor, wc.z]
    }
}

impl FrameWorld for View<'_, '_> {
    fn height(&self) -> i32 {
        self.game.native_world_height().1
    }
    fn block_id(&self, wc: WorldCoord) -> u32 {
        u32::from(!is_air(&self.game.native_block(self.pos(wc))))
    }
    fn is_loaded(&self, wc: WorldCoord) -> bool {
        let p = self.pos(wc);
        self.game.world.loaded(p[0], p[2])
    }
    fn hardness(&self, wc: WorldCoord) -> f32 {
        match self.game.native_block(self.pos(wc)).as_str() {
            "minecraft:bedrock"
            | "minecraft:barrier"
            | "minecraft:end_portal"
            | "minecraft:end_portal_frame"
            | "minecraft:command_block"
            | "minecraft:nether_portal" => -1.0,
            _ => 1.0,
        }
    }
    fn can_replace(&self, wc: WorldCoord) -> bool {
        matches!(
            self.game.native_block(self.pos(wc)).as_str(),
            "minecraft:water" | "minecraft:lava" | "minecraft:short_grass" | "minecraft:tall_grass"
        )
    }
    fn frame_link(&self, wc: WorldCoord) -> Option<FrameLink> {
        is_frame(&self.game.native_block(self.pos(wc))).then(|| FrameLink {
            connect_out: 63,
            connect_in: 63,
            ..Default::default()
        })
    }
}

/// The frame solver's side numbers: down, up, north, south, west, east.
fn side(d: Direction) -> i32 {
    match d {
        Direction::Down => 0,
        Direction::Up => 1,
        Direction::North => 2,
        Direction::South => 3,
        Direction::West => 4,
        Direction::East => 5,
    }
}

fn travel(front: Direction) -> Direction {
    match front {
        Direction::North => Direction::East,
        Direction::East => Direction::South,
        Direction::South => Direction::West,
        Direction::West => Direction::North,
        Direction::Up | Direction::Down => Direction::East,
    }
}

/// Moves the frame in front of the motor one block; the number of blocks moved.
fn shift(game: &mut Game, motor: [i32; 3], front: Direction) -> Option<usize> {
    let floor = game.native_world_height().0;
    let first = offset(motor, front);
    if !is_frame(&game.native_block(first)) {
        return None;
    }
    let way = travel(front);
    let moving: Vec<[i32; 3]> = {
        let view = View { game, floor };
        let wc = |p: [i32; 3]| WorldCoord::new(p[0], p[1] - floor, p[2]);
        let mut solver = FrameSolver::new(&view, wc(first), wc(motor), side(way));
        if !solver.solve_limit(DEFAULT_FRAME_LINK_SIZE as i64) {
            return None;
        }
        let blocks: Vec<WorldCoord> = solver.frame_set().to_vec();
        if !solver.add_moved() {
            return None;
        }
        blocks.into_iter().map(|c| view.pos(c)).collect()
    };
    // Lift everything out, entities first so no container spills, then set it all down.
    let lifted: Vec<_> = moving
        .iter()
        .map(|&p| {
            let state = game.world.block(p[0], p[1], p[2]);
            (
                p,
                state,
                game.world.block_entities.remove(&(p[0], p[1], p[2])),
            )
        })
        .collect();
    let air = game.pack.assets.registry.default_state("minecraft:air")?;
    let dim = game.dim.id();
    // Clients only, shapes kept, no drops: the flags a piston moves blocks with.
    const FLAGS: i32 = 2 | 16 | 64;
    for &(p, ..) in &lifted {
        game.native_set_block(dim, p, air, FLAGS);
    }
    for (p, state, entity) in lifted {
        let to = offset(p, way);
        game.native_set_block(dim, to, state, FLAGS);
        if let Some(entity) = entity {
            game.world
                .block_entities
                .insert((to[0], to[1], to[2]), entity);
        }
    }
    for &p in &moving {
        game.native_update_signal_neighbors(dim, p);
        game.native_update_signal_neighbors(dim, offset(p, way));
    }
    Some(moving.len())
}

pub fn motor(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut own = conductor(entity, 4.0);
    exchange(game, pos, &mut own);
    let key = "was_powered".into();
    let was = matches!(entity.nbt.get(&key), Some(horizon_world::nbt::Tag::Byte(1)));
    let on = powered(game, pos);
    if on != was {
        entity
            .nbt
            .insert(key, horizon_world::nbt::Tag::Byte(i8::from(on)));
    }
    if on && !was && own.voltage >= 60.0 {
        let front = facing(game, pos);
        if let Some(n) = shift(game, pos, front) {
            // 100 + 10 per block moved, for each of the move's 16 ticks (spec 2.6).
            own.draw_power(16.0 * (100.0 + 10.0 * n as f64));
        }
    }
    put_conductor(entity, &own);
}
