//! The turtle's block, item and screen. What it does in the world is in `turtle_acts`, its computer in `computers`.

use super::computers::{self, beside, named};
use super::screen;
use cc::turtle::{Motion, Pair, SLOTS, TIME, Turtle, title, upgrade};
use mod_api::*;
use rekkit_hooks::model_box::{ModelBox, Quad};
use rekkit_hooks::page::Page;
use rekkit_hooks::{Entity, Game, bridge, machine};
use std::collections::HashMap;
use std::sync::OnceLock;

pub const TURTLE: &str = "computercraft:turtle";
pub static ITEM: OnceLock<ItemKey> = OnceLock::new();
/// The turtle's part of its block's data.
pub const STATE: &str = "turtle";
const MENU: usize = 18;
const SIZE: [f32; 2] = [254.0, 217.0];
/// The item's data next to the computer's.
const LEFT: &str = "left";
const RIGHT: &str = "right";
const FUEL: &str = "fuel";
const SKIN: &str = "computercraft:block/turtle";
/// `ModelTurtle`.
const BODY: [ModelBox; 2] = [
    ModelBox::new([2.0, 2.0, 3.0], [12.0, 12.0, 11.0], [0.0, 0.0]),
    ModelBox::new([3.0, 6.0, 1.0], [10.0, 7.0, 2.0], [35.0, 0.0]),
];

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type("turtle").blocks(&["turtle"]).build();
    if let Err(error) = r.block_entity_part(&entity, Block) {
        log::error!("{TURTLE}: {error:?}");
    }
    let _ = ITEM.set(r.item_key(TURTLE));
    let block = r.block_key(TURTLE);
    let all: Vec<usize> = (0..SLOTS).collect();
    let container = ModContainer {
        slots: MENU,
        menu: Some("computercraft:generic_9x2".into()),
        inputs: all.clone(),
        outputs: all.clone(),
        faces: std::array::from_fn(|_| all.clone()),
    };
    r.block_container(&block, container);
}

/// What a turtle's item remembers.
#[derive(Default)]
pub struct Memory {
    pub id: Option<u32>,
    pub label: Option<String>,
    pub sides: Pair,
    pub fuel: u32,
}

impl Memory {
    pub fn of(stack: &ItemStack) -> Self {
        let data = bridge::custom_data(stack);
        let side = |key| data.get(key).and_then(|name| upgrade(name));
        Self {
            id: data.get(computers::ID).and_then(|id| id.parse().ok()),
            label: data.get(computers::LABEL).cloned(),
            sides: [side(LEFT), side(RIGHT)],
            fuel: data.get(FUEL).and_then(|n| n.parse().ok()).unwrap_or(0),
        }
    }

    /// Puts it on a plain turtle.
    pub fn write(&self, stack: &mut ItemStack) {
        let name = |i: usize| self.sides[i].map_or("", |u: &cc::turtle::Upgrade| u.name);
        let mut data = HashMap::new();
        for (key, value) in [(LEFT, name(0)), (RIGHT, name(1))] {
            if !value.is_empty() {
                data.insert(key.to_string(), value.to_string());
            }
        }
        if let Some(id) = self.id {
            data.insert(computers::ID.into(), id.to_string());
            if self.fuel > 0 {
                data.insert(FUEL.into(), self.fuel.to_string());
            }
        }
        if let Some(label) = &self.label {
            data.insert(computers::LABEL.into(), label.clone());
        }
        if data.is_empty() {
            return;
        }
        bridge::set_custom_data(stack, &data, self.label.as_deref());
        if self.sides == [None, None] {
            return;
        }
        // The item's model shows what is on it.
        let shown = [0, 1].map(|i| Tag::String(name(i).into()));
        let mut model = Compound::default();
        model.insert("strings".into(), Tag::List(shown.into()));
        let mut patch = Compound::default();
        patch.insert("minecraft:custom_model_data".into(), Tag::Compound(model));
        patch.insert(
            "minecraft:item_name".into(),
            Tag::String(title(self.sides).as_str().into()),
        );
        if let Err(error) = stack.apply_components(&patch) {
            log::error!("{TURTLE}: {error:?}");
        }
    }
}

