use mod_api::*;
use rekkit_hooks::Game;

const NAME: &str = "twilight_forust:nagastone";
const BODY: &str = "twilight_forust:nagastone_body";
const SHAPE: &str = "shape";
const PIECE_MASK: u8 = 12;
const PLACE_SOUND: &str = "minecraft:block.stone.place";
const REPLACEABLE: [&str; 6] = [
    "minecraft:air",
    "minecraft:cave_air",
    "minecraft:water",
    "minecraft:short_grass",
    "minecraft:fern",
    "minecraft:snow",
];

pub struct Naga;

pub struct Body;

fn is_naga(level: &dyn LevelHost, pos: [i32; 3]) -> bool {
    level.block_state(pos).and_then(|s| level.state_block(s)) == Some(NAME)
}

fn neighbour(pos: [i32; 3], dir: usize) -> [i32; 3] {
    let o = [
        [0, 0, -1],
        [0, 0, 1],
        [-1, 0, 0],
        [1, 0, 0],
        [0, -1, 0],
        [0, 1, 0],
    ][dir];
    [pos[0] + o[0], pos[1] + o[1], pos[2] + o[2]]
}

fn links(level: &dyn LevelHost, pos: [i32; 3]) -> [bool; 6] {
    std::array::from_fn(|d| is_naga(level, neighbour(pos, d)))
}

fn first_link(linked: &[bool; 6], skip: &[usize]) -> Option<usize> {
    (0..6).find(|d| linked[*d] && !skip.contains(d))
}

fn head_meta(linked: &[bool; 6]) -> Option<u8> {
    let first = first_link(linked, &[])?;
    let second = first_link(linked, &[first]);
    if !(1..=3).contains(&first) || matches!(second, Some(0..=3)) {
        return None;
    }
    match first {
        1 => Some(0),
        2 => Some(3),
        3 => Some(2),
        _ => None,
    }
}

fn body_meta(linked: &[bool; 6]) -> Option<u8> {
    let first = first_link(linked, &[])?;
    let second = first_link(linked, &[first])?;
    if first_link(linked, &[first, second]).is_some() {
        return None;
    }
    Some(match (first.min(second), first.max(second)) {
        (2, 3) => 12,
        (0, 1) => 13,
        (4, 5) => 14,
        (h, 4) | (4, h) => 4 | h as u8,
        (h, 5) | (5, h) => 8 | h as u8,
        _ => 15,
    })
}

fn facing_from_yaw(yaw: f32) -> u8 {
    match ((yaw * 4.0 / 360.0 + 0.5).floor() as i32) & 3 {
        1 => 3,
        2 => 1,
        3 => 2,
        _ => 0,
    }
}

fn face_shape(face: [i32; 3]) -> u8 {
    if face[1] != 0 {
        14
    } else if face[0] != 0 {
        12
    } else {
        13
    }
}

impl Naga {
    fn with_shape(level: &dyn LevelHost, state: BlockState, shape: u8) -> Option<BlockState> {
        let value = shape.to_string();
        state.with(&level.block_states(), SHAPE, &value).ok()
    }
}

#[mod_api::horizon_part]
impl BlockPart for Naga {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = event.context.pos;
        let shape = head_meta(&links(level, [x, y, z]))
            .unwrap_or_else(|| facing_from_yaw(event.context.yaw));
        Some(Self::with_shape(level, event.state, shape))
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let Some(current) = level.block_state(pos) else {
            return;
        };
        let Some(old) = level
            .state_property(current, SHAPE)
            .and_then(|v| v.parse::<u8>().ok())
        else {
            return;
        };
        let linked = links(level, pos);
        let next = if old & PIECE_MASK == 0 {
            head_meta(&linked)
        } else {
            body_meta(&linked)
        };
        let Some(next) = next else {
            return;
        };
        if next == old {
            return;
        }
        let Some(state) = Self::with_shape(level, current, next) else {
            return;
        };
        let _ = level.set_block(
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}

#[mod_api::horizon_part]
impl ItemPart for Body {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let at: [i32; 3] = std::array::from_fn(|i| event.pos[i] + event.face[i]);
        if !REPLACEABLE.contains(&game.native_block(at).as_str()) {
            return None;
        }
        let linked: [bool; 6] =
            std::array::from_fn(|d| game.native_block(neighbour(at, d)) == NAME);
        let shape = body_meta(&linked).unwrap_or_else(|| face_shape(event.face));
        let value = shape.to_string();
        if !game.set_block_with(at, NAME, &[(SHAPE, value.as_str())]) {
            return None;
        }
        let centre = [
            f64::from(at[0]) + 0.5,
            f64::from(at[1]) + 0.5,
            f64::from(at[2]) + 0.5,
        ];
        game.play_sound(PLACE_SOUND, centre, 1.0, 0.8);
        if !game.is_creative() {
            game.consume_held();
        }
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(NAME);
    r.block_part(block, Naga);
    let item = r.item_key(BODY);
    r.item_part(item, Body);
}
