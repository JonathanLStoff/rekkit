use crate::plants::ID;
use mod_api::*;

const OUT: [&str; 11] = [
    "air_crystal_cluster",
    "earth_crystal_cluster",
    "entropy_crystal_cluster",
    "fire_crystal_cluster",
    "order_crystal_cluster",
    "water_crystal_cluster",
    "mixed_crystal_cluster",
    "strange_crystals",
    "magic_mirror",
    "essentia_mirror",
    "vis_relay",
];
const AGAINST: [&str; 5] = [
    "lamp_of_growth",
    "lamp_of_fertility",
    "flux_scrubber",
    "arcane_bellows",
    "arcane_ear",
];
const LOOK: [&str; 1] = ["arcane_bore"];
const BANNERS: [&str; 17] = [
    "white_thaumic_banner",
    "orange_thaumic_banner",
    "magenta_thaumic_banner",
    "light_blue_thaumic_banner",
    "yellow_thaumic_banner",
    "lime_thaumic_banner",
    "pink_thaumic_banner",
    "gray_thaumic_banner",
    "light_gray_thaumic_banner",
    "cyan_thaumic_banner",
    "purple_thaumic_banner",
    "blue_thaumic_banner",
    "brown_thaumic_banner",
    "green_thaumic_banner",
    "red_thaumic_banner",
    "black_thaumic_banner",
    "crimson_cult_banner",
];
const STEEP: f32 = 45.0;

#[derive(Clone, Copy)]
enum Way {
    Out,
    Against,
    Look,
    Banner,
}

struct Placed(Way);

pub fn register(r: &mut dyn Registrar) {
    let groups = [
        (&OUT[..], Way::Out),
        (&AGAINST[..], Way::Against),
        (&LOOK[..], Way::Look),
        (&BANNERS[..], Way::Banner),
    ];
    for (names, way) in groups {
        for name in names {
            let block = r.block_key(&format!("{ID}:{name}"));
            r.block_part(block, Placed(way));
        }
    }
}

fn name(side: Direction) -> &'static str {
    match side {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

fn level_look(yaw: f32) -> &'static str {
    match (yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
        0 => "south",
        1 => "west",
        2 => "north",
        _ => "east",
    }
}

fn look(yaw: f32, pitch: f32) -> &'static str {
    if pitch > STEEP {
        "down"
    } else if pitch < -STEEP {
        "up"
    } else {
        level_look(yaw)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Placed {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let now = &event.context;
        let flat = matches!(now.face, Direction::Up | Direction::Down);
        let facing = match self.0 {
            Way::Out => name(now.face),
            Way::Against => name(now.face.opposite()),
            Way::Look => look(now.yaw, now.pitch),
            Way::Banner if flat => {
                let turn = ((now.yaw + 180.0) * 16.0 / 360.0 + 0.5).floor() as i32 & 15;
                return Some(event.state.with(&states, "rotation", &turn.to_string()).ok());
            }
            Way::Banner => {
                let hung = event.state.with(&states, "wall", "true").ok()?;
                let side = name(now.face.opposite());
                return Some(hung.with(&states, "facing", side).ok());
            }
        };
        Some(event.state.with(&states, "facing", facing).ok())
    }
}