/// The turtles with upgrades, behind the plain one.
pub fn creative(host: &dyn Host, items: &mut Vec<ItemStack>) {
    let Some(at) = items.iter().position(|s| s.item().id(host) == TURTLE) else {
        return;
    };
    let more = cc::turtle::catalogue()
        .into_iter()
        .skip(1)
        .filter_map(|sides| {
            let mut stack = ItemStack::new(items[at].item(), 1)?;
            let memory = Memory {
                sides,
                ..Memory::default()
            };
            memory.write(&mut stack);
            Some(stack)
        });
    let more: Vec<_> = more.collect();
    items.splice(at + 1..at + 1, more);
}

/// The way a turtle looks as its block is placed: where the player looks.
fn ahead(level: &dyn LevelHost, event: &StateForPlacementEvent<'_>) -> Option<BlockState> {
    let quarter = (event.context.yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3;
    let facing = ["south", "west", "north", "east"][quarter as usize];
    event
        .state
        .with(&level.block_states(), "facing", facing)
        .ok()
}

#[derive(Clone, Copy)]
struct Block;

#[mod_api::horizon_part]
impl BlockPart for Block {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(ahead(level, event))
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        computers::signal(level, event);
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(stack) = event.stack else { return };
        let memory = Memory::of(stack);
        let turtle = Turtle::new(memory.sides, memory.fuel);
        if let Some(mut game) = Game::new(host) {
            game.native_with_mod_block_entity(event.pos, |entity| {
                machine::put(&mut entity.nbt, STATE, &turtle);
            });
            computers::remember(&mut game, event.pos, memory.id, memory.label);
            game.sync(event.pos);
        }
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?;
        computers::open(&mut game, event.click.pos, player)?;
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Block {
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
        computers::run(&mut game, event.pos, &mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let turtle: Turtle = machine::get(&event.entity.nbt, STATE).unwrap_or_default();
        let mut sent = Compound::default();
        machine::put(&mut sent, STATE, &turtle.shown());
        Some(sent)
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some((event.slot as usize) < SLOTS)
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let place = |i: usize| [176.0 + (i % 4 * 18) as f32, 135.0 + (i / 4 * 18) as f32];
        let mut slots: Vec<_> = (0..SLOTS).map(|i| Some(place(i))).collect();
        slots.resize(MENU, None);
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots,
            inventory_x: 8.0,
            inventory_y: 135.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let level = host.client_session().client_level();
        let data = level
            .zip(event.pos)
            .and_then(|(level, pos)| host.block_entity(level, pos)?.data(host));
        let turtle: Turtle = data
            .and_then(|nbt| machine::get(&nbt, STATE))
            .unwrap_or_default();
        let mut page = Page::new(event.draw, event.origin, "computercraft:gui/turtle", SIZE);
        let [column, row] = [turtle.selected % 4, turtle.selected / 4].map(|n| f32::from(n) * 18.0);
        page.part([173.0 + column, 132.0 + row], [0.0, 217.0], [24.0, 24.0]);
        let at = [event.origin[0] + 8.0, event.origin[1] + 8.0];
        screen::inside(host, event.draw, at);
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        for i in 0..3 {
            event.bounds[i] -= 1.0;
            event.bounds[i + 3] += 1.0;
        }
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let turtle: Turtle = machine::get(&event.entity.nbt, STATE).unwrap_or_default();
        let state = host.block_state_string(event.state).unwrap_or_default();
        let facing = state.split_once("facing=").map(|(_, rest)| rest);
        let facing = facing.and_then(|f| f.split([',', ']']).next());
        let turn = match facing {
            Some("north") => 180.0,
            Some("west") => -90.0,
            Some("east") => 90.0,
            _ => 0.0,
        };
        draw(event.draw, turn, &turtle);
    }
}

/// `TileEntityTurtleRenderer`.
fn draw(draw: &mut dyn BlockEntityDrawContext, turn: f32, turtle: &Turtle) {
    let now = draw.game_time();
    let partial = draw.partial();
    // The part of the last motion that is still to come.
    let left = turtle.motion.map_or(0.0, |(_, from)| {
        (1.0 - ((now - from) as f32 + partial) / TIME as f32).clamp(0.0, 1.0)
    });
    let (mut turn, mut swing) = (turn, 0.0);
    draw.push();
    match turtle.motion.map(|(motion, _)| motion) {
        Some(Motion::Move(to)) => {
            let sides = ["down", "up", "north", "south", "west", "east"];
            let to = sides.get(to as usize).and_then(|side| named(side));
            let step = to.map_or([0; 3], |to| beside([0; 3], to));
            draw.translate(step.map(|n| -(n as f32) * left));
        }
        // Seen from above, a turn to the left is against the clock.
        Some(Motion::Left) => turn -= 90.0 * left,
        Some(Motion::Right) => turn += 90.0 * left,
        Some(Motion::Swing) => swing = 45.0 * ((1.0 - left) * std::f32::consts::PI).sin(),
        None => {}
    }
    draw.rotate_about([0.0, 1.0, 0.0], turn, [0.5; 3]);
    for (corners, uv) in BODY.iter().flat_map(ModelBox::quads) {
        draw.quad(SKIN, corners, uv, 0xFF_FFFF);
    }
    for (upgrade, right) in turtle.sides().into_iter().zip([false, true]) {
        let Some(upgrade) = upgrade else { continue };
        if upgrade.damage.is_none() {
            let sprite = format!("computercraft:block/turtle_{}", upgrade.name);
            for (corners, uv) in plate(right) {
                draw.quad(&sprite, corners, uv, 0xFF_FFFF);
            }
            continue;
        }
        let sprite = upgrade.item.replace(':', ":item/");
        draw.push();
        draw.rotate_about([1.0, 0.0, 0.0], swing, [0.5; 3]);
        for (corners, uv) in tool(if right { 1.0 } else { 14.0 } / 16.0) {
            draw.quad(&sprite, corners, uv, 0xFF_FFFF);
        }
        draw.pop();
    }
    draw.pop();
}

/// A tool's picture, a pixel thick, from `x` on: its top to the front and its right side up.
fn tool(x: f32) -> Vec<Quad> {
    let far = x + 1.0 / 16.0;
    // A place on the picture, in pixels.
    let at = |x: f32, u: f32, v: f32| [x, u / 16.0, 1.0 - v / 16.0];
    let mut quads = vec![
        (
            [
                at(far, 0.0, 0.0),
                at(far, 0.0, 16.0),
                at(far, 16.0, 16.0),
                at(far, 16.0, 0.0),
            ],
            [0.0, 0.0, 16.0, 16.0],
        ),
        (
            [
                at(x, 16.0, 0.0),
                at(x, 16.0, 16.0),
                at(x, 0.0, 16.0),
                at(x, 0.0, 0.0),
            ],
            [16.0, 0.0, 0.0, 16.0],
        ),
    ];
    for i in 0..16 {
        let (low, high) = (i as f32, i as f32 + 1.0);
        let column = [low, 0.0, high, 16.0];
        let row = [0.0, low, 16.0, high];
        quads.extend([
            (
                [
                    at(far, high, 0.0),
                    at(far, high, 16.0),
                    at(x, high, 16.0),
                    at(x, high, 0.0),
                ],
                column,
            ),
            (
                [
                    at(x, low, 0.0),
                    at(x, low, 16.0),
                    at(far, low, 16.0),
                    at(far, low, 0.0),
                ],
                column,
            ),
            (
                [
                    at(far, 0.0, low),
                    at(x, 0.0, low),
                    at(x, 16.0, low),
                    at(far, 16.0, low),
                ],
                row,
            ),
            (
                [
                    at(x, 0.0, high),
                    at(far, 0.0, high),
                    at(far, 16.0, high),
                    at(x, 16.0, high),
                ],
                row,
            ),
        ]);
    }
    quads
}

/// A peripheral: a flat box on the side, its picture outwards.
fn plate(right: bool) -> Vec<Quad> {
    // From the turtle's body outwards.
    let (near, far) = if right { (0.125, 0.0) } else { (0.875, 1.0) };
    let [y1, y2, z1, z2] = [0.25, 0.75, 0.281, 0.781];
    let front = [[far, y2, z2], [far, y1, z2], [far, y1, z1], [far, y2, z1]];
    let edge = |a: [f32; 2], b: [f32; 2]| {
        let quad = [
            [far, a[0], a[1]],
            [near, a[0], a[1]],
            [near, b[0], b[1]],
            [far, b[0], b[1]],
        ];
        (quad, [2.0, 13.0, 14.0, 16.0])
    };
    let mut quads = vec![
        (front, [2.0, 2.0, 14.0, 14.0]),
        edge([y2, z2], [y2, z1]),
        edge([y1, z1], [y1, z2]),
        edge([y1, z2], [y2, z2]),
        edge([y2, z1], [y1, z1]),
    ];
    if right {
        // Its mirror image faces the other way.
        for (corners, _) in &mut quads {
            corners.swap(0, 3);
            corners.swap(1, 2);
        }
    }
    quads
}
