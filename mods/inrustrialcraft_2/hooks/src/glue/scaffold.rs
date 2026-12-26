//! Scaffolds (`BlockScaffold`): they stand as far from a pillar as they are strong, and who pushes
//! against one climbs it.

use super::{explosives, kit};
use mod_api::*;
use rekkit_hooks::Game;
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

type Pos = [i32; 3];

struct Kind {
    id: &'static str,
    /// How far it reaches from a pillar, and from a reinforced one.
    standard: i32,
    reinforced: i32,
    /// What reinforces it.
    with: (&'static str, u32),
}

static KINDS: [Kind; 2] = [
    Kind {
        id: "inrustrialcraft_2:scaffold",
        standard: 2,
        reinforced: 5,
        with: ("minecraft:stick", 2),
    },
    Kind {
        id: "inrustrialcraft_2:iron_scaffold",
        standard: 5,
        reinforced: 12,
        with: ("inrustrialcraft_2:iron_fence", 1),
    },
];

/// Scaffolds beside which something changed; they are looked at in the next tick (`tickDelay`).
static CHECK: Mutex<Vec<(LevelDimension, Pos)>> = Mutex::new(Vec::new());

/// Whether this client's player holds the forward key.
static FORWARD: AtomicBool = AtomicBool::new(false);

pub fn forward_held() -> bool {
    FORWARD.load(Ordering::Relaxed)
}

pub fn keys(host: &dyn ClientHost) {
    let forward = host.mapping("key.forward").ok().flatten();
    FORWARD.store(forward.is_some_and(|key| key.down), Ordering::Relaxed);
}

pub fn register(r: &mut dyn Registrar) {
    for kind in &KINDS {
        let block = r.block_key(kind.id);
        r.block_part(block, Scaffold(kind));
    }
}

fn below([x, y, z]: Pos) -> Pos {
    [x, y - 1, z]
}

fn is_reinforced(game: &Game, pos: Pos) -> bool {
    game.native_block_property(pos, "reinforced").as_deref() == Some("true")
}

impl Kind {
    fn is_at(&self, game: &Game, pos: Pos) -> bool {
        game.native_block(pos) == self.id
    }

    /// `isPillar`: scaffolds all the way down to solid ground.
    fn is_pillar(&self, game: &Game, mut pos: Pos) -> bool {
        while self.is_at(game, pos) {
            pos = below(pos);
        }
        explosives::solid(game, pos)
    }

    /// `getStrengthFrom`: one less for each step from a pillar, sideways or up. None: it falls.
    fn holds(&self, game: &Game, pos: Pos) -> bool {
        let mut steps = HashMap::from([(pos, 0)]);
        let mut next = VecDeque::from([pos]);
        while let Some(at) = next.pop_front() {
            let far = steps[&at];
            if (at == pos || self.is_at(game, at)) && self.is_pillar(game, below_of(at, pos)) {
                let own = if at != pos && is_reinforced(game, at) {
                    self.reinforced
                } else {
                    self.standard
                };
                if own >= far {
                    return true;
                }
            }
            if far == self.reinforced {
                continue;
            }
            let [x, y, z] = at;
            for beside in [
                below(at),
                [x + 1, y, z],
                [x - 1, y, z],
                [x, y, z + 1],
                [x, y, z - 1],
            ] {
                if !steps.contains_key(&beside) && self.is_at(game, beside) {
                    steps.insert(beside, far + 1);
                    next.push_back(beside);
                }
            }
        }
        false
    }
}

/// Where to look for the ground: the place itself may still be free.
fn below_of(at: Pos, new: Pos) -> Pos {
    if at == new { below(at) } else { at }
}

pub fn tick(host: &mut dyn ServerHost) {
    let waiting = CHECK.lock().map(|mut check| std::mem::take(&mut *check));
    for (dimension, pos) in waiting.unwrap_or_default() {
        let Some(level) = host.level(dimension.key().id()) else {
            continue;
        };
        let mut game = Game::at(host, level);
        let Some(kind) = KINDS.iter().find(|kind| kind.is_at(&game, pos)) else {
            continue;
        };
        if is_reinforced(&game, pos) && !kind.is_pillar(&game, pos) {
            game.native_set_block_property(pos, "reinforced", "false");
            game.pop_resource(pos, kit::made(kind.with.0, kind.with.1));
        }
        if !kind.holds(&game, pos) {
            for drop in game.block_drops(pos) {
                game.pop_resource(pos, drop);
            }
            game.set_block(pos, "minecraft:air");
        }
    }
}

struct Scaffold(&'static Kind);

#[mod_api::horizon_part]
impl BlockPart for Scaffold {
    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        if let Ok(mut check) = CHECK.lock() {
            check.push((event.dimension, [x, y, z]));
        }
    }

    /// Slides down no faster than 0.15, and climbs while the forward key is down. A player's own
    /// client moves them, so it is there that this counts.
    fn entity_inside(&self, level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if event.kind != "minecraft:player" {
            return;
        }
        let Some(who) = level.swept_entity() else {
            return;
        };
        let [x, mut y, z] = who.velocity;
        y = y.max(-0.15);
        if level.is_client_side() && forward_held() {
            y = y.max(0.2);
        }
        // Writes go with an effect; this one does nothing to who is not cold.
        let anchor = InsideEffect::ClearFreeze;
        event.run_before(anchor, EntityWrite::SetMovement([x, y, z]));
        event.run_before(anchor, EntityWrite::ResetFallDistance);
    }

    fn on_place(&self, _: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        if let Ok(mut check) = CHECK.lock() {
            check.push((event.dimension, [x, y, z]));
        }
        Flow::Continue
    }

    /// Sticks or a fence reinforce a pillar; another scaffold goes on top of the column.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let kind = self.0;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        let pos = event.click.pos;
        let id = game.item_id(held.item());
        if id == kind.with.0 {
            let fits = !is_reinforced(&game, pos) && kind.is_pillar(&game, pos);
            if !fits || held.count() < kind.with.1 {
                return None;
            }
            for _ in 0..kind.with.1 {
                game.consume_held();
            }
            game.native_set_block_property(pos, "reinforced", "true");
            return Some(InteractionResult::Success);
        }
        if id != kind.id || game.is_sneaking() {
            return None;
        }
        let mut top = pos;
        while kind.is_at(&game, top) {
            top[1] += 1;
        }
        if game.native_block(top) != "minecraft:air" || !kind.holds(&game, top) {
            return None;
        }
        game.set_block(top, kind.id);
        game.consume_held();
        Some(InteractionResult::Success)
    }
}
