// The frame motor: on a redstone pulse, with 60 V or more, the frame in front of it and what
// sticks to it moves one block, a quarter turn clockwise of the motor's front (up or down for
// a motor facing them: east). The domain's solver picks the blocks.

use super::power::{conductor, exchange, put_conductor};
use super::world::{facing, is_air, offset, powered};
use rp2;
use rp2::Direction;
use rp2::core::spatial::WorldCoord;
use rp2::machine::frame::{DEFAULT_FRAME_LINK_SIZE, FrameLink, FrameSolver, FrameWorld};

use crate::Entity;
use crate::Game;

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
        self.game.is_loaded(p)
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
    // Read everything, clear the old places, then set it all down with its saved data.
    let level = game.level;
    let lifted: Vec<_> = moving
        .iter()
        .map(|&p| {
            let state = level.block_state(&*game.host, p);
            let data = game
                .host
                .block_entity(level, p)
                .and_then(|e| e.data(&*game.host));
            (p, state, data)
        })
        .collect();
    let mut name = mod_api::Compound::default();
    name.insert("Name".into(), mod_api::Tag::String("minecraft:air".into()));
    let air = game.host.block_state_from_nbt(&name)?;
    for &(p, ..) in &lifted {
        // The entity goes first, so no container spills.
        level.remove_block_entity(game.host, p);
        let _ = level.set_block(game.host, p, air, mod_api::BlockUpdateFlags::CLIENTS);
    }
    for (p, state, data) in lifted {
        let to = offset(p, way);
        let Some(state) = state else {
            continue;
        };
        let _ = level.set_block(game.host, to, state, mod_api::BlockUpdateFlags::CLIENTS);
        if let (Some(data), Some(entity)) = (data, game.host.block_entity(level, to)) {
            let _ = entity.replace_data(game.host, data);
        }
    }
    for &p in &moving {
        game.native_update_signal_neighbors(p);
        game.native_update_signal_neighbors(offset(p, way));
    }
    Some(moving.len())
}

pub fn motor(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut own = conductor(&entity.nbt, 4.0);
    exchange(game, pos, &mut own);
    let key = "was_powered".into();
    let was = matches!(entity.nbt.get(&key), Some(mod_api::Tag::Byte(1)));
    let on = powered(game, pos);
    if on != was {
        entity.nbt.insert(key, mod_api::Tag::Byte(i8::from(on)));
    }
    if on && !was && own.voltage >= 60.0 {
        let front = facing(game, pos);
        if let Some(n) = shift(game, pos, front) {
            // 100 + 10 per block moved, for each of the move's 16 ticks (spec 2.6).
            own.draw_power(16.0 * (100.0 + 10.0 * n as f64));
        }
    }
    put_conductor(&mut entity.nbt, &own);
}
