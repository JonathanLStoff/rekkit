use crate::worldgen::{block_name, classify, plan_tree, props, wood_name};
use mod_api::*;
use std::sync::atomic::{AtomicU64, Ordering};
use tc::trees::{Cell, Dice, Pos, View};

static ROLLS: AtomicU64 = AtomicU64::new(1);

const SAPLINGS: [(&str, &str); 2] = [
    ("thaumrust_4:greatwood_sapling", "greatwood"),
    ("thaumrust_4:silverwood_sapling", "silverwood"),
];

struct Sapling(&'static str);

struct Mix(u64);

impl Dice for Mix {
    fn below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from((self.0 >> 33) % u64::from(bound)).unwrap_or(0)
    }
}

fn roll() -> Mix {
    let nth = ROLLS.fetch_add(1, Ordering::Relaxed);
    Mix(nth.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
}

struct LevelView<'a> {
    level: &'a dyn LevelHost,
    origin: Pos,
}

impl View for LevelView<'_> {
    fn cell(&self, offset: Pos) -> Cell {
        if offset == [0, 0, 0] {
            return Cell::Air;
        }
        let at = [
            self.origin[0] + offset[0],
            self.origin[1] + offset[1],
            self.origin[2] + offset[2],
        ];
        let Some(state) = self.level.block_state(at) else {
            return Cell::Outside;
        };
        if self.level.state_block(state) == Some("minecraft:air") {
            return Cell::Air;
        }
        self.level.state_block(state).map_or(Cell::Solid, classify)
    }
}

fn coords(pos: BlockPos) -> Pos {
    [pos.x, pos.y, pos.z]
}

fn grow(level: &mut dyn LevelWriteHost, pos: Pos, wood: &str) {
    let mut dice = roll();
    let Some(tree) = plan_tree(
        wood,
        &LevelView {
            level: &*level,
            origin: pos,
        },
        &mut dice,
    ) else {
        return;
    };
    for (offset, piece) in &tree {
        let at = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
        let Some(mut state) = level.block_state_id(block_name(wood, *piece)) else {
            continue;
        };
        for (key, value) in props(*piece) {
            state = level
                .state_with_property(state, key, value)
                .unwrap_or(state);
        }
        level.set_block(
            at,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}

#[mod_api::horizon_part]
impl BlockPart for Sapling {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        if roll().below(7) == 0 {
            grow(level, coords(event.pos), self.0);
        }
        Flow::Cancel
    }

    fn is_valid_bonemeal_target(
        &self,
        _: LevelSide,
        _: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        Some(true)
    }

    fn is_bonemeal_success(&self, _: &mut dyn LevelRandomHost, event: &mut IsBonemealSuccessEvent) {
        event.success = roll().below(100) < 45;
    }

    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent) {
        grow(level, coords(event.pos), self.0);
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    for (name, wood) in SAPLINGS {
        if let Some(wood) = wood_name(wood) {
            let block = registrar.block_key(name);
            registrar.block_part(block, Sapling(wood));
        }
    }
}
