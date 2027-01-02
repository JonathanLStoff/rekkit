use mod_api::*;

const PANES: [&str; 17] = [
    "tconstruct:glass_pane_connected",
    "tconstruct:black_stained_clear_glass_pane",
    "tconstruct:blue_stained_clear_glass_pane",
    "tconstruct:brown_stained_clear_glass_pane",
    "tconstruct:cyan_stained_clear_glass_pane",
    "tconstruct:gray_stained_clear_glass_pane",
    "tconstruct:green_stained_clear_glass_pane",
    "tconstruct:light_blue_stained_clear_glass_pane",
    "tconstruct:light_gray_stained_clear_glass_pane",
    "tconstruct:lime_stained_clear_glass_pane",
    "tconstruct:magenta_stained_clear_glass_pane",
    "tconstruct:orange_stained_clear_glass_pane",
    "tconstruct:pink_stained_clear_glass_pane",
    "tconstruct:purple_stained_clear_glass_pane",
    "tconstruct:red_stained_clear_glass_pane",
    "tconstruct:white_stained_clear_glass_pane",
    "tconstruct:yellow_stained_clear_glass_pane",
];

const VANILLA_JOINS: [&str; 2] = ["minecraft:glass_pane", "minecraft:iron_bars"];

const ARMS: [(&str, [i32; 3], BlockFace); 4] = [
    ("north", [0, 0, -1], BlockFace::South),
    ("east", [1, 0, 0], BlockFace::West),
    ("south", [0, 0, 1], BlockFace::North),
    ("west", [-1, 0, 0], BlockFace::East),
];

#[derive(Clone, Copy)]
struct Pane;

fn joined<L: LevelHost + ?Sized>(
    level: &L,
    pos: [i32; 3],
    arm: (&str, [i32; 3], BlockFace),
) -> bool {
    let (_, [dx, dy, dz], face) = arm;
    let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
    let states = level.block_states();
    let name = level
        .block_state(at)
        .and_then(|state| BlockMetadata::name(&states, state.block()).ok());
    if name.is_some_and(|name| PANES.contains(&name) || VANILLA_JOINS.contains(&name)) {
        return true;
    }
    level.face_sturdy(at, face, SupportType::Full) == Some(true)
}

fn arms<L: LevelHost + ?Sized>(level: &L, pos: [i32; 3]) -> [(&'static str, bool); 4] {
    ARMS.map(|arm| (arm.0, joined(level, pos, arm)))
}

fn flag(on: bool) -> &'static str {
    if on { "true" } else { "false" }
}

#[mod_api::horizon_part]
impl BlockPart for Pane {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let pos = event.context.pos;
        let mut state = event.state;
        for (property, on) in arms(level, [pos.x, pos.y, pos.z]) {
            state = state.with(&states, property, flag(on)).ok()?;
        }
        Some(Some(state))
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let BlockPos { x, y, z } = event.pos;
        let pos = [x, y, z];
        for (property, on) in arms(&*level, pos) {
            level.set_block_property(pos, property, flag(on), 2);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for name in PANES {
        let block = r.block_key(name);
        r.block_part(block, Pane);
    }
}
