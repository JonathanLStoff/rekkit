use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, Stack, game, machine};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};
use twilight_forust::uncrafting::{self as rules, Part};

const BLOCK: &str = "twilight_forust:uncrafting_table";
const TEXTURE: &str = "twilight_forust:gui/uncrafting_table";
const KIND: &str = "minecraft:crafting_shaped";
const SIZE: [f32; 2] = [236.0, 166.0];
const INPUT: usize = 0;
const ASSEMBLY: std::ops::Range<usize> = 1..10;
const SLOTS: usize = 10;
const PREV: usize = 0;
const NEXT: usize = 1;
const UNCRAFT: usize = 2;
const RECRAFT: usize = 3;
const GHOST_AT: [f32; 2] = [170.0, 17.0];
const PRODUCT_AT: [f32; 2] = [147.0, 35.0];
const PREV_AT: [f32; 2] = [10.0, 56.0];
const NEXT_AT: [f32; 2] = [30.0, 56.0];
const CELL: f32 = 16.0;

struct Shaped {
    result: Stack,
    cells: [Option<String>; 9],
}

#[derive(Default, Clone, PartialEq, Eq, ::serde::Serialize, ::serde::Deserialize)]
struct Shown {
    of: String,
    choice: usize,
    ghosts: [String; 9],
    product: Option<(String, u32)>,
    uncraft: i32,
    recraft: i32,
}

static RECIPES: LazyLock<Mutex<Option<Arc<[Shaped]>>>> = LazyLock::new(Mutex::default);

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("uncrafting_table")
        .blocks(&["uncrafting_table"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Uncrafter) {
        log::error!("{BLOCK}: {error:?}");
    }
    let block = r.block_key(BLOCK);
    r.block_container(&block, container());
}

fn container() -> ModContainer {
    ModContainer {
        slots: SLOTS,
        menu: Some(BLOCK.into()),
        inputs: std::iter::once(INPUT).chain(ASSEMBLY).collect(),
        outputs: Vec::new(),
        faces: std::array::from_fn(|_| vec![INPUT]),
    }
}

pub fn tags_updated(event: &TagsUpdatedEvent) {
    if matches!(event.cause, TagsUpdateCause::ServerDataLoad { .. }) {
        *lock(&RECIPES) = None;
    }
}

fn known(game: &Game) -> Arc<[Shaped]> {
    let mut cache = lock(&RECIPES);
    if let Some(known) = &*cache {
        return known.clone();
    }
    let read: Arc<[Shaped]> = game
        .host
        .recipes_of_type(KIND)
        .iter()
        .filter_map(|recipe| parse(game, recipe))
        .collect();
    *cache = Some(read.clone());
    read
}

fn parse(game: &Game, recipe: &mod_api::Recipe) -> Option<Shaped> {
    let part = |name: &str| recipe.json.get(name).map(ToString::to_string);
    let pattern = recipe.json.get("pattern")?.as_array()?;
    let key = recipe.json.get("key")?.as_object()?;
    let result = game.host.recipe_result(&part("result")?).ok()??;
    let mut cells: [Option<String>; 9] = Default::default();
    for (row, line) in pattern.iter().enumerate() {
        for (col, symbol) in line.as_str()?.chars().enumerate() {
            if symbol == ' ' {
                continue;
            }
            if row > 2 || col > 2 {
                return None;
            }
            let ingredient = game
                .host
                .recipe_ingredient(&key.get(&symbol.to_string())?.to_string());
            let ingredient = ingredient.ok()??;
            let first = ingredient.items.iter().next()?;
            cells[row * 3 + col] = Some(first.clone());
        }
    }
    Some(Shaped {
        result: game.stack(&result),
        cells,
    })
}

fn affordable(host: &dyn Host, player: Option<u128>, cost: i32) -> bool {
    if cost <= 0 {
        return true;
    }
    let Some(player) = player.and_then(|id| host.player(id)) else {
        return false;
    };
    player.is_creative(host) == Some(true)
        || player.experience(host).is_some_and(|xp| xp.level >= cost)
}

