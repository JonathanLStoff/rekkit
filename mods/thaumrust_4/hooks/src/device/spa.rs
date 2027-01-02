use crate::essentia;
use mod_api::*;
use rekkit_hooks::game::{Game, Stack};
use rekkit_hooks::machine;
use rekkit_hooks::page::{LABEL, Page};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const BLOCK: &str = "thaumrust_4:arcane_spa";
const TEXTURE: &str = "thaumrust_4:gui/gui_arcane_spa";
const KEY: &str = "spa";
const WATER: &str = "minecraft:water";
const AIR: &str = "minecraft:air";
const CAVE_AIR: &str = "minecraft:cave_air";
const LAVA: &str = "minecraft:lava";
const PURIFYING: &str = "thaumrust_4:purifying_fluid";
const SALTS: &str = "thaumrust_4:purifying_bath_salts";
const PERIOD: i64 = 40;
const NEED: u32 = 1000;
const TANK: u32 = 5000;
const SIZE: [f32; 2] = [176.0, 166.0];
const SLOT: [f32; 2] = [80.0, 40.0];
const MODE: i32 = 1;
const MODE_BOX: [f32; 4] = [98.0, 18.0, 60.0, 20.0];
const GAUGE: [f32; 4] = [40.0, 16.0, 16.0, 48.0];
const GAUGE_FILL: u32 = 0xFF_4A_9C_E0;
const DATA_LEVEL: usize = 0;
const DATA_MIX: usize = 1;

static SALT: OnceLock<ItemKey> = OnceLock::new();

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct Spa {
    mix: bool,
}

impl Default for Spa {
    fn default() -> Self {
        Self { mix: true }
    }
}

pub struct SpaPart;

#[mod_api::horizon_part]
impl BlockPart for SpaPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for SpaPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == BLOCK {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.native_block(pos) != BLOCK
            || game.game_time() % PERIOD != 0
            || game.native_neighbor_signal(pos) > 0
        {
            return;
        }
        let spa: Spa = machine::get(&event.entity.nbt, KEY).unwrap_or_default();
        let mut tank = machine::tank(&event.entity.nbt, 0, TANK);
        let fluid = tank.fluid_id().unwrap_or_default().to_owned();
        if run(
            &mut game,
            pos,
            spa.mix,
            &fluid,
            tank.amount_mb(),
            &mut event.entity.items[0],
        ) {
            tank.drain(NEED, true);
        }
        machine::set_tanks(&mut event.entity.nbt, &[&tank]);
        event.entity.data = vec![tank.amount_mb() as i32, i32::from(spa.mix)];
    }

    fn menu_button(&self, _: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if event.context.id == MODE {
            let mut spa: Spa = machine::get(&event.entity.nbt, KEY).unwrap_or_default();
            spa.mix = !spa.mix;
            machine::put(&mut event.entity.nbt, KEY, &spa);
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen())
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        click(event)
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        draw(event);
    }
}

struct SlotRules;

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        if event.slot == 0 {
            event.may_place &= SALT.get().is_some_and(|salt| *salt == event.stack.item());
        }
    }
}

fn replaceable(block: &str) -> bool {
    matches!(
        block,
        AIR | CAVE_AIR
            | WATER
            | LAVA
            | "minecraft:short_grass"
            | "minecraft:tall_grass"
            | "minecraft:fern"
    )
}

fn run(
    game: &mut Game<'_>,
    pos: [i32; 3],
    mix: bool,
    fluid: &str,
    have: u32,
    slot: &mut Option<ItemStack>,
) -> bool {
    let above = [pos[0], pos[1] + 1, pos[2]];
    let salt = slot
        .as_ref()
        .map(|s| game.stack(s))
        .filter(|s| s.item == SALTS && s.count > 0);
    if have < NEED || fluid.is_empty() {
        return false;
    }
    let target = if mix {
        if game.native_block(above) != WATER
            || game.native_block_property(above, "level") != Some("0".into())
            || salt.is_none()
        {
            return false;
        }
        PURIFYING.to_string()
    } else {
        fluid.to_string()
    };
    let source = game.native_block(above) == target
        && game.native_block_property(above, "level") == Some("0".into());
    let spot = if source {
        let mut found = None;
        'scan: for dx in -2..=2 {
            for dz in -2..=2 {
                let at = [pos[0] + dx, pos[1] + 1, pos[2] + dz];
                if replaceable(&game.native_block(at)) {
                    found = Some(at);
                    break 'scan;
                }
            }
        }
        found
    } else if replaceable(&game.native_block(above)) {
        Some(above)
    } else {
        None
    };
    let Some(at) = spot else {
        return false;
    };
    game.set_block_with(at, target.as_str(), &[("level", "0")]);
    if let Some(salt) = salt.filter(|_| mix) {
        let left = salt.count - 1;
        let next = (left > 0).then_some(Stack {
            count: left,
            ..salt
        });
        *slot = next.and_then(|s| game.engine(&s));
    }
    true
}

fn inside(at: [f32; 2], [x, y, w, h]: [f32; 4]) -> bool {
    at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h
}

fn click(event: &mut ScreenClickEvent<'_>) -> Option<i32> {
    inside(event.at, MODE_BOX).then_some(MODE)
}

fn screen() -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: [SLOT].into_iter().map(Some).collect(),
        inventory_x: 8.0,
        inventory_y: 84.0,
        own_labels: true,
        ..Screen::default()
    }
}

fn draw(event: &mut ScreenDrawV2Event<'_>) {
    let data = |i: usize| event.data.get(i).copied().unwrap_or(0);
    let mut page = Page::new(event.draw, event.origin, TEXTURE, SIZE);
    page.text("Arcane Spa", [8.0, 6.0], LABEL);
    let level = data(DATA_LEVEL).clamp(0, TANK as i32) as f32;
    let fill = GAUGE[3] * level / TANK as f32;
    if fill > 0.0 {
        page.fill(
            [GAUGE[0], GAUGE[1] + GAUGE[3] - fill, GAUGE[2], fill],
            GAUGE_FILL,
        );
    }
    let label = if data(DATA_MIX) == 1 {
        "Mix: on"
    } else {
        "Mix: off"
    };
    page.button(MODE_BOX, label);
}

fn container() -> ModContainer {
    ModContainer {
        slots: 1,
        menu: Some(BLOCK.into()),
        inputs: vec![0],
        outputs: vec![0],
        faces: std::array::from_fn(|_| vec![0]),
    }
}

pub fn right_click(mut game: Game<'_>, event: &mut RightClickBlockEvent<'_>) {
    let pos = event.click.pos;
    if game.native_block(pos) != BLOCK {
        return;
    }
    if game.item_slot(pos, 0).is_some() {
        return;
    }
    let Some(held) = game.held().cloned() else {
        return;
    };
    if held.item != SALTS {
        return;
    }
    let Some(item) = game.engine(&held) else {
        return;
    };
    if game.set_item_slot(pos, 0, Some(item)) {
        game.consume_held();
        essentia::cancel(event);
    }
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

pub fn register(r: &mut dyn Registrar) {
    let _ = SALT.set(r.item_key(SALTS));
    r.menu_part(BLOCK, SlotRules);
    let entity = r
        .block_entity_type("arcane_spa")
        .blocks(&["arcane_spa"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, SpaPart) {
        log::error!("thaumrust_4 arcane spa: {error:?}");
    }
    let block = r.block_key(BLOCK);
    r.block_container(&block, container());
}
