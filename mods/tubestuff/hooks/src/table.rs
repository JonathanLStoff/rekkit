use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, Stack, game};
use tubestuff::table::{self, GHOSTS, INPUT, OUTPUT, OVERFLOW, SLOTS};

const BLOCK: &str = "automatic_crafting_table";
const MENU: &str = "tubestuff:automatic_crafting_table";
const TEXTURE: &str = "tubestuff:gui/automatic_crafting_table";
const SIZE: [f32; 2] = [186.0, 249.0];
const GHOSTS_KEY: &str = "ghosts";
const READY: &str = "ready";
const CHECKED: &str = "checked";
const WAIT: &str = "wait";

type Ghost = Option<(String, u32)>;

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(&format!("tubestuff:{BLOCK}"));
    let entity = r.block_entity_type(BLOCK).blocks(&[BLOCK]).build();
    if let Err(error) = r.block_entity_part(&entity, Table) {
        log::error!("tubestuff:{BLOCK}: {error:?}");
    }
    let faces = std::array::from_fn(|face| {
        table::face_slots(face)
            .into_iter()
            .map(|s| s as _)
            .collect()
    });
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS as _,
            menu: Some(MENU.into()),
            inputs: INPUT.map(|s| s as _).collect(),
            outputs: std::iter::once(OUTPUT)
                .chain(INPUT)
                .map(|s| s as _)
                .collect(),
            faces,
        },
    );
}

fn text(nbt: &Compound, key: &str) -> String {
    match nbt.get(&key.into()) {
        Some(Tag::String(text)) => text.to_string_lossy().to_string(),
        _ => String::new(),
    }
}

fn set_text(nbt: &mut Compound, key: &str, value: &str) {
    nbt.insert(key.into(), Tag::String(value.into()));
}

fn ghosts(nbt: &Compound) -> Vec<Ghost> {
    let mut cells: Vec<Ghost> = text(nbt, GHOSTS_KEY)
        .split(';')
        .map(|cell| {
            let (item, damage) = cell.split_once('|')?;
            Some((item.to_string(), damage.parse().ok()?))
        })
        .collect();
    cells.resize(GHOSTS, None);
    cells
}

fn set_ghost(nbt: &mut Compound, cell: usize, held: Option<&Stack>) {
    let mut cells = ghosts(nbt);
    cells[cell] = held.map(|stack| (stack.item.clone(), stack.damage));
    let cells: Vec<String> = cells
        .iter()
        .map(|cell| match cell {
            Some((item, damage)) => format!("{item}|{damage}"),
            None => String::new(),
        })
        .collect();
    set_text(nbt, GHOSTS_KEY, &cells.join(";"));
}

fn ghost_stack(ghost: &Ghost) -> Option<Stack> {
    let (item, damage) = ghost.as_ref()?;
    Some(Stack {
        item: item.clone(),
        count: 1,
        damage: *damage,
        extra: None,
    })
}