fn pay(host: &mut dyn ServerHost, player: Option<u128>, cost: i32) {
    if cost <= 0 {
        return;
    }
    let Some(p) = player.and_then(|id| host.player(id)) else {
        return;
    };
    if p.is_creative(&*host) == Some(true) {
        return;
    }
    let level = p.experience(&*host).map_or(0, |xp| xp.level);
    p.set_experience_levels(host, (level - cost).max(0));
}

fn damageable(game: &Game, id: &str) -> bool {
    game.key(id)
        .and_then(|key| game.host.max_damage(key))
        .is_some_and(|max| max > 1)
}

fn candidates(recipes: &[Shaped], item: &str) -> usize {
    recipes.iter().filter(|r| r.result.item == item).count()
}

fn plan(
    game: &Game,
    items: &[Option<ItemStack>],
    recipes: &[Shaped],
    choice: usize,
) -> Option<(u32, rules::Outcome)> {
    let input = game.stack(items[INPUT].as_ref()?);
    let matching: Vec<&Shaped> = recipes
        .iter()
        .filter(|r| r.result.item == input.item)
        .collect();
    let shaped = matching.get(choice.checked_rem(matching.len())?)?;
    let grid: Vec<Option<Part>> = shaped
        .cells
        .iter()
        .map(|cell| {
            cell.as_ref().map(|id| Part {
                item: id.clone(),
                damageable: damageable(game, id),
            })
        })
        .collect();
    let max = game
        .key(&input.item)
        .and_then(|key| game.host.max_damage(key))
        .unwrap_or(0);
    let wear = input
        .damage
        .saturating_mul(1000)
        .checked_div(max)
        .unwrap_or(0);
    let assembly_empty = items[ASSEMBLY].iter().all(Option::is_none);
    let out = rules::uncraft(
        &grid,
        shaped.result.count,
        input.count,
        wear,
        input.extra.is_some(),
        assembly_empty,
    )
    .ok()?;
    Some((shaped.result.count, out))
}

fn tick(host: &mut dyn ServerHost, entity: &mut Entity) {
    let old: Shown = machine::load(&entity.nbt).unwrap_or_default();
    let mut shown = Shown::default();
    if let Some(game) = Game::new(host) {
        let recipes = known(&game);
        let input = entity.items[INPUT]
            .as_ref()
            .map(|stack| game.stack(stack).item)
            .unwrap_or_default();
        shown.choice = if old.of == input { old.choice } else { 0 };
        shown.of = input;
        if let Some((_, out)) = plan(&game, &entity.items, &recipes, shown.choice) {
            for (cell, part) in out.returned.iter().enumerate() {
                if let Some(part) = part {
                    shown.ghosts[cell] = part.item.clone();
                }
            }
            shown.uncraft = out.cost;
        }
        let cells: Vec<Option<Stack>> = entity.items[ASSEMBLY]
            .iter()
            .map(|cell| cell.as_ref().map(|stack| game.stack(stack)))
            .collect();
        if let Some((made, _)) = game.craft(&cells) {
            let carry = carried(&game, &entity.items, &made.item);
            shown.recraft =
                recraft_price(&entity.items, cells.iter().flatten().count(), carry.len());
            shown.product = Some((made.item, made.count));
        }
    }
    if shown != old {
        machine::store(&mut entity.nbt, &shown);
    }
}

fn uncraft(
    game: &mut Game,
    pos: [i32; 3],
    items: &mut [Option<ItemStack>],
    player: Option<u128>,
    recipes: &[Shaped],
    choice: usize,
) {
    let Some((made, out)) = plan(game, items, recipes, choice) else {
        return;
    };
    if !affordable(&*game.host, player, out.cost) {
        return;
    }
    pay(&mut *game.host, player, out.cost);
    items[INPUT] = items[INPUT].take().and_then(|stack| stack.shrink(made));
    for (cell, part) in out.returned.iter().enumerate() {
        let Some(part) = part else {
            continue;
        };
        let stack = Stack {
            item: part.item.clone(),
            count: 1,
            damage: 0,
            extra: None,
        };
        let at = ASSEMBLY.start + cell;
        if items[at].is_none() {
            items[at] = game.engine(&stack);
        } else if !game.give_whole(&stack) {
            game.pop_resource(pos, stack);
        }
    }
}

