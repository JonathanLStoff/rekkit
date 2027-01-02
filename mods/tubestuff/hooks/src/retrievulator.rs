use mod_api::*;
use rekkit_hooks::eu_machine::wrench::{is_wrench, wear};
use rekkit_hooks::{Game, Stack};
use tubestuff::ID;
use tubestuff::retriever::{Tail, decide, tail};

const NAMES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
const SIDES: [Direction; 6] = [
    Direction::Down,
    Direction::Up,
    Direction::North,
    Direction::South,
    Direction::West,
    Direction::East,
];
const DELTAS: [[i32; 3]; 6] = [
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];
const SLOTS: usize = 19;
const TARGET: usize = 9;
const BUFFER: usize = 18;
const RETRIEVER: &str = "rustpower_2:retriever";
const JAMMER: &str = "tubestuff:retriever_jammer";

pub fn register(r: &mut dyn Registrar) {
    let name = "retrievulator";
    let id = format!("{ID}:{name}");
    let entity = r.block_entity_type(name).blocks(&[name]).build();
    let block = r.block_key(&id);
    if let Err(error) = r.block_entity_part(&entity, Retrievulator) {
        log::error!("{id}: {error:?}");
    }
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(id.as_str().into()),
            inputs: vec![BUFFER],
            outputs: vec![BUFFER],
            faces: std::array::from_fn(|_| vec![BUFFER]),
        },
    );
}

pub fn wrench(host: &mut dyn ServerHost, event: &UseItemOnEvent<'_>) -> Option<InteractionResult> {
    let held = event.click.stack?;
    let game = Game::new(host)?;
    let id = game.item_id(held.item());
    if !is_wrench(&id) {
        return None;
    }
    let pos = event.click.pos;
    if game.native_block(pos) != format!("{ID}:retrievulator") {
        return None;
    }
    let mut game = game.with_player(event.click.player, Some(held));
    if wear(&mut game, &id, 1) {
        let current = game
            .native_block_property(pos, "facing")
            .and_then(|f| NAMES.iter().position(|n| *n == f))
            .unwrap_or(0);
        game.native_set_block_property(pos, "facing", NAMES[(current + 1) % 6]);
        game.native_update_signal_neighbors(pos);
    }
    Some(InteractionResult::Success)
}

struct Retrievulator;

#[mod_api::horizon_part]
impl BlockPart for Retrievulator {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let side = SIDES.iter().position(|s| *s == event.context.face)?;
        event
            .state
            .with(&level.block_states(), "facing", NAMES[side])
            .ok()
            .map(Some)
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        wrench(host, event)
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        if level.state_property(event.state, "powered") == Some("true") {
            event.signal = 15;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Retrievulator {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        cycle(host, event.pos, &mut event.entity.items);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: 186.0,
            height: 180.0,
            slots: (0..SLOTS).map(|slot| Some(slot_at(slot))).collect(),
            inventory_x: 13.0,
            inventory_y: 99.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        rekkit_hooks::page::Page::new(
            event.draw,
            event.origin,
            "tubestuff:gui/retrievulator",
            [186.0, 180.0],
        );
    }
}

fn slot_at(slot: usize) -> [f32; 2] {
    let grid = |at: usize, x: f32| [x + 18.0 * (at % 3) as f32, 35.0 + 18.0 * (at / 3) as f32];
    match slot {
        0..TARGET => grid(slot, 10.0),
        TARGET..BUFFER => grid(slot - TARGET, 67.0),
        _ => [142.0, 53.0],
    }
}

fn at(pos: [i32; 3], side: usize) -> [i32; 3] {
    let d = DELTAS[side];
    [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]]
}

fn push_buffer(
    game: &mut Game,
    items: &mut [Option<ItemStack>],
    target: [i32; 3],
    toward: Direction,
) -> bool {
    let Some(item) = items.get(BUFFER).cloned().flatten() else {
        return true;
    };
    let stack = game.stack(&item);
    match game.native_insert_item(target, toward, stack) {
        None => {
            items[BUFFER] = None;
            true
        }
        Some(left) => {
            if let Some(engine) = game.engine(&left) {
                items[BUFFER] = Some(engine);
            }
            false
        }
    }
}

fn cycle(host: &mut dyn ServerHost, pos: [i32; 3], items: &mut [Option<ItemStack>]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let Some(out) = game
        .native_block_property(pos, "facing")
        .and_then(|f| NAMES.iter().position(|n| *n == f))
    else {
        return;
    };
    let target = at(pos, out);
    let back = at(pos, out ^ 1);
    let toward = SIDES[out ^ 1];
    if !push_buffer(&mut game, items, target, toward) {
        return;
    }
    let counter = game.game_time().rem_euclid(20) as u32;
    if !counter.is_multiple_of(5) || game.native_block(back) != RETRIEVER {
        return;
    }
    let Some(have) = game.native_container_slots(target, toward) else {
        return;
    };
    let ours: Vec<Option<ItemStack>> = items.to_vec();
    let theirs = game.item_slots(back);
    let mut busy = false;
    let mut unsatisfied = false;
    let mut moves = Vec::new();
    for i in 0..TARGET {
        let template = ours
            .get(TARGET + i)
            .cloned()
            .flatten()
            .map(|s| game.stack(&s));
        let satisfied = template.as_ref().is_some_and(|t| {
            let held: u32 = have
                .iter()
                .filter_map(|v| v.stack.as_ref())
                .filter(|s| s.item == t.item && s.damage == t.damage)
                .map(|s| s.count)
                .sum();
            held >= t.count
        });
        let setup = ours.get(i).is_some_and(|s| s.is_some());
        let retriever = theirs
            .get(i)
            .cloned()
            .flatten()
            .is_some_and(|s| game.stack(&s).item != JAMMER);
        let v = decide(
            template.as_ref().map(|t| t.count),
            satisfied,
            setup,
            retriever,
        );
        busy |= v.busy;
        unsatisfied |= v.unsatisfied;
        if v.to_setup || v.back {
            moves.push((i, v.to_setup));
        }
    }
    for (i, to_setup) in moves {
        let slot = i as u32;
        if to_setup {
            let Some(item) = theirs[i].clone() else {
                continue;
            };
            if game.set_item_slot(back, slot, None) {
                items[i] = Some(item);
            }
        } else {
            let Some(item) = ours[i].clone() else {
                continue;
            };
            if game.set_item_slot(back, slot, Some(item)) {
                items[i] = None;
            }
        }
    }
    let placeholder_free = theirs.first().is_some_and(|s| s.is_none());
    let placeholder_here = theirs
        .first()
        .cloned()
        .flatten()
        .is_some_and(|s| game.stack(&s).item == JAMMER);
    match tail(counter, busy, unsatisfied) {
        Tail::Idle => {}
        Tail::Placeholder => {
            if placeholder_free {
                let jammer = game.engine(&Stack {
                    item: JAMMER.into(),
                    count: 1,
                    damage: 0,
                    extra: None,
                });
                if let Some(jammer) = jammer {
                    game.set_item_slot(back, 0, Some(jammer));
                }
            }
        }
        Tail::Pulse => {
            if placeholder_here {
                game.set_item_slot(back, 0, None);
            }
            let on = game.native_block_property(pos, "powered").as_deref() == Some("true");
            game.native_set_block_property(pos, "powered", if on { "false" } else { "true" });
            game.native_update_signal_neighbors(pos);
        }
    }
}
