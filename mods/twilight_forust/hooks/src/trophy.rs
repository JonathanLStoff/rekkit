use mod_api::*;

const NAME: &str = "twilight_forust:hydra_trophy";
const FLOOR_FACINGS: [&str; 4] = ["north", "east", "south", "west"];

pub struct Trophy;

#[mod_api::horizon_part]
impl BlockPart for Trophy {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let (face, facing) = match event.context.face {
            Direction::North => ("wall", "north"),
            Direction::South => ("wall", "south"),
            Direction::East => ("wall", "east"),
            Direction::West => ("wall", "west"),
            _ => {
                let quarter = (event.context.yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3;
                ("floor", FLOOR_FACINGS[quarter as usize])
            }
        };
        let state = event.state.with(&states, "face", face).ok()?;
        Some(state.with(&states, "facing", facing).ok())
    }
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(NAME);
    r.block_part(block, Trophy);
}
