use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::chest_lid;
use rekkit_hooks::game::Stack;
use rekkit_hooks::page::Page;

const BLOCK: &str = "thaumrust_4:hungry_chest";
const EAT: &str = "minecraft:entity.generic.eat";
const CHEST: &str = "minecraft:textures/gui/container/shulker_box.png";
const SLOTS: usize = 27;
const COLUMNS: usize = 9;
const STACK_MAX: u32 = 64;
const SLOT_ORIGIN: [f32; 2] = [8.0, 18.0];
const PITCH: f32 = 18.0;
const PLAYER: [f32; 2] = [8.0, 84.0];
const WINDOW: [f32; 2] = [176.0, 166.0];
const COMPARATOR: &str = "Comparator";

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("hungry_chest")
        .blocks(&["hungry_chest"])
        .build();
    let block = r.block_key(BLOCK);
    if let Err(error) = r.block_entity_part(&entity, Hungry { block }) {
        log::error!("{BLOCK}: {error:?}");
    }
    let all = || (0..SLOTS).collect::<Vec<_>>();
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(BLOCK.into()),
            inputs: all(),
            outputs: all(),
            faces: std::array::from_fn(|_| all()),
        },
    );
}

fn room(game: &Game<'_>, pos: [i32; 3]) -> bool {
    game.item_slots(pos)
        .iter()
        .any(|s| s.as_ref().is_none_or(|s| game.stack(s).count < STACK_MAX))
}

fn insert(game: &mut Game<'_>, pos: [i32; 3], stack: &Stack) -> bool {
    let slots = game.item_slots(pos);
    let merge = slots.iter().position(|s| {
        s.as_ref().is_some_and(|s| {
            let held = game.stack(s);
            held.item == stack.item
                && held.damage == stack.damage
                && held.extra == stack.extra
                && held.count < STACK_MAX
        })
    });
    let Some(slot) = merge.or_else(|| slots.iter().position(Option::is_none)) else {
        return false;
    };
    let count = slots[slot].as_ref().map_or(0, |s| game.stack(s).count) + 1;
    let next = Stack {
        item: stack.item.clone(),
        count,
        damage: stack.damage,
        extra: stack.extra.clone(),
    };
    let Some(item) = game.engine(&next) else {
        return false;
    };
    game.set_item_slot(pos, slot as u32, Some(item))
}

pub fn dropped(host: &mut dyn ServerHost, event: &EntityTickPostEvent<'_>) {
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let (Some(level), Some(at_pos)) = (entity.level(host), entity.position(host)) else {
        return;
    };
    let pos = at_pos.map(|v| v.floor() as i32);
    let mut game = Game::at(host, level);
    if game.native_block(pos) != BLOCK || !room(&game, pos) {
        return;
    }
    let Some(mut stack) = game.lying(entity) else {
        return;
    };
    stack.count = 1;
    if !insert(&mut game, pos, &stack) {
        return;
    }
    game.take_from_entity(entity, || true);
    game.play_sound(
        EAT,
        [
            pos[0] as f64 + 0.5,
            pos[1] as f64 + 0.5,
            pos[2] as f64 + 0.5,
        ],
        0.25,
        1.0,
    );
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_block(pos) != BLOCK {
        return;
    }
    for item in game.item_slots(pos).into_iter().flatten() {
        let stack = game.stack(&item);
        game.pop_resource(pos, stack);
    }
}

fn level_of(game: &Game<'_>, items: &[Option<ItemStack>]) -> i32 {
    let total: u32 = items.iter().flatten().map(|s| game.stack(s).count).sum();
    if total == 0 {
        0
    } else {
        1 + (total as i32 * 14) / (SLOTS as i32 * STACK_MAX as i32)
    }
}

struct Hungry {
    block: BlockKey,
}

#[mod_api::horizon_part]
impl BlockPart for Hungry {
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        chest_lid::placed(level, event, self.block);
        Flow::Continue
    }

    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(chest_lid::facing(level, event))
    }

    fn has_analog_output(&self, _: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let BlockPos { x, y, z } = event.pos;
        let Some(nbt) = level.block_entity_data_at([x, y, z]) else {
            return;
        };
        event.output = match nbt.get(&COMPARATOR.into()) {
            Some(Tag::Int(v)) => *v,
            _ => 0,
        };
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Hungry {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(game) = Game::new(host) else {
            return;
        };
        let view = &mut *event.entity;
        let level = level_of(&game, &view.items);
        view.nbt.insert(COMPARATOR.into(), Tag::Int(level));
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let slots = (0..SLOTS)
            .map(|at| {
                Some([
                    SLOT_ORIGIN[0] + PITCH * (at % COLUMNS) as f32,
                    SLOT_ORIGIN[1] + PITCH * (at / COLUMNS) as f32,
                ])
            })
            .collect();
        Some(Screen {
            width: WINDOW[0],
            height: WINDOW[1],
            slots,
            inventory_x: PLAYER[0],
            inventory_y: PLAYER[1],
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        Page::new(event.draw, event.origin, CHEST, WINDOW);
    }
}
