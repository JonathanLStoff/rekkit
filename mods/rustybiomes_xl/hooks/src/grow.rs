use crate::palette::{self, Kind};
use mod_api::*;
use std::sync::atomic::{AtomicU64, Ordering};
use xl::trees::{Autumn, Cell, Dice, Piece, Pos, View};

static ROLLS: AtomicU64 = AtomicU64::new(1);

const SAPLINGS: &[(&str, Kind)] = &[
    ("rustybiomes_xl:fir_sapling", Kind::Fir),
    ("rustybiomes_xl:redwood_sapling", Kind::Redwood),
    ("rustybiomes_xl:acacia_sapling", Kind::Acacia),
    (
        "rustybiomes_xl:brown_autumn_sapling",
        Kind::Autumn(Autumn::Brown),
    ),
    (
        "rustybiomes_xl:orange_autumn_sapling",
        Kind::Autumn(Autumn::Orange),
    ),
    (
        "rustybiomes_xl:purple_autumn_sapling",
        Kind::Autumn(Autumn::Purple),
    ),
    (
        "rustybiomes_xl:yellow_autumn_sapling",
        Kind::Autumn(Autumn::Yellow),
    ),
];

struct Sapling(Kind);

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
    cleared: &'a [Pos],
}

impl View for LevelView<'_> {
    fn cell(&self, at: Pos) -> Cell {
        if self.cleared.contains(&at) {
            return Cell::Air;
        }
        let Some(state) = self.level.block_state(at) else {
            return Cell::Outside;
        };
        self.level
            .state_block(state)
            .map_or(Cell::Solid, palette::classify)
    }
}

fn autumn_sapling(colour: Autumn) -> &'static str {
    match colour {
        Autumn::Brown => "rustybiomes_xl:brown_autumn_sapling",
        Autumn::Orange => "rustybiomes_xl:orange_autumn_sapling",
        Autumn::Purple => "rustybiomes_xl:purple_autumn_sapling",
        Autumn::Yellow => "rustybiomes_xl:yellow_autumn_sapling",
    }
}

fn sapling_block(kind: Kind) -> &'static str {
    match kind {
        Kind::Fir | Kind::HugeFir => "rustybiomes_xl:fir_sapling",
        Kind::Redwood => "rustybiomes_xl:redwood_sapling",
        Kind::Acacia => "rustybiomes_xl:acacia_sapling",
        Kind::Autumn(colour) | Kind::BigAutumn(colour) => autumn_sapling(colour),
        Kind::Swamp | Kind::LegendOak => "minecraft:oak_sapling",
    }
}

fn is_block(level: &dyn LevelHost, at: Pos, name: &str) -> bool {
    level
        .block_state(at)
        .and_then(|state| level.state_block(state))
        == Some(name)
}

fn huge_corner(level: &dyn LevelHost, pos: Pos, kind: Kind) -> Option<Pos> {
    let name = sapling_block(kind);
    let offsets: [[i32; 2]; 4] = [[0, 0], [-1, 0], [0, -1], [-1, -1]];
    offsets
        .iter()
        .map(|[dx, dz]| [pos[0] + dx, pos[1], pos[2] + dz])
        .find(|corner| {
            (0..2).all(|dx| {
                (0..2).all(|dz| is_block(level, [corner[0] + dx, pos[1], corner[2] + dz], name))
            })
        })
}

fn coords(pos: BlockPos) -> Pos {
    [pos.x, pos.y, pos.z]
}

fn growth(level: &dyn LevelHost, pos: Pos, sapling: Kind) -> Option<(Kind, Pos)> {
    match sapling {
        Kind::Fir => Some(match huge_corner(level, pos, Kind::Fir) {
            Some(corner) => (Kind::HugeFir, corner),
            None => (Kind::Fir, pos),
        }),
        Kind::Redwood => {
            huge_corner(level, pos, Kind::Redwood).map(|corner| (Kind::Redwood, corner))
        }
        other => Some((other, pos)),
    }
}

fn footprint(kind: Kind, base: Pos) -> Vec<Pos> {
    match kind {
        Kind::HugeFir | Kind::Redwood => [[0, 0], [1, 0], [0, 1], [1, 1]]
            .iter()
            .map(|[dx, dz]| [base[0] + dx, base[1], base[2] + dz])
            .collect(),
        _ => vec![base],
    }
}

fn clear(level: &mut dyn LevelWriteHost, cells: &[Pos]) {
    let Some(air) = level.block_state_id("minecraft:air") else {
        return;
    };
    for at in cells {
        level.set_block(*at, air, palette::flags());
    }
}

fn place(level: &mut dyn LevelWriteHost, kind: Kind, at: Pos, piece: &Piece) {
    let spec = palette::spec(kind, *piece);
    let Some(mut state) = level.block_state_id(spec.block) else {
        return;
    };
    for (key, value) in &spec.props {
        match level.state_with_property(state, key, value) {
            Some(next) => state = next,
            None => return,
        }
    }
    level.set_block(at, state, palette::flags());
}

fn grow(level: &mut dyn LevelWriteHost, pos: Pos, sapling: Kind) {
    let Some((grown, base)) = growth(&*level, pos, sapling) else {
        return;
    };
    let mut dice = roll();
    let big = dice.below(10) == 0;
    let kind = match grown {
        Kind::Autumn(colour) if big => Kind::BigAutumn(colour),
        other => other,
    };
    let cleared = footprint(kind, base);
    let view = LevelView {
        level: &*level,
        cleared: &cleared,
    };
    let Some(plan) = palette::plan_kind(kind, &view, &mut dice, base) else {
        return;
    };
    clear(level, &cleared);
    for (at, piece) in &plan.blocks {
        place(level, kind, *at, piece);
    }
}

#[mod_api::horizon_part]
impl BlockPart for Sapling {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let above = [event.pos.x, event.pos.y + 1, event.pos.z];
        if level.raw_brightness(above, 0) >= 9 && roll().below(7) == 0 {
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
        event.success = true;
    }

    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent) {
        grow(level, coords(event.pos), self.0);
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    for (name, kind) in SAPLINGS {
        let block = registrar.block_key(name);
        registrar.block_part(block, Sapling(*kind));
    }
}