fn carried(game: &Game, items: &[Option<ItemStack>], made: &str) -> Vec<(String, u32)> {
    let (Some(input), Some(key)) = (items[INPUT].as_ref(), game.key(made)) else {
        return Vec::new();
    };
    input
        .enchantments()
        .into_iter()
        .filter(|(id, _)| game.host.enchantment_supports(id, key))
        .collect()
}

fn recraft_price(items: &[Option<ItemStack>], parts: usize, carried: usize) -> i32 {
    if items[INPUT].is_none() {
        0
    } else {
        rules::recraft_cost(parts, carried)
    }
}

fn recraft(game: &mut Game, pos: [i32; 3], items: &mut [Option<ItemStack>], player: Option<u128>) {
    let cells: Vec<Option<Stack>> = ASSEMBLY
        .map(|at| items[at].as_ref().map(|stack| game.stack(stack)))
        .collect();
    let Some((made, kept)) = game.craft(&cells) else {
        return;
    };
    let carry = carried(game, items, &made.item);
    let cost = recraft_price(items, cells.iter().flatten().count(), carry.len());
    if !affordable(&*game.host, player, cost) {
        return;
    }
    let Some(mut product) = game.engine(&made) else {
        return;
    };
    if !carry.is_empty() {
        let mut patch = product
            .components()
            .map(|c| c.as_nbt().clone())
            .unwrap_or_default();
        let mut levels = Compound::default();
        for (id, lvl) in &carry {
            levels.insert(id.as_str().into(), Tag::Int(*lvl as i32));
        }
        patch.insert("minecraft:enchantments".into(), Tag::Compound(levels));
        if product.set_components(patch).is_err() {
            return;
        }
    }
    pay(&mut *game.host, player, cost);
    if items[INPUT].is_some() {
        items[INPUT] = items[INPUT].take().and_then(|stack| stack.shrink(1));
    }
    for (cell, at) in ASSEMBLY.enumerate() {
        items[at] = items[at].take().and_then(|stack| stack.shrink(1));
        if let Some(kept) = kept.get(cell).cloned().flatten() {
            if items[at].is_none() {
                items[at] = game.engine(&kept);
            } else if !game.give_whole(&kept) {
                game.pop_resource(pos, kept);
            }
        }
    }
    let product = game.stack(&product);
    if !game.give_whole(&product) {
        game.pop_resource(pos, product);
    }
}

fn within(at: [f32; 2], from: [f32; 2], size: [f32; 2]) -> bool {
    (from[0]..from[0] + size[0]).contains(&at[0]) && (from[1]..from[1] + size[1]).contains(&at[1])
}

fn button(at: [f32; 2]) -> Option<usize> {
    if within(at, PREV_AT, [CELL; 2]) {
        Some(PREV)
    } else if within(at, NEXT_AT, [CELL; 2]) {
        Some(NEXT)
    } else if within(at, PRODUCT_AT, [CELL; 2]) {
        Some(RECRAFT)
    } else if within(at, GHOST_AT, [54.0, 54.0]) {
        Some(UNCRAFT)
    } else {
        None
    }
}

fn ghost_at(cell: usize) -> [f32; 2] {
    [
        GHOST_AT[0] + (cell % 3) as f32 * 18.0,
        GHOST_AT[1] + (cell / 3) as f32 * 18.0,
    ]
}

