// The project table: keeps its result slot in step with its grid.
// Inlined into runtime.rs by gen_runtime.py.

use super::bridge;
use super::rp2;
use rp2::machine::project_table::{self, Crafting, Plan};

type Game<'a> = super::super::Game<'a>;
type Entity = super::super::ModBlockEntity;

fn lookup(game: &Game, grid: &[Option<rp2::ItemStack>; 9]) -> Crafting {
    let cells: Vec<_> = grid
        .iter()
        .map(|s| s.as_ref().map(bridge::engine_stack))
        .collect();
    let recipes = match &game.world_tables {
        Some(tables) => &tables.recipes,
        None => game.res.recipes(),
    };
    let scale = |id: i32| game.maps.data.get(&id).map(|m| m.scale);
    let Some((name, result)) = recipes.find_with(&cells, 3, &scale) else {
        return Crafting::default();
    };
    let rest = recipes.remainders(name, &cells, 3);
    Crafting {
        result: Some(bridge::stack(&result)),
        rest: std::array::from_fn(|i| rest.get(i)?.as_ref().map(bridge::stack)),
    }
}

fn plan_on(item: &super::super::ItemStack) -> Option<Plan> {
    let data = bridge::custom_data(item);
    let text = data.iter().find(|(k, _)| k == "plan")?;
    Plan::decode(&text.1)
}

/// A plan item's tooltip.
pub fn lines(item: &super::super::ItemStack) -> Vec<String> {
    plan_on(item).map_or_else(Vec::new, |p| p.lines())
}

/// What the plan item in the table's slot says.
fn plan_of(e: &rp2::ModBlockEntity) -> Option<Plan> {
    let item = e.items.get(project_table::PLAN_SLOT)?.as_ref()?;
    plan_on(&bridge::engine_stack(item))
}

/// Runs the table once; see `project_table::step`.
fn run(game: &mut Game, pos: [i32; 3], e: &mut rp2::ModBlockEntity, open: bool) {
    let plan = plan_of(e);
    let out = project_table::step(e, open, plan, |grid| lookup(game, grid));
    if let (Some(plan), Some(item)) = (out.wrote, &mut e.items[project_table::PLAN_SLOT]) {
        let mut stack = bridge::engine_stack(item);
        let entry = ("plan".to_string(), plan.encode());
        bridge::set_custom_data(&mut stack, std::iter::once((&entry.0, &entry.1)));
        *item = bridge::stack(&stack);
    }
    for item in &out.spill {
        game.pop_resource(pos, bridge::engine_stack(item));
    }
}

/// True while someone has the table open.
const OPEN: &str = "open";

pub fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = bridge::entity(entity);
    let mut after = before.clone();
    let open = after.nbt.contains_key(OPEN);
    run(game, pos, &mut after, open);
    bridge::store(&before, &after, entity);
}

/// The number of players with the table at `pos` open changed, or it is about to break.
pub fn viewers(game: &mut Game, pos: [i32; 3], viewers: u32) {
    if game.native_block(pos) != project_table::BLOCK_ID {
        return;
    }
    let Some(before) = bridge::copy(game, pos) else {
        return;
    };
    let mut after = before.clone();
    if viewers > 0 {
        after.nbt.insert(OPEN.into(), "1".into());
    } else {
        after.nbt.remove(OPEN);
    }
    run(game, pos, &mut after, viewers > 0);
    bridge::save(game, pos, &before, &after);
}

/// A shift-click on the result, by the acting player.
pub fn craft_many(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = bridge::entity(entity);
    let mut after = before.clone();
    let plan = plan_of(&after);
    // The recipes are read while the player is given things.
    let shared = std::cell::RefCell::new(&mut *game);
    let spill = project_table::craft_many(
        &mut after,
        plan.as_ref(),
        |grid| lookup(&shared.borrow(), grid),
        |item| give(&mut shared.borrow_mut(), item),
    );
    for item in &spill {
        game.pop_resource(pos, bridge::engine_stack(item));
    }
    bridge::store(&before, &after, entity);
}

/// Gives the acting player `item` if all of it fits.
fn give(game: &mut Game, item: &rp2::ItemStack) -> bool {
    if game.native_room_for(&item.item_id) < item.count {
        return false;
    }
    let player = game.native_acting_id();
    game.native_give_stack(player, bridge::engine_stack(item))
        .is_none()
}

/// Draws what the plan in the open table wants, over its empty cells.
pub fn ghosts(game: &Game, batch: &mut super::super::HudBatch, origin: [f32; 2]) {
    // The client's own copy of what the open menu holds, whatever kind it keeps it as.
    let Some(slots) = game.container_kind().map(|held| held.slots()) else {
        return;
    };
    let Some(Some(item)) = slots.get(project_table::PLAN_SLOT) else {
        return;
    };
    let Some(plan) = plan_on(item) else {
        return;
    };
    let items: Vec<_> = slots
        .iter()
        .map(|s| s.as_ref().map(bridge::stack))
        .collect();
    for ghost in project_table::ghosts(&items, plan) {
        let [x, y] = [origin[0] + ghost.at[0], origin[1] + ghost.at[1]];
        game.draw_item(batch, &bridge::engine_stack(&ghost.item), x, y);
        game.native_fill(batch, [x, y, 16.0, 16.0], ghost.veil);
    }
}
