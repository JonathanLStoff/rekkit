use crate::essentia;
use crate::knowledge;
use crate::stack;
use crate::worktable::is_match;
use mod_api::*;
use rekkit_hooks::game::{self, Game, Stack};
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use tc::aspect::AspectList;
use tc::infusion::{self as rules, Pedestal, Recipe, Run, Site, Step};
use tc::runic;
use tc::trees::Dice;

const PEDESTAL: &str = "thaumrust_4:arcane_pedestal";
const MATRIX: &str = "thaumrust_4:runic_matrix";
const PILLAR: &str = "thaumrust_4:infusion_pillar";
const WAND: &str = "thaumrust_4:wand";
const PEDESTAL_KEY: &str = "Pedestal";
const MATRIX_KEY: &str = "Matrix";
const PEDESTAL_DRAW: [f32; 3] = [0.5, 1.1, 0.5];
const DRAW_RADIUS: i32 = 12;
const RESCAN: i64 = 100;
const PEDESTAL_REACH: i32 = 8;
const PEDESTAL_DEPTH: i32 = 10;
const STEADY_REACH: i32 = 12;
const RESEARCH: &str = "infusion";
const STONE: &str = "thaumrust_4:arcane_stone_block";
const BRICKS: &str = "thaumrust_4:arcane_stone_bricks";
const FORM_COST: i32 = 25;
const PRIMALS: [&str; 6] = ["aer", "terra", "ignis", "aqua", "ordo", "perditio"];
const PILLARS: [[i32; 2]; 4] = [[1, 1], [1, -1], [-1, 1], [-1, -1]];
const BASE_DROP: i32 = 2;
const NAMESPACE: &str = "thaumrust_4:";
const AUGMENT_RESEARCH: &str = "RUNICAUGMENTATION";

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Slot {
    item: String,
    count: u32,
    damage: u32,
    extra: Option<String>,
}

type Held = Option<Slot>;

fn slot_stack(slot: &Slot) -> Stack {
    Stack {
        item: slot.item.clone(),
        count: slot.count,
        damage: slot.damage,
        extra: slot.extra.clone(),
    }
}

fn slot_of(stack: &Stack) -> Slot {
    Slot {
        item: stack.item.clone(),
        count: stack.count,
        damage: stack.damage,
        extra: stack.extra.clone(),
    }
}

static RECIPES: OnceLock<Vec<Recipe>> = OnceLock::new();

fn recipes() -> &'static [Recipe] {
    RECIPES.get_or_init(|| {
        crate::index::INFUSION
            .iter()
            .map(|(_, text)| Recipe::parse(text).expect("thaumrust_4 infusion recipe"))
            .collect()
    })
}

fn base_of(pos: [i32; 3]) -> [i32; 3] {
    [pos[0], pos[1] - BASE_DROP, pos[2]]
}

fn offset(pos: [i32; 3], [dx, dz]: [i32; 2], dy: i32) -> [i32; 3] {
    [pos[0] + dx, pos[1] + dy, pos[2] + dz]
}

fn stored(game: &mut Game<'_>, pos: [i32; 3]) -> Option<Held> {
    game.native_with_mod_block_entity(pos, |other| {
        machine::get::<Held>(&other.nbt, PEDESTAL_KEY).flatten()
    })
}

fn store(game: &mut Game<'_>, pos: [i32; 3], held: Held) -> bool {
    game.native_with_mod_block_entity(pos, |other| {
        machine::put(&mut other.nbt, PEDESTAL_KEY, &held)
    })
    .unwrap_or(false)
}

fn state(game: &mut Game<'_>, pos: [i32; 3]) -> Pedestal {
    let present = game.native_block(pos) == PEDESTAL;
    let loaded = present && stored(game, pos).flatten().is_some();
    Pedestal { present, loaded }
}

fn pedestals(game: &Game<'_>, pos: [i32; 3]) -> Vec<[i32; 3]> {
    let reach = -PEDESTAL_REACH..=PEDESTAL_REACH;
    reach
        .clone()
        .flat_map(|dx| reach.clone().map(move |dz| [dx, dz]))
        .filter(|d| *d != [0, 0])
        .filter_map(|d| {
            (1..=PEDESTAL_DEPTH)
                .map(|down| offset(pos, d, -down))
                .find(|at| game.native_block(*at) == PEDESTAL)
        })
        .collect()
}

