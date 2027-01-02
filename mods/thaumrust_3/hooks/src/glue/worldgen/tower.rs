use std::sync::Mutex;

use mod_api::*;

use super::villager;
use super::waiting::{self, Waiting};

type Pos = [i32; 3];

const GLOWSTONE: Pos = [3, 5, 3];
const STAIR: Pos = [3, 0, 0];
const WIZARD: Pos = [7, 1, 1];

const WALL: Pos = [1, 1, 3];

const SIZE: i32 = 6;

const COLUMNS: [i32; 2] = [5, 12];

const REACH: i32 = 11;

static PLACED: Mutex<Waiting> = Mutex::new(Waiting::new());

static UNFINISHED: AttachmentType<Vec<Pos>> = AttachmentType {
    namespace: "thaumrust_3",
    name: "unfinished_towers",
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: |towers| {
            let numbers = towers.iter().flatten().copied().collect();
            Ok([("towers".into(), Tag::IntArray(numbers))].into())
        },
        decode: |saved| match saved.get(&"towers".into()) {
            Some(Tag::IntArray(numbers)) => Ok(numbers.as_chunks().0.to_vec()),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: false,
};

pub fn register(r: &mut dyn Registrar) {
    r.register_feature_type("wizard_tower_site", Vec::new(), TowerSite);
}

struct TowerSite;

impl FeatureType for TowerSite {
    fn place(&self, world: &mut dyn FeatureContext, origin: Pos) -> Result<bool, FeatureError> {
        match world.dimension().map(str::to_string) {
            Some(dimension) => waiting::lock(&PLACED).push(&dimension, origin),
            None => log::warn!("the wizard tower at {origin:?} is in no known dimension"),
        }
        Ok(true)
    }
}

pub fn level_opened(dimension: &str) {
    waiting::lock(&PLACED).level_opened(dimension);
}

pub fn stopped() {
    *waiting::lock(&PLACED) = Waiting::new();
}

pub fn tick(host: &mut dyn ServerHost) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let ready = waiting::ready(host, &PLACED, &UNFINISHED, |host, level, corner| {
        surroundings(corner).all(|at| level.is_loaded(host, at))
    });
    for corner in ready {
        finish(host, level, corner);
    }
}

fn surroundings([x, y, z]: Pos) -> impl Iterator<Item = Pos> {
    let steps = [-REACH, 0, REACH];
    steps
        .into_iter()
        .flat_map(move |dx| steps.map(move |dz| [x + dx, y, z + dz]))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    None,
    Clockwise,
    Half,
    Counterclockwise,
}

impl Turn {
    const ALL: [Turn; 4] = [
        Turn::None,
        Turn::Clockwise,
        Turn::Half,
        Turn::Counterclockwise,
    ];

