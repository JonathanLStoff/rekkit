use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, Stack, machine};

pub const BLOCK: &str = "tconstruct:furnace_slab";
const INPUT: usize = 0;
const FUEL: usize = 1;
const OUTPUT: usize = 2;
const SLOTS: usize = 3;
const COOK_TICKS: i32 = 200;
const STACK_LIMIT: u32 = 64;
const BURN: &str = "burn";
const TOTAL: &str = "burn_total";
const COOK: &str = "cook";
const TEXTURE: &str = "tconstruct:gui/furnace_slab";

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(BLOCK).blocks(&[BLOCK]).build();
    let _ = r.block_entity_part(&entity, Furnace);
    let block = r.block_key(BLOCK);
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(BLOCK.into()),
            inputs: vec![INPUT, FUEL],
            outputs: vec![OUTPUT],
            faces: std::array::from_fn(|_| vec![INPUT, FUEL, OUTPUT]),
        },
    );
}

fn smelt(game: &Game, input: &ItemStack) -> Option<ItemStack> {
    let one = Stack {
        count: 1,
        ..game.stack(input)
    };
    game.engine(&game.smelt(&one)?)
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut burn = machine::get::<i32>(&entity.nbt, BURN).unwrap_or(0);
    let mut total = machine::get::<i32>(&entity.nbt, TOTAL).unwrap_or(0);
    let mut cook = machine::get::<i32>(&entity.nbt, COOK).unwrap_or(0);
    let mut items = entity.items.clone();
    items.resize(SLOTS, None);
    let made = items[INPUT].as_ref().and_then(|input| smelt(game, input));
    let room = match (&items[OUTPUT], &made) {
        (_, None) => false,
        (None, Some(_)) => true,
        (Some(current), Some(out)) => {
            current.item() == out.item() && game.stack(current).count < STACK_LIMIT
        }
    };
    let working = room && made.is_some();
    burn = (burn - 1).max(0);
    if burn == 0
        && working
        && let Some(fuel) = items[FUEL].clone()
    {
        let time = game.host.item_burn_time(fuel.item()).unwrap_or(0);
        if time > 0 {
            burn = time;
            total = time;
            items[FUEL] = fuel.shrink(1);
        }
    }
    cook = if burn > 0 && working { cook + 1 } else { 0 };
    if working && cook >= COOK_TICKS {
        cook = 0;
        if let (Some(input), Some(out)) = (items[INPUT].clone(), made) {
            items[INPUT] = input.shrink(1);
            items[OUTPUT] = match items[OUTPUT].clone() {
                None => Some(out),
                Some(current) => {
                    let count = game.stack(&current).count;
                    game.engine(&Stack {
                        count: count + 1,
                        ..game.stack(&current)
                    })
                }
            };
        }
    }
    let lit = burn > 0;
    let on = if lit { "true" } else { "false" };
    if game.native_block_property(pos, "lit").as_deref() != Some(on) {
        game.native_set_block_property(pos, "lit", on);
    }
    let flame = if total > 0 { burn * 14 / total } else { 0 };
    entity.items = items;
    machine::put(&mut entity.nbt, BURN, &burn);
    machine::put(&mut entity.nbt, TOTAL, &total);
    machine::put(&mut entity.nbt, COOK, &cook);
    entity.data = vec![flame, cook * 24 / COOK_TICKS, i32::from(lit)];
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_block(pos) != BLOCK {
        return;
    }
    for (index, slot) in game.item_slots(pos).into_iter().enumerate() {
        let Some(item) = slot else {
            continue;
        };
        let stack = game.stack(&item);
        game.set_item_slot(pos, index as u32, None);
        game.pop_resource(pos, stack);
    }
}

struct Furnace;

#[mod_api::horizon_part]
impl BlockPart for Furnace {}

#[mod_api::horizon_part]
impl BlockEntityPart for Furnace {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(&mut *host) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(&mut game, event.pos, &mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: 176.0,
            height: 166.0,
            slots: vec![Some([56.0, 17.0]), Some([56.0, 53.0]), Some([116.0, 35.0])],
            inventory_x: 8.0,
            inventory_y: 84.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let at = |i: usize| event.data.get(i).copied().unwrap_or(0);
        let (flame, arrow) = (at(0) as f32, at(1) as f32);
        let mut page = Page::new(event.draw, event.origin, TEXTURE, [176.0, 166.0]);
        page.part([0.0, 0.0], [0.0, 0.0], [176.0, 166.0]);
        if flame > 0.0 {
            page.part(
                [56.0, 36.0 + 14.0 - flame],
                [176.0, 14.0 - flame],
                [14.0, flame],
            );
        }
        page.part([79.0, 35.0], [176.0, 14.0], [arrow, 16.0]);
        page.text("Furnace Slab", [8.0, 6.0], LABEL);
        page.text("Inventory", [8.0, 74.0], LABEL);
    }
}