fn across(pos: [i32; 3], at: [i32; 3]) -> [i32; 3] {
    [2 * pos[0] - at[0], at[1], 2 * pos[2] - at[2]]
}

fn steadies(block: &str) -> bool {
    block.ends_with("_skull")
        || block.ends_with("_head")
        || block
            .strip_prefix(NAMESPACE)
            .is_some_and(|b| b.ends_with("_candle") || b.ends_with("_crystal_cluster"))
}

fn steady_sites(game: &Game<'_>, pos: [i32; 3]) -> Vec<Site> {
    let mut out = Vec::new();
    for dx in -STEADY_REACH..=STEADY_REACH {
        for dz in -STEADY_REACH..=STEADY_REACH {
            for down in -5..=10 {
                let at = offset(pos, [dx, dz], -down);
                if [dx, dz] != [0, 0] && steadies(&game.native_block(at)) {
                    out.push(Site {
                        present: true,
                        mirror: steadies(&game.native_block(across(pos, at))),
                    });
                }
            }
        }
    }
    out
}

fn sources(game: &mut Game<'_>, pos: [i32; 3]) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    for dx in -DRAW_RADIUS..=DRAW_RADIUS {
        for dz in -DRAW_RADIUS..=DRAW_RADIUS {
            for dy in -DRAW_RADIUS..DRAW_RADIUS {
                let at = offset(pos, [dx, dz], dy);
                let block = game.native_block(at);
                if block.starts_with(NAMESPACE)
                    && block != PEDESTAL
                    && block != MATRIX
                    && (0..6).any(|side| essentia::offer(&mut *game.host, at, side).is_some())
                {
                    out.push(at);
                }
            }
        }
    }
    out
}

fn formed(game: &Game<'_>, pos: [i32; 3]) -> bool {
    game.native_block(base_of(pos)) == PEDESTAL
        && PILLARS
            .iter()
            .all(|o| game.native_block(offset(pos, *o, -BASE_DROP)) == PILLAR)
}

fn blueprint(game: &Game<'_>, pos: [i32; 3]) -> bool {
    game.native_block(base_of(pos)) == PEDESTAL
        && (-1..=1).all(|dx: i32| {
            (-1..=1).all(|dz: i32| {
                let corner = dx != 0 && dz != 0;
                (-BASE_DROP..=0).all(|dy| {
                    let block = game.native_block(offset(pos, [dx, dz], dy));
                    match (dx, dz, dy) {
                        (0, 0, 0) | (0, 0, -2) => true,
                        (_, _, -1) if corner => block == STONE,
                        (_, _, -2) if corner => block == BRICKS,
                        _ => block == "minecraft:air",
                    }
                })
            })
        })
}

fn form(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) -> bool {
    let ready = Game::new(host).is_some_and(|game| blueprint(&game, pos));
    if !ready || !knowledge::knows(player, RESEARCH) {
        return false;
    }
    let mut cost = AspectList::new();
    for tag in PRIMALS {
        cost.add(tag, FORM_COST);
    }
    if !crate::wand::pay_whole(host, player, &cost) {
        return false;
    }
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    for corner in PILLARS {
        for (dy, half) in [(-BASE_DROP, "lower"), (1 - BASE_DROP, "upper")] {
            let at = offset(pos, corner, dy);
            game.set_block(at, PILLAR);
            game.native_set_block_property(at, "half", half);
        }
    }
    true
}

fn run_of(game: &mut Game<'_>, pos: [i32; 3]) -> Option<Run> {
    game.native_with_mod_block_entity(pos, |other| machine::get::<Run>(&other.nbt, MATRIX_KEY))
        .flatten()
}

fn save_run(game: &mut Game<'_>, pos: [i32; 3], run: &Run) {
    game.native_with_mod_block_entity(pos, |other| machine::put(&mut other.nbt, MATRIX_KEY, run));
}

fn cancel(event: &mut RightClickBlockEvent<'_>) {
    event.cancelled = true;
    *event.cancellation_result = InteractionResult::Success;
}

