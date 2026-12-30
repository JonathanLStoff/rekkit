//! The worktable (`TileWorktable`, `ContainerWorktable`, `GuiWorktable`): a ghost grid and a recipe memory
//! that craft out of the block's own 18 slots.
//!
//! shortcut: the engine names one result for a grid (`Game::craft`), so the buttons that cycle a conflicting
//! grid's outputs are missing; add them when it can list every match.

use super::{engine_stack, facing_toward, held};
use fo::machines::worktable::{self, MEMORY, STORAGE, Worktable};
use fo::machines::{Slots, put};
use mod_api::*;
use rekkit_hooks::page::Page;
use rekkit_hooks::{Game, Stack, game, machine};

const ID: &str = "forestry:worktable";
/// Where `machine::store` keeps the state.
const STATE: &str = "state";
const SIZE: [f32; 2] = [176.0, 218.0];
const RESULT_AT: [f32; 2] = [77.0, 38.0];
const CLEAR_AT: [f32; 2] = [66.0, 19.0];
// The screen's button numbers; 0..9 are the grid's cells.
const RESULT: usize = 9;
const CLEAR: usize = 10;
const RECALL: usize = 20;
const LOCK: usize = 30;

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("worktable")
        .blocks(&["worktable"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, WorktableBlock) {
        log::error!("{ID}: {error:?}");
    }
    let block = r.block_key(ID);
    r.block_container(
        &block,
        ModContainer {
            slots: STORAGE,
            menu: Some(ID.into()),
            // No automation: no side sees a slot.
            inputs: Vec::new(),
            outputs: Vec::new(),
            faces: std::array::from_fn(|_| Vec::new()),
        },
    );
}

struct WorktableBlock;

fn one(id: &str) -> Stack {
    Stack {
        item: id.to_string(),
        count: 1,
        damage: 0,
        extra: None,
    }
}

/// What a grid of ids makes.
fn product(game: &Game, grid: &[String]) -> Option<(String, u32)> {
    let cells: Vec<_> = grid
        .iter()
        .map(|id| (!id.is_empty()).then(|| one(id)))
        .collect();
    let (made, _) = game.craft(&cells)?;
    Some((made.item, made.count))
}

/// One craft out of the storage onto the player's cursor, or nothing at all.
fn craft(
    game: &mut Game,
    pos: [i32; 3],
    items: &mut [Option<mod_api::ItemStack>],
    cursor: &mut Option<mod_api::ItemStack>,
    state: &mut Worktable,
) {
    let Some(wanted) = state.product.clone() else {
        return;
    };
    let mut slots: Slots = items
        .iter()
        .map(|item| item.as_ref().map(|item| held(game, item)))
        .collect();
    slots.resize(STORAGE, None);
    let before = slots.clone();
    let storage: Vec<(String, u32)> = slots
        .iter()
        .map(|s| {
            s.as_ref()
                .map_or_else(Default::default, |s| (s.item_id.clone(), s.count))
        })
        .collect();
    let makes = |grid: &[String]| product(game, grid).is_some_and(|made| made.0 == wanted.0);
    let Some((used, from)) = worktable::gather(&state.grid, &storage, makes) else {
        return;
    };
    // The stored stacks themselves, so that what stays behind is theirs.
    let cells: Vec<Option<Stack>> = from
        .iter()
        .map(|at| {
            let stored = items.get((*at)?)?.as_ref()?;
            let mut stack = game.stack(stored);
            stack.count = 1;
            Some(stack)
        })
        .collect();
    let Some((output, kept)) = game.craft(&cells) else {
        return;
    };
    let Some(made) = game.engine(&output) else {
        return;
    };
    let mut made = held(game, &made);
    if let Some(carried) = cursor.as_ref().map(|stack| held(game, stack)) {
        if !carried.can_merge(&made) || carried.count + made.count > carried.max_stack_size {
            return;
        }
        made.count += carried.count;
    }
    let Some(made) = engine_stack(game, &made) else {
        return;
    };
    for at in from.into_iter().flatten() {
        if let Some(slot) = slots.get_mut(at)
            && let Some(stack) = slot
        {
            stack.count -= 1;
            if stack.count == 0 {
                *slot = None;
            }
        }
    }
    for stack in kept.into_iter().flatten() {
        let back = game.engine(&stack).map(|engine| held(game, &engine));
        if !back.is_some_and(|back| put(&mut slots, 0..STORAGE, &back, true)) {
            game.pop_resource(pos, stack);
        }
    }
    for ((item, was), now) in items.iter_mut().zip(&before).zip(&slots) {
        if was != now {
            *item = now.as_ref().and_then(|now| engine_stack(game, now));
        }
    }
    *cursor = Some(made);
    state.memorize(
        game.game_time(),
        state.grid.clone(),
        (output.item, output.count),
    );
    state.grid = used;
}

