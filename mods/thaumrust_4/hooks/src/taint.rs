use crate::flux::{GOO, TOP, is_air, place, roll};
use mod_api::*;

pub const CRUST: &str = "thaumrust_4:crusted_taint";
pub const SOIL: &str = "thaumrust_4:tainted_soil";
pub const FIBRES: &str = "thaumrust_4:fibrous_taint";
pub const GRASS: &str = "thaumrust_4:tainted_grass";
pub const PLANT: &str = "thaumrust_4:tainted_plant";
pub const STALK: &str = "thaumrust_4:spore_stalk";
const FAMILY: [&str; 6] = [CRUST, SOIL, FIBRES, GRASS, PLANT, STALK];
const EARTH: [&str; 2] = ["minecraft:dirt", "minecraft:grass_block"];
const SIX: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

fn id(level: &mut dyn LevelWriteHost, pos: [i32; 3]) -> String {
    level
        .block_state(pos)
        .and_then(|state| level.state_block(state))
        .unwrap_or_default()
        .to_owned()
}

fn put(level: &mut dyn LevelWriteHost, pos: [i32; 3], block: &str) {
    let Some(state) = level.block_state_id(block) else {
        return;
    };
    level.set_block(
        pos,
        state,
        BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
    );
}

pub fn spread_at(level: &mut dyn LevelWriteHost, pos: [i32; 3]) {
    let at = [
        pos[0] + roll(level, 3) - 1,
        pos[1] + roll(level, 5) - 3,
        pos[2] + roll(level, 3) - 1,
    ];
    let here = id(level, at);
    if EARTH.contains(&here.as_str()) {
        put(level, at, SOIL);
    } else if is_air(level, at) && !is_air(level, [at[0], at[1] - 1, at[2]]) {
        put(level, at, FIBRES);
    }
}

struct Taint {
    spread: bool,
    goo: bool,
    effect: EffectKey,
}

#[mod_api::horizon_part]
impl BlockPart for Taint {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        if !self.spread {
            return Flow::Continue;
        }
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        spread_at(level, pos);
        if self.goo
            && SIX.iter().all(|d| {
                let at = [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]];
                FAMILY.contains(&id(level, at).as_str())
            })
        {
            place(level, pos, GOO, TOP);
        }
        Flow::Continue
    }

    fn entity_inside(&self, _: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        event.apply(InsideEffect::Extinguish);
        event.run_after(
            InsideEffect::Extinguish,
            EntityWrite::AddEffect {
                effect: self.effect,
                duration: 40,
                amplifier: 0,
            },
        );
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let poison = registrar.effect_key("minecraft:poison");
    for (block, spread, goo) in [
        (CRUST, true, true),
        (SOIL, true, false),
        (FIBRES, false, false),
        (GRASS, false, false),
        (PLANT, false, false),
        (STALK, false, false),
    ] {
        let key = registrar.block_key(block);
        registrar.block_part(
            key,
            Taint {
                spread,
                goo,
                effect: poison,
            },
        );
    }
}