fn pedestal_click(game: &mut Game<'_>, pos: [i32; 3], event: &mut RightClickBlockEvent<'_>) {
    let Some(current) = stored(game, pos) else {
        return;
    };
    let held = game.held().cloned();
    match (current, held) {
        (None, Some(hand)) if !hand.item.is_empty() => {
            let one = Slot {
                count: 1,
                ..slot_of(&hand)
            };
            if store(game, pos, Some(one)) {
                game.consume_held();
                cancel(event);
                game.sync(pos);
            }
        }
        (Some(slot), None) => {
            store(game, pos, None);
            game.give(&slot_stack(&slot));
            cancel(event);
            game.sync(pos);
        }
        _ => {}
    }
}

fn harden_at(game: &mut Game<'_>, pos: [i32; 3]) -> bool {
    let Some(slot) = stored(game, pos).flatten() else {
        return false;
    };
    let Some(mut engine) = game.engine(&slot_stack(&slot)) else {
        return false;
    };
    let level = stack::read::<i32>(&engine, "harden").unwrap_or(0) + 1;
    stack::write(&mut engine, "harden", &level);
    let upgraded = slot_of(&game.stack(&engine));
    store(game, pos, Some(upgraded))
}

fn augment_for(
    game: &mut Game<'_>,
    centre: &Slot,
    ring: &[String],
    player: u128,
) -> Option<Recipe> {
    let kind = centre.item.strip_prefix(NAMESPACE)?;
    if runic::base(kind) <= 0 {
        return None;
    }
    let engine = game.engine(&slot_stack(centre))?;
    let harden = stack::read::<i32>(&engine, "harden").unwrap_or(0);
    let recipe = rules::augment(harden, &centre.item)?;
    let fits = rules::ring_matches(&recipe, ring, |want, item| want == item);
    (fits && knowledge::knows(player, AUGMENT_RESEARCH)).then_some(recipe)
}

fn matrix_click(
    game: &mut Game<'_>,
    pos: [i32; 3],
    player: u128,
    event: &mut RightClickBlockEvent<'_>,
) {
    if run_of(game, pos).is_some_and(|run| run.active) || !formed(game, pos) {
        return;
    }
    let Some(centre) = stored(game, base_of(pos)).flatten() else {
        return;
    };
    let spots = pedestals(game, pos);
    let ring: Vec<String> = spots
        .iter()
        .filter_map(|at| stored(game, *at).flatten())
        .map(|slot| slot.item)
        .collect();
    let pairs: Vec<(Pedestal, Pedestal)> = spots
        .iter()
        .map(|at| (state(game, *at), state(game, across(pos, *at))))
        .collect();
    let (recipe, augmenting) = match rules::pick(
        recipes(),
        &centre.item,
        &ring,
        |want, item| is_match(&*game.host, want, item),
        |research| knowledge::knows(player, research),
    ) {
        Some(found) => (found.clone(), false),
        None => match augment_for(game, &centre, &ring, player) {
            Some(found) => (found, true),
            None => return,
        },
    };
    let level = rules::instability(&recipe, rules::symmetry(&pairs, &steady_sites(game, pos)));
    let mut run = Run::start(&recipe, ring, level);
    run.augment = augmenting;
    run.sources = sources(game, pos);
    save_run(game, pos, &run);
    cancel(event);
    game.sync(pos);
}

fn draw_essentia(game: &mut Game<'_>, sources: &[[i32; 3]], aspect: &str) -> bool {
    for &at in sources {
        for side in 0..6 {
            let Some(offer) = essentia::offer(&mut *game.host, at, side) else {
                continue;
            };
            if offer.output
                && offer.aspect.as_deref() == Some(aspect)
                && essentia::take(&mut *game.host, at, side, aspect, 1) > 0
            {
                return true;
            }
        }
    }
    false
}

fn take_ring(game: &mut Game<'_>, pos: [i32; 3], item: &str) -> bool {
    let held = pedestals(game, pos).into_iter().find(|at| {
        stored(game, *at)
            .flatten()
            .is_some_and(|slot| slot.item == item)
    });
    held.is_some_and(|at| {
        store(game, at, None);
        game.sync(at);
        true
    })
}

