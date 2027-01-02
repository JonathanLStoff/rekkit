use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, Stack};

pub const BLOCK: &str = "tconstruct:crafting_station";
pub const SLAB: &str = "tconstruct:crafting_slab";
const GRID: usize = 9;
const RESULT: usize = 9;
const SLOTS: usize = 10;
const ROUNDS: usize = 64;
const TEXTURE: &str = "tconstruct:gui/crafting_station";

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(BLOCK).blocks(&[BLOCK, SLAB]).build();
    let _ = r.block_entity_part(&entity, Station);
    for id in [BLOCK, SLAB] {
        let block = r.block_key(id);
        r.block_container(
            &block,
            ModContainer {
                slots: SLOTS,
                menu: Some(BLOCK.into()),
                inputs: (0..GRID).collect(),
                outputs: vec![RESULT],
                faces: std::array::from_fn(|_| (0..GRID).collect()),
            },
        );
    }
}

fn craft(game: &Game, items: &[Option<ItemStack>]) -> Option<(ItemStack, Vec<Option<ItemStack>>)> {
    let grid: Vec<Option<Stack>> = items[..GRID]
        .iter()
        .map(|slot| slot.as_ref().map(|stack| game.stack(stack)))
        .collect();
    let (made, kept) = game.craft(&grid)?;
    let after = (0..GRID)
        .map(|index| match kept.get(index).and_then(Option::as_ref) {
            Some(stack) => game.engine(stack),
            None => items[index].clone().and_then(|stack| stack.shrink(1)),
        })
        .collect();
    Some((game.engine(&made)?, after))
}

fn make(host: &mut dyn ServerHost, items: &[Option<ItemStack>]) -> Option<ItemStack> {
    let game = Game::new(&mut *host)?;
    craft(&game, items).map(|(made, _)| made)
}

pub fn taken(host: &mut dyn ServerHost, event: &MenuSlotTakeEvent<'_>) {
    if event.menu != BLOCK {
        return;
    }
    let Some(pos) = event.pos else {
        return;
    };
    if usize::try_from(event.slot) != Ok(RESULT) {
        return;
    }
    let Some(level) = host
        .player(event.player)
        .and_then(|player| player.entity().level(&*host))
    else {
        return;
    };
    let mut game = Game::at(&mut *host, level);
    let items = game.item_slots(pos);
    if items.len() != SLOTS {
        return;
    }
    let Some((_, after)) = craft(&game, &items) else {
        return;
    };
    for (slot, item) in after.into_iter().enumerate() {
        let _ = game.set_item_slot(pos, slot as u32, item);
    }
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let kind = game.native_block(pos);
    if kind != BLOCK && kind != SLAB {
        return;
    }
    for (index, slot) in game.item_slots(pos).into_iter().enumerate() {
        if index == RESULT {
            continue;
        }
        let Some(item) = slot else {
            continue;
        };
        let stack = game.stack(&item);
        game.set_item_slot(pos, index as u32, None);
        game.pop_resource(pos, stack);
    }
}

struct Station;

#[mod_api::horizon_part]
impl BlockPart for Station {}

#[mod_api::horizon_part]
impl BlockEntityPart for Station {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        if entity.items.len() == SLOTS {
            entity.items[RESULT] = make(host, &entity.items);
        }
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn menu_quick_move_v2(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuQuickMoveV2Event<'_>,
    ) -> Flow {
        if event.slot != RESULT {
            return Flow::Continue;
        }
        let Some(uuid) = host.players().acting_player().map(|p| p.uuid()) else {
            return Flow::Continue;
        };
        let level = host
            .player(uuid)
            .and_then(|player| player.entity().level(&*host));
        let Some(level) = level else {
            return Flow::Continue;
        };
        let mut items = event.entity.items.clone();
        for _ in 0..ROUNDS {
            let Some((made, after)) = craft(&Game::at(&mut *host, level), &items) else {
                break;
            };
            let stackable = host.max_stack_size(made.item()).unwrap_or(1) > 1;
            let given = {
                let mut game = Game::at(&mut *host, level).with_player(uuid, None);
                let stack = game.stack(&made);
                game.give_whole(&stack)
            };
            if !given {
                break;
            }
            for (slot, item) in after.into_iter().enumerate() {
                items[slot] = item;
            }
            if !stackable {
                break;
            }
        }
        items[RESULT] = craft(&Game::at(&mut *host, level), &items).map(|(made, _)| made);
        *event.stack = items[RESULT].clone();
        let mut game = Game::at(&mut *host, level).with_player(uuid, None);
        for (slot, item) in items.iter().enumerate() {
            game.set_item_slot(event.pos, slot as u32, item.clone());
        }
        event.entity.items = items;
        Flow::Cancel
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let mut slots: Vec<Option<[f32; 2]>> = (0..GRID)
            .map(|slot| {
                Some([
                    30.0 + 18.0 * (slot % 3) as f32,
                    17.0 + 18.0 * (slot / 3) as f32,
                ])
            })
            .collect();
        slots.push(Some([124.0, 35.0]));
        Some(Screen {
            width: 176.0,
            height: 166.0,
            slots,
            inventory_x: 8.0,
            inventory_y: 84.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let mut page = Page::new(event.draw, event.origin, TEXTURE, [176.0, 166.0]);
        page.part([0.0, 0.0], [0.0, 0.0], [176.0, 166.0]);
        page.text("Crafting Station", [8.0, 6.0], LABEL);
        page.text("Inventory", [8.0, 74.0], LABEL);
    }
}