fn ghost_cell(at: [f32; 2]) -> Option<usize> {
    (0..GHOSTS).find(|&cell| {
        let [x, y] = [
            31.0 + (cell % 3) as f32 * 18.0,
            107.0 + (cell / 3) as f32 * 18.0,
        ];
        (x..=x + 16.0).contains(&at[0]) && (y..=y + 16.0).contains(&at[1])
    })
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut slots: Vec<Option<Stack>> = (0..SLOTS)
        .map(|slot| {
            entity
                .items
                .get(slot)?
                .as_ref()
                .map(|item| game.stack(item))
        })
        .collect();
    if slots[OUTPUT].is_some() {
        return;
    }
    let cells = ghosts(&entity.nbt);
    let key = format!("{cells:?}");
    if text(&entity.nbt, CHECKED) != key {
        let grid: Vec<Option<Stack>> = cells.iter().map(ghost_stack).collect();
        let ready = game.craft(&grid).is_some();
        set_text(&mut entity.nbt, CHECKED, &key);
        set_text(&mut entity.nbt, READY, if ready { "1" } else { "0" });
        set_text(&mut entity.nbt, WAIT, "");
    }
    if text(&entity.nbt, READY) != "1" {
        return;
    }
    let sig = format!("{:?}", &slots[INPUT.start..]);
    if text(&entity.nbt, WAIT) == sig {
        return;
    }
    let planned = {
        let have: Vec<_> = slots
            .iter()
            .enumerate()
            .map(|(slot, stack)| match stack {
                Some(stack) if INPUT.contains(&slot) => {
                    Some((stack.item.as_str(), stack.damage, stack.count))
                }
                _ => None,
            })
            .collect();
        let wanted: Vec<_> = cells
            .iter()
            .map(|cell| cell.as_ref().map(|(item, damage)| (item.as_str(), *damage)))
            .collect();
        table::plan(&wanted, &have)
    };
    let Some(from) = planned else {
        set_text(&mut entity.nbt, WAIT, &sig);
        return;
    };
    let real: Vec<Option<Stack>> = from
        .iter()
        .map(|slot| {
            let stack = slots[(*slot)?].as_ref()?;
            Some(Stack {
                count: 1,
                ..stack.clone()
            })
        })
        .collect();
    let Some((made, left)) = game.craft(&real) else {
        set_text(&mut entity.nbt, WAIT, &sig);
        return;
    };
    let mut touched: Vec<usize> = Vec::new();
    for &slot in from.iter().flatten() {
        touched.push(slot);
        if let Some(stack) = slots[slot].as_mut() {
            stack.count -= 1;
            if stack.count == 0 {
                slots[slot] = None;
            }
        }
    }
    slots[OUTPUT] = Some(made);
    touched.push(OUTPUT);
    for (cell, remainder) in left.into_iter().enumerate() {
        let Some(remainder) = remainder else {
            continue;
        };
        let max = game
            .engine(&remainder)
            .and_then(|e| game.host.max_stack_size(e.item()))
            .unwrap_or(1);
        let joined = OVERFLOW.clone().find(|&slot| {
            slots[slot].as_ref().is_some_and(|held| {
                held.item == remainder.item
                    && held.damage == remainder.damage
                    && held.extra == remainder.extra
                    && held.count + remainder.count <= max
            })
        });
        let home = from[cell].filter(|&slot| slots[slot].is_none());
        let target = home
            .or(joined)
            .or_else(|| OVERFLOW.clone().find(|&slot| slots[slot].is_none()));
        match target {
            Some(slot) => {
                touched.push(slot);
                if let Some(held) = slots[slot].as_mut() {
                    held.count += remainder.count;
                } else {
                    slots[slot] = Some(remainder);
                }
            }
            None => game.pop_resource(pos, remainder),
        }
    }
    entity.items.resize(SLOTS, None);
    for slot in touched {
        entity.items[slot] = slots[slot].as_ref().and_then(|stack| game.engine(stack));
    }
    set_text(&mut entity.nbt, WAIT, "");
    game.sync(pos);
}

#[derive(Clone, Copy)]
struct Table;

#[mod_api::horizon_part]
impl BlockPart for Table {}

#[mod_api::horizon_part]
impl BlockEntityPart for Table {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(&mut game, event.pos, &mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let place = |slot: usize| match slot {
            OUTPUT => Some([134.0, 124.0]),
            1..=9 => None,
            _ => {
                let (column, row) = ((slot - 10) % 9, (slot - 10) / 9);
                Some([13.0 + column as f32 * 18.0, 6.0 + row as f32 * 19.0])
            }
        };
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: (0..SLOTS).map(place).collect(),
            inventory_x: 13.0,
            inventory_y: 168.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let cell = ghost_cell(event.at)?;
        Some((cell + if event.right { GHOSTS } else { 0 }) as i32)
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let (pos, id) = (event.context.pos, event.context.id);
        let Ok(id) = usize::try_from(id) else {
            return;
        };
        let (cell, right) = (id % GHOSTS, id >= GHOSTS);
        let held = event.carried.as_ref().filter(|_| !right);
        let held = held.map(|stack| game.stack(stack));
        set_ghost(&mut event.entity.nbt, cell, held.as_ref());
        game.sync(pos);
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
        page.title("Automatic Crafting Table Mk. II", SIZE[0], 6.0);
        page.text("Inventory", [13.0, 156.0], LABEL);
        let nbt = behind(host, event.pos).unwrap_or_default();
        for (cell, ghost) in ghosts(&nbt).iter().enumerate() {
            let Some(stack) = ghost_stack(ghost) else {
                continue;
            };
            let at = [
                31.0 + (cell % 3) as f32 * 18.0,
                107.0 + (cell / 3) as f32 * 18.0,
            ];
            let key = Identifier::parse(&stack.item)
                .ok()
                .and_then(|id| host.item_key(&id));
            if let Some(shown) = key.and_then(|key| game::build(key, &stack)) {
                let at = [event.origin[0] + at[0], event.origin[1] + at[1]];
                event.draw.item_stack(&shown, at, 16.0);
            }
        }
    }
}

fn behind(host: &dyn ClientHost, pos: Option<[i32; 3]>) -> Option<Compound> {
    let level = host.client_session().client_level()?;
    host.block_entity(level, pos?)?.data(host)
}