fn screen() -> Screen {
    let assembly = (0..3).flat_map(|row| {
        (0..3).map(move |col| [62.0 + col as f32 * 18.0, 17.0 + row as f32 * 18.0])
    });
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: std::iter::once([13.0, 35.0])
            .chain(assembly)
            .map(Some)
            .collect(),
        inventory_x: 8.0,
        inventory_y: 84.0,
        own_labels: true,
        ..Screen::default()
    }
}

fn icon(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    origin: [f32; 2],
    id: &str,
    count: u32,
    at: [f32; 2],
) {
    let stack = Stack {
        item: id.to_string(),
        count,
        damage: 0,
        extra: None,
    };
    let key = Identifier::parse(id).ok().and_then(|id| host.item_key(&id));
    if let Some(shown) = key.and_then(|key| game::build(key, &stack)) {
        draw.item_stack(&shown, [origin[0] + at[0], origin[1] + at[1]], CELL);
    }
}

pub struct Uncrafter;

#[mod_api::horizon_part]
impl BlockPart for Uncrafter {}

#[mod_api::horizon_part]
impl BlockEntityPart for Uncrafter {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(host, &mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Ok(id) = usize::try_from(event.context.id) else {
            return;
        };
        let pos = event.context.pos;
        let player = Some(event.context.player);
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let recipes = known(&game);
        let mut shown: Shown = machine::load(&event.entity.nbt).unwrap_or_default();
        let items = &mut event.entity.items;
        let input = items[INPUT]
            .as_ref()
            .map(|stack| game.stack(stack).item)
            .unwrap_or_default();
        let choice = if shown.of == input { shown.choice } else { 0 };
        let count = candidates(&recipes, &input);
        shown.of = input;
        shown.choice = choice;
        match id {
            PREV | NEXT if count > 1 => {
                shown.choice = if id == NEXT {
                    (choice + 1) % count
                } else {
                    (choice + count - 1) % count
                };
            }
            UNCRAFT => uncraft(&mut game, pos, items, player, &recipes, choice),
            RECRAFT => recraft(&mut game, pos, items, player),
            _ => return,
        }
        machine::store(&mut event.entity.nbt, &shown);
        game.sync(pos);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen())
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        button(event.at).map(|id| id as i32)
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let level = host.client_session().client_level();
        let shown: Shown = level
            .zip(event.pos)
            .and_then(|(level, pos)| {
                let nbt = host.block_entity(level, pos)?.data(host)?;
                machine::load(&nbt)
            })
            .unwrap_or_default();
        let origin = event.origin;
        Page::new(&mut *event.draw, origin, TEXTURE, SIZE).part([0.0, 0.0], [0.0, 0.0], SIZE);
        for (cell, id) in shown
            .ghosts
            .iter()
            .enumerate()
            .filter(|(_, id)| !id.is_empty())
        {
            let at = ghost_at(cell);
            icon(host, &mut *event.draw, origin, id, 1, at);
            Page::new(&mut *event.draw, origin, TEXTURE, SIZE)
                .fill([at[0], at[1], CELL, CELL], 0x99C6_C6C6);
        }
        if let Some((id, count)) = &shown.product {
            icon(host, &mut *event.draw, origin, id, *count, PRODUCT_AT);
        }
        let mut page = Page::new(&mut *event.draw, origin, TEXTURE, SIZE);
        page.text("<", [PREV_AT[0] + 4.0, PREV_AT[1] + 3.0], LABEL);
        page.text(">", [NEXT_AT[0] + 4.0, NEXT_AT[1] + 3.0], LABEL);
        let have = host
            .local_player()
            .and_then(|player| player.experience(host))
            .map_or(0, |xp| xp.level);
        let tint = |cost: i32| {
            if cost <= have { 0x00_9A_2E } else { 0xB0_1E_1E }
        };
        page.text(
            &shown.uncraft.to_string(),
            [48.0, 38.0],
            tint(shown.uncraft),
        );
        page.text(
            &shown.recraft.to_string(),
            [130.0, 38.0],
            tint(shown.recraft),
        );
    }
}