    fn place(self, corner: Pos, [x, y, z]: Pos) -> Pos {
        let [x, z] = match self {
            Turn::None => [x, z],
            Turn::Clockwise => [-z, x],
            Turn::Half => [-x, -z],
            Turn::Counterclockwise => [z, -x],
        };
        [corner[0] + x, corner[1] + y, corner[2] + z]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stone {
    block: &'static str,
    stairs: &'static str,
}

const COBBLESTONE: Stone = Stone {
    block: "minecraft:cobblestone",
    stairs: "minecraft:cobblestone_stairs",
};
const SANDSTONE: Stone = Stone {
    block: "minecraft:sandstone",
    stairs: "minecraft:sandstone_stairs",
};

impl Stone {
    fn of_wall(id: Option<&str>) -> Self {
        if id == Some(SANDSTONE.block) {
            SANDSTONE
        } else {
            COBBLESTONE
        }
    }
}

fn is_open(id: &str) -> bool {
    is_air(id) || matches!(id, "minecraft:water" | "minecraft:lava")
}

fn is_air(id: &str) -> bool {
    matches!(
        id,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}

fn clear_from(local_z: i32) -> i32 {
    if local_z < SIZE { 13 } else { 12 }
}

fn piece_brings_wizard(corner: Pos, turn: Turn) -> bool {
    let wizard = turn.place(corner, WIZARD);
    let far = turn.place(corner, [SIZE - 1, 0, SIZE - 1]);
    [0, 2].into_iter().all(|axis| {
        let (low, high) = (
            corner[axis].min(far[axis]) >> 4,
            corner[axis].max(far[axis]) >> 4,
        );
        (low..=high).contains(&(wizard[axis] >> 4))
    })
}

fn finish(host: &mut dyn ServerHost, level: LevelRef, corner: Pos) {
    let id = |host: &dyn ServerHost, at: Pos| level.block(host, at).map(|block| block.id(host));
    let turn = Turn::ALL.into_iter().find(|turn| {
        id(host, turn.place(corner, GLOWSTONE)).is_some_and(|id| *id == *"minecraft:glowstone")
    });
    let Some(turn) = turn else {
        log::debug!("no wizard tower stands at {corner:?}: it stays as it is");
        return;
    };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;

    let stone = Stone::of_wall(id(host, turn.place(corner, WALL)).as_deref());

    let stair = turn.place(corner, STAIR);
    let below = [stair[0], stair[1] - 1, stair[2]];
    if id(host, below).is_some_and(|id| is_air(&id))
        && id(host, stair).is_some_and(|id| *id == *stone.stairs)
    {
        level.remove_block(host, stair, false);
    }

    let foundation = host.block_state_id(stone.block);
    for local_z in 0..COLUMNS[1] {
        for local_x in 0..COLUMNS[0] {
            let mut at = turn.place(corner, [local_x, clear_from(local_z), local_z]);

            while id(host, at).is_some_and(|id| !is_air(&id)) && level.remove_block(host, at, false)
            {
                at[1] += 1;
            }
            let Some(foundation) = foundation else {
                continue;
            };
            let mut at = turn.place(corner, [local_x, -1, local_z]);

            while id(host, at).is_some_and(|id| is_open(&id)) {
                if let Err(error) = level.set_block(host, at, foundation, flags) {
                    log::error!("the tower's foundation at {at:?} was not placed: {error:?}");
                    break;
                }
                at[1] -= 1;
            }
        }
    }

    if !piece_brings_wizard(corner, turn) {
        let [x, y, z] = turn.place(corner, WIZARD).map(f64::from);
        let at = [x + 0.5, y, z + 0.5];

        if !wizard_near(host, level, at) && villager::spawn_wizard(host, level, at).is_none() {
            log::error!("the wizard tower at {corner:?} got no wizard");
        }
    }
}

fn wizard_near(host: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> bool {
    let near = level.entities_in(host, at.map(|c| c - 4.0), at.map(|c| c + 4.0));
    near.unwrap_or_default().into_iter().any(|entity| {
        host.merchant(entity)
            .and_then(|merchant| merchant.profession(host))
            .is_some_and(|profession| profession == villager::WIZARD)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::serde_json::Value;

    fn json(text: &str) -> Value {
        ::serde_json::from_str(text).unwrap()
    }

    macro_rules! worldgen {
        ($path:literal) => {
            json(include_str!(concat!(
                "../../../../content/data/thaumrust_3/worldgen/",
                $path
            )))
        };
    }

    fn pool() -> Value {
        worldgen!("template_pool/village_houses.json")
    }

    fn desert_pool() -> Value {
        worldgen!("template_pool/village_houses_desert.json")
    }

    #[test]
    fn the_tower_joins_the_houses_of_every_village_at_weight_1() {
        let villages = ["plains", "savanna", "snowy", "taiga"];
        let houses = villages.map(|kind| format!("minecraft:village/{kind}/houses"));
        assert_eq!(pool()["horizon:add_to"], ::serde_json::json!(houses));
        assert_eq!(
            desert_pool()["horizon:add_to"],
            ::serde_json::json!(["minecraft:village/desert/houses"])
        );
        for pool in [pool(), desert_pool()] {
            let elements = pool["elements"].as_array().unwrap();
            assert_eq!(elements.len(), 1);
            assert_eq!(elements[0]["weight"], 1);
        }
    }

    #[test]
    fn the_deserts_tower_is_the_others_in_sandstone() {
        let list = |pool: Value| {
            pool["elements"][0]["element"]["delegate"]["elements"][0]["processors"].clone()
        };
        assert_eq!(list(pool()), "thaumrust_3:wizard_tower");
        assert_eq!(list(desert_pool()), "thaumrust_3:wizard_tower_desert");
        let mut desert = worldgen!("processor_list/wizard_tower_desert.json");
        let processors = desert["processors"].as_array_mut().unwrap();

        let swap = processors.pop().unwrap();
        assert_eq!(swap["processor_type"], "lithostitched:block_swap");
        let expected = ::serde_json::json!({
            (COBBLESTONE.block): SANDSTONE.block,
            (COBBLESTONE.stairs): SANDSTONE.stairs,
            "minecraft:oak_planks": "minecraft:cut_sandstone",
            "minecraft:chiseled_stone_bricks": "minecraft:chiseled_sandstone",
        });
        assert_eq!(swap["blocks"], expected);
        assert_eq!(desert, worldgen!("processor_list/wizard_tower.json"));
    }

    #[test]
    fn the_towers_own_pools_hold_the_villages_tower() {
        let own = [
            worldgen!("template_pool/wizard_tower.json"),
            worldgen!("template_pool/wizard_tower_desert.json"),
        ];
        for (own, village) in own.into_iter().zip([pool(), desert_pool()]) {
            assert_eq!(own["elements"].as_array().unwrap().len(), 1);
            let element = &village["elements"][0]["element"]["delegate"];
            assert_eq!(own["elements"][0]["element"], *element);
        }
    }

    #[test]
    fn the_wall_tells_the_stone() {
        assert_eq!(Stone::of_wall(Some("minecraft:sandstone")), SANDSTONE);
        assert_eq!(Stone::of_wall(Some("minecraft:cobblestone")), COBBLESTONE);
        assert_eq!(Stone::of_wall(None), COBBLESTONE);
    }

    #[test]
    fn the_chest_holds_4_to_8_stacks() {
        let table = json(include_str!(
            "../../../../content/data/thaumrust_3/loot_table/chests/wizard_tower.json"
        ));
        let expected = ::serde_json::json!({"type": "minecraft:uniform", "min": 4, "max": 8});
        assert_eq!(table["pools"][0]["rolls"], expected);
    }

    #[test]
    fn a_village_has_at_most_one_tower() {
        for pool in [pool(), desert_pool()] {
            let element = &pool["elements"][0]["element"];
            assert_eq!(element["element_type"], "lithostitched:limited");
            assert_eq!(element["limit"], 1);

            let parts = &element["delegate"]["elements"];
            assert_eq!(parts[0]["location"], "thaumrust_3:wizard_tower");
            assert_eq!(parts[1]["feature"], "thaumrust_3:wizard_tower_site");
            assert_eq!(element["delegate"]["projection"], "rigid");
        }
    }

    #[test]
    fn the_site_is_our_feature_at_the_piece_itself() {
        let feature = json(include_str!(
            "../../../../content/data/thaumrust_3/worldgen/feature/wizard_tower_site.json"
        ));
        assert_eq!(feature["type"], "thaumrust_3:wizard_tower_site");
        let placed = json(include_str!(
            "../../../../content/data/thaumrust_3/worldgen/placed_feature/wizard_tower_site.json"
        ));
        assert_eq!(placed["feature"], "thaumrust_3:wizard_tower_site");
        assert_eq!(placed["placement"], ::serde_json::json!([]));
    }

    #[test]
    fn the_glowstone_tells_the_turns_apart() {
        let places = Turn::ALL.map(|turn| turn.place([100, 64, -20], GLOWSTONE));
        assert_eq!(
            places,
            [[103, 69, -17], [97, 69, -17], [97, 69, -23], [103, 69, -23]]
        );
    }

    #[test]
    fn everything_lies_in_the_chunks_waited_for() {
        for turn in Turn::ALL {
            for x in 0..16 {
                let corner = [x, 64, 15 - x];
                let chunks: Vec<[i32; 2]> = surroundings(corner)
                    .map(|[x, _, z]| [x >> 4, z >> 4])
                    .collect();
                for local in [[0, 0, 0], [4, 0, 0], [0, 0, 11], [4, 0, 11], WIZARD] {
                    let [x, _, z] = turn.place(corner, local);
                    assert!(chunks.contains(&[x >> 4, z >> 4]), "{turn:?} {corner:?}");
                }
            }
        }
    }

    #[test]
    fn the_wizard_is_only_missing_beyond_the_pieces_chunks() {
        for (x, brought) in [(8, true), (9, false), (10, false), (11, true)] {
            assert_eq!(piece_brings_wizard([x, 64, 0], Turn::None), brought, "{x}");
        }

        for (x, brought) in [(7, true), (6, false), (5, false), (4, true)] {
            assert_eq!(piece_brings_wizard([x, 64, 8], Turn::Half), brought, "{x}");
        }
    }

    #[test]
    fn the_unfinished_towers_are_saved() {
        let [a, b] = [[1, 2, 3], [4, 5, 6]];
        let codec = UNFINISHED.codec.as_ref().unwrap();
        let saved = (codec.encode)(&vec![a, b]).unwrap();
        assert_eq!((codec.decode)(&saved).unwrap(), [a, b]);
    }

    #[test]
    fn the_foundation_goes_through_air_and_fluids_only() {
        assert!(is_open("minecraft:air") && is_open("minecraft:water"));
        assert!(!is_open("minecraft:short_grass") && !is_open("minecraft:stone"));
        assert!(!is_air("minecraft:water"));

        assert_eq!([0, 5, 6, 11].map(clear_from), [13, 13, 12, 12]);
    }
}