fn eject(game: &mut Game<'_>, pos: [i32; 3], dice: &mut dyn Dice) {
    let mut loaded = Vec::new();
    for at in pedestals(game, pos) {
        if let Some(slot) = stored(game, at).flatten() {
            loaded.push((at, slot));
        }
    }
    if loaded.is_empty() {
        return;
    }
    let (at, slot) = &loaded[dice.below(loaded.len() as u32) as usize];
    store(game, *at, None);
    game.pop_resource([at[0], at[1] + 1, at[2]], slot_stack(slot));
    game.sync(*at);
}

fn tick_matrix(game: &mut Game<'_>, pos: [i32; 3], nbt: &mut Compound, time: i64) {
    let Some(mut run) = machine::get::<Run>(nbt, MATRIX_KEY) else {
        return;
    };
    if !run.active {
        return;
    }
    run.counter += 1;
    if run.counter % rules::CYCLE_TICKS == 0 {
        let mut dice = essentia::seed(pos, time);
        let intact = formed(game, pos)
            && stored(game, base_of(pos))
                .flatten()
                .is_some_and(|slot| slot.item == run.centre);
        if !intact {
            run.active = false;
            machine::put(nbt, MATRIX_KEY, &run);
            return;
        }
        if rules::unstable(run.instability, &mut dice) {
            eject(game, pos, &mut dice);
        }
        match run.next() {
            Step::Draw(aspect) => {
                if draw_essentia(game, &run.sources, &aspect) {
                    run.paid();
                } else if run.counter % RESCAN == 0 {
                    run.sources = sources(game, pos);
                }
            }
            Step::Consume(item) => {
                if take_ring(game, pos, &item) {
                    run.consumed();
                }
            }
            Step::Finish(result) => {
                let base = base_of(pos);
                let done = if run.augment {
                    harden_at(game, base)
                } else {
                    store(
                        game,
                        base,
                        Some(Slot {
                            item: result.id,
                            count: result.count,
                            damage: 0,
                            extra: None,
                        }),
                    )
                };
                if done {
                    run.active = false;
                    game.sync(base);
                }
            }
        }
    }
    machine::put(nbt, MATRIX_KEY, &run);
}

pub struct PedestalPart;

#[mod_api::horizon_part]
impl BlockPart for PedestalPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for PedestalPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == MATRIX {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let time = game.game_time();
        tick_matrix(&mut game, pos, &mut event.entity.nbt, time);
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        if event.block != PEDESTAL {
            return;
        }
        let Some(slot) = machine::get::<Held>(&event.entity.nbt, PEDESTAL_KEY).flatten() else {
            return;
        };
        let Ok(id) = Identifier::parse(&slot.item) else {
            return;
        };
        let Some(key) = host.item_key(&id) else {
            return;
        };
        let Some(shown) = game::build(key, &slot_stack(&slot)) else {
            return;
        };
        event.draw.push();
        event.draw.translate(PEDESTAL_DRAW);
        event.draw.item(&shown, ItemDisplayContext::Ground, None, 0);
        event.draw.pop();
    }
}

pub fn right_click_block(host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    let (pos, player, held, hand) = (
        event.click.pos,
        event.click.player,
        event.click.stack,
        event.click.hand,
    );
    if hand != Hand::Main {
        return;
    }
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(player, held);
    let block = game.native_block(pos);
    if block == PEDESTAL {
        pedestal_click(&mut game, pos, event);
    } else if block == MATRIX && game.held().is_some_and(|s| s.item == WAND) {
        if formed(&game, pos) {
            matrix_click(&mut game, pos, player, event);
        } else {
            drop(game);
            if form(host, player, pos) {
                cancel(event);
            }
        }
    }
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_block(pos) != PEDESTAL {
        return;
    }
    if let Some(slot) = stored(&mut game, pos).flatten() {
        game.pop_resource(pos, slot_stack(&slot));
    }
}

pub fn register(r: &mut dyn Registrar) {
    let pedestal = r
        .block_entity_type("arcane_pedestal")
        .blocks(&["arcane_pedestal"])
        .build();
    if let Err(error) = r.block_entity_part(&pedestal, PedestalPart) {
        log::error!("{PEDESTAL}: {error:?}");
    }
    let matrix = r
        .block_entity_type("runic_matrix")
        .blocks(&["runic_matrix"])
        .build();
    if let Err(error) = r.block_entity_part(&matrix, PedestalPart) {
        log::error!("{MATRIX}: {error:?}");
    }
}