/// Where the place `index` of a 3x3 with its first at `at` is.
fn place([x, y]: [f32; 2], index: usize) -> [f32; 2] {
    [x + (index % 3) as f32 * 18.0, y + (index / 3) as f32 * 18.0]
}

fn cell(index: usize) -> [f32; 2] {
    place([11.0, 20.0], index)
}

fn memo(index: usize) -> [f32; 2] {
    place([110.0, 20.0], index)
}

fn over([x, y]: [f32; 2], [left, top]: [f32; 2], size: f32) -> bool {
    (left..left + size).contains(&x) && (top..top + size).contains(&y)
}

/// The button under a click; a memory place locks on the right button and is recalled on the left.
fn button(at: [f32; 2], right: bool) -> Option<usize> {
    if let Some(i) = (0..MEMORY).find(|&i| over(at, memo(i), 16.0)) {
        return Some(if right { LOCK } else { RECALL } + i);
    }
    if over(at, CLEAR_AT, 7.0) {
        return Some(CLEAR);
    }
    if over(at, RESULT_AT, 16.0) {
        return Some(RESULT);
    }
    (0..9).find(|&i| over(at, cell(i), 16.0))
}

fn icon(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    origin: [f32; 2],
    (id, count): (&str, u32),
    at: [f32; 2],
) {
    let stack = Stack { count, ..one(id) };
    let key = Identifier::parse(id).ok().and_then(|id| host.item_key(&id));
    if let Some(shown) = key.and_then(|key| game::build(key, &stack)) {
        draw.item_stack(&shown, [origin[0] + at[0], origin[1] + at[1]], 16.0);
    }
}

#[mod_api::horizon_part]
impl BlockPart for WorktableBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = facing_toward(event.context.yaw);
        let states = level.block_states();
        let turned = event.state.with(&states, "facing", facing).ok()?;
        Some(Some(turned))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if game.is_sneaking() {
            return None;
        }
        game.open_menu(event.click.pos, player)
            .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for WorktableBlock {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        if let Some(state) = event.entity.nbt.get(&STATE.into()) {
            sent.insert(STATE.into(), state.clone());
        }
        Some(sent)
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let slots = (0..STORAGE)
            .map(|i| Some([8.0 + (i % 9) as f32 * 18.0, 90.0 + (i / 9) as f32 * 18.0]))
            .collect();
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots,
            inventory_x: 8.0,
            inventory_y: 136.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        button(event.at, event.right).map(|id| id as i32)
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let Ok(id) = usize::try_from(event.context.id) else {
            return;
        };
        let mut state: Worktable = machine::load(&event.entity.nbt).unwrap_or_default();
        state.grid.resize(9, String::new());
        let grid = state.grid.clone();
        match id {
            0..RESULT => {
                let carried = event.carried.as_ref();
                state.grid[id] = carried.map_or_else(String::new, |s| game.item_id(s.item()));
            }
            RESULT => craft(
                &mut game,
                event.context.pos,
                &mut event.entity.items,
                event.carried,
                &mut state,
            ),
            CLEAR => state.grid = vec![String::new(); 9],
            _ if (RECALL..RECALL + MEMORY).contains(&id) => {
                if !state.recall(id - RECALL) {
                    return;
                }
            }
            _ if (LOCK..LOCK + MEMORY).contains(&id) => state.toggle_lock(id - LOCK),
            _ => return,
        }
        if state.grid != grid {
            state.product = product(&game, &state.grid);
        }
        machine::store(&mut event.entity.nbt, &state);
        game.sync(event.context.pos);
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let level = host.client_session().client_level();
        let state = level.zip(event.pos).and_then(|(level, pos)| {
            let nbt = host.block_entity(level, pos)?.data(host)?;
            machine::load::<Worktable>(&nbt)
        });
        let state = state.unwrap_or_default();
        let origin = event.origin;
        let mut page = Page::new(&mut *event.draw, origin, "forestry:gui/worktable2", SIZE);
        page.title("Worktable", SIZE[0], 6.0);
        for (i, id) in state
            .grid
            .iter()
            .enumerate()
            .filter(|(_, id)| !id.is_empty())
        {
            icon(host, event.draw, origin, (id, 1), cell(i));
        }
        if let Some((id, count)) = &state.product {
            icon(host, event.draw, origin, (id, *count), RESULT_AT);
        }
        for (i, kept) in state.memory.iter().enumerate() {
            let (id, count) = &kept.output;
            icon(host, event.draw, origin, (id, *count), memo(i));
        }
        let mut page = Page::new(
            &mut *event.draw,
            origin,
            "forestry:gui/worktable2",
            [0.0, 0.0],
        );
        for (i, _) in state.memory.iter().enumerate().filter(|(_, m)| m.locked) {
            page.sprite(
                "forestry:item/locked",
                [0.0, 0.0, 16.0, 16.0],
                memo(i),
                None,
            );
        }
    }
}
