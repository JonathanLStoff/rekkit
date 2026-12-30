//! The three lights (`BlockLight`): a signal mode, dimming and a colour, in one of nine shapes.
//! The boxes match gen_lights.py.

use std::collections::HashMap;
use std::sync::Arc;

use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, Stack, bridge, game, machine};
use serde::{Deserialize, Serialize};

use super::screens::inside;

const NS: &str = "thermal_rustpansion";
const LIGHTS: [&str; 3] = ["illuminator", "lamp_lumium_radiant", "lamp_lumium"];
const WHITE: u32 = 0xFF_FFFF;
/// The custom data entry the item keeps mode, dim and colour under, as JSON.
const KEPT: &str = "light";
const MODE_NAMES: [&str; 6] = [
    "Light on with a redstone signal",
    "Light off with a redstone signal",
    "Light as strong as the signal",
    "Light darker the stronger the signal",
    "Light always off",
    "Light always on",
];

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct Light {
    mode: u8,
    dim: bool,
    color: u32,
    modified: bool,
    /// The block's shape, kept here for the drop.
    style: u8,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            mode: 0,
            dim: false,
            color: WHITE,
            modified: false,
            style: 0,
        }
    }
}

fn load(nbt: &Compound) -> Light {
    machine::load(nbt).unwrap_or_default()
}

fn is_light(id: &str) -> bool {
    id.split_once(':')
        .is_some_and(|(space, name)| space == NS && LIGHTS.contains(&name))
}

/// The light a mode gives for a redstone signal.
fn level_of(mode: u8, signal: i32) -> i32 {
    match mode {
        0 => 15 * i32::from(signal > 0),
        1 => 15 * i32::from(signal == 0),
        2 => signal,
        3 => 15 - signal,
        5 => 15,
        _ => 0,
    }
}

/// The `level` property: the light given, or 16 and the shade when dimmed.
fn state_level(light: &Light, signal: i32) -> i32 {
    let level = level_of(light.mode, signal).clamp(0, 15);
    if light.dim { 16 + level / 3 } else { level }
}

/// `color` as the original shows it at a `level` property: times (10 + level / 3) / 15.
fn shown_color(color: u32, level: i32) -> u32 {
    let shade = if level <= 15 { level / 3 } else { level - 16 };
    let factor = (10 + shade.clamp(0, 5)) as u32;
    [16, 8, 0]
        .into_iter()
        .map(|shift| (((color >> shift) & 0xFF) * factor / 15) << shift)
        .sum()
}

/// The clicked face by the name of the `facing` it gives.
fn facing_of(face: Direction) -> &'static str {
    match face {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        _ => "east",
    }
}

/// The `facing` name of a clicked face's normal.
fn clicked(face: [i32; 3]) -> &'static str {
    match face {
        [0, -1, 0] => "down",
        [0, 1, 0] => "up",
        [0, 0, -1] => "north",
        [0, 0, 1] => "south",
        [-1, 0, 0] => "west",
        _ => "east",
    }
}

/// The multimeter's sneaking right click; false when `pos` is not one of the lights.
pub fn open_config(game: &mut Game, pos: [i32; 3], player: u128) -> bool {
    if !is_light(&game.native_block(pos)) {
        return false;
    }
    let Some(player) = game.host.player(player) else {
        return false;
    };
    game.open_menu(pos, player)
}

/// The wrench on a light: the full block steps its mode, a strip clicked on the face it lies along turns.
fn wrench(game: &mut Game, click: &BlockClick<'_>) {
    let pos = click.pos;
    match game.native_block_property(pos, "style").as_deref() {
        Some("0") => {
            let said = game.native_with_mod_block_entity(pos, |other| {
                let mut light = load(&other.nbt);
                light.mode = (light.mode + 1) % 6;
                machine::store(&mut other.nbt, &light);
                MODE_NAMES[usize::from(light.mode)]
            });
            if let Some(said) = said {
                game.native_chat(said);
            }
        }
        Some("4")
            if game.native_block_property(pos, "facing").as_deref()
                == Some(clicked(click.hit.face)) =>
        {
            let turned = game.native_block_property(pos, "turned").as_deref() == Some("true");
            game.native_set_block_property(pos, "turned", if turned { "false" } else { "true" });
        }
        _ => {}
    }
}

#[derive(Clone, Copy)]
struct LightBlock;

#[mod_api::horizon_part]
impl BlockPart for LightBlock {
    /// Against the clicked face; a strip also takes its turn from the player's yaw.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let turned = (event.context.yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 1 == 1;
        let state = event
            .state
            .with(&states, "facing", facing_of(event.context.face))
            .ok()?;
        state
            .with(&states, "turned", if turned { "true" } else { "false" })
            .ok()
            .map(Some)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if let Some(stack) = event.click.stack
            && event.click.hand == Hand::Main
        {
            let mut game = Game::new(host)?.with_player(event.click.player, Some(stack));
            if super::tools::wrenches(&game.item_id(stack.item())) && !game.is_sneaking() {
                wrench(&mut game, event.click);
                return game.answer();
            }
        }
        super::tools::tool_click(host, event.click)
    }

    /// Mode, dim and colour come back from the item.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let kept = event.stack.and_then(|stack| {
            bridge::custom_data(stack)
                .get(KEPT)
                .and_then(|text| ::serde_json::from_str::<Light>(text).ok())
        });
        let mut game = Game::at(host, event.level);
        let style = game
            .native_block_property(event.pos, "style")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        game.native_with_mod_block_entity(event.pos, |other| {
            let mut light = kept.unwrap_or_else(|| load(&other.nbt));
            light.style = style;
            machine::store(&mut other.nbt, &light);
        });
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for LightBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = Game::new(host).map(|game| game.level) else {
            return;
        };
        let pos = event.pos;
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        let mut light = load(&entity.nbt);
        let mut game = Game::at(host, level);
        if let Some(style) = game
            .native_block_property(pos, "style")
            .and_then(|s| s.parse().ok())
        {
            light.style = style;
        }
        let shown = state_level(&light, game.native_neighbor_signal(pos)).to_string();
        game.native_set_block_property(pos, "level", &shown);
        machine::store(&mut entity.nbt, &light);
        // Menu data is 16 bits a value, so the colour goes by channel.
        let [_, r, g, b] = light.color.to_be_bytes();
        entity.data = vec![
            i32::from(light.mode),
            i32::from(light.dim),
            i32::from(r),
            i32::from(g),
            i32::from(b),
            i32::from(light.modified),
        ];
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    /// One light in its shape, with its mode, dim and colour; the loot table is empty.
    fn pre_remove_side_effects(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if host.is_client_side() {
            return;
        }
        // One entity type per light, named as its block.
        let block = event.entity.id().to_string();
        let light = load(&event.entity.nbt);
        let item = Stack {
            item: block.clone(),
            count: 1,
            damage: 0,
            extra: None,
        };
        let Some(mut made) = game::known_key(&block).and_then(|key| game::build(key, &item)) else {
            log::error!("{block}: no item to drop");
            return;
        };
        if light.style != 0 {
            let mut shape = Compound::default();
            shape.insert(
                "style".into(),
                Tag::String(light.style.to_string().as_str().into()),
            );
            let mut patch = Compound::default();
            patch.insert("minecraft:block_state".into(), Tag::Compound(shape));
            if let Err(error) = made.apply_components(&patch) {
                log::error!("{block}: the shape was lost: {error:?}");
            }
        }
        if light.mode != 0 || light.dim || light.modified {
            let kept = Light { style: 0, ..light };
            if let Ok(text) = ::serde_json::to_string(&kept) {
                bridge::set_custom_data(
                    &mut made,
                    &HashMap::from([(KEPT.to_string(), text)]),
                    None,
                );
            }
        }
        event.drops.push(made);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            // The original's screen has no player slots.
            inventory_x: -9999.0,
            inventory_y: -9999.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        button_at(event.at)
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        paint(event.draw, event.origin, event.data);
    }

    /// A coloured light is its own box again, a hair larger, tinted.
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let light = load(&event.entity.nbt);
        if !light.modified || light.color == WHITE {
            return;
        }
        let Some(state) = host.block_state_string(event.state) else {
            return;
        };
        let property = |key: &str| {
            let (_, inside) = state.split_once('[')?;
            inside
                .trim_end_matches(']')
                .split(',')
                .find_map(|pair| pair.strip_prefix(key)?.strip_prefix('='))
        };
        let style: usize = property("style").and_then(|s| s.parse().ok()).unwrap_or(0);
        let facing = property("facing").unwrap_or("up");
        let turned = property("turned") == Some("true");
        let level = property("level").and_then(|s| s.parse().ok()).unwrap_or(0);
        let lamp = !state.starts_with("thermal_rustpansion:illuminator");
        let effect = if lamp {
            "thermal_rustpansion:block/lamp_effect"
        } else {
            "thermal_rustpansion:block/illuminator_effect"
        };
        let (from, to) = shape(style.min(8), facing, turned, event.draw);
        let tint = shown_color(light.color, level);
        cube(event.draw, from, to, effect, 0.032, tint);
        if !lamp {
            cube(
                event.draw,
                from,
                to,
                "thermal_rustpansion:block/illuminator_frame",
                0.064,
                WHITE,
            );
        }
    }
}

/// Boxes by style, lying on the floor, in texels.
const FLOOR: [[f32; 6]; 9] = [
    [0.0, 0.0, 0.0, 16.0, 16.0, 16.0],
    [1.0, 0.0, 1.0, 15.0, 2.0, 15.0],
    [6.0, 0.0, 6.0, 10.0, 2.0, 10.0],
    [5.0, 0.0, 5.0, 11.0, 7.0, 11.0],
    [6.0, 0.0, 0.0, 10.0, 2.0, 16.0],
    [7.0, 0.0, 7.0, 9.0, 10.0, 9.0],
    [6.0, 0.0, 4.0, 10.0, 2.0, 12.0],
    [6.0, 0.0, 6.0, 10.0, 16.0, 10.0],
    [0.0, 0.0, 0.0, 16.0, 8.0, 16.0],
];

/// The box to draw, turning the pose first for a torch on a wall.
fn shape(
    style: usize,
    facing: &str,
    turned: bool,
    draw: &mut dyn BlockEntityDrawContext,
) -> ([f32; 3], [f32; 3]) {
    let wall = match facing {
        "north" => Some(0),
        "east" => Some(1),
        "south" => Some(2),
        "west" => Some(3),
        _ => None,
    };
    if style == 5
        && let Some(quarters) = wall
    {
        draw.rotate_about([0.0, 1.0, 0.0], -90.0 * quarters as f32, [0.5; 3]);
        draw.rotate_about([1.0, 0.0, 0.0], -22.5, [0.5, 3.5 / 16.0, 1.0]);
        return ([7.0, 3.5, 15.0], [9.0, 13.5, 17.0]);
    }
    let [x0, y0, z0, x1, y1, z1] = FLOOR[style];
    let turn = |[x, y, z]: [f32; 3]| [16.0 - z, y, x];
    let place = |mut p: [f32; 3]| {
        if turned {
            p = turn(p);
        }
        let [x, y, z] = p;
        match (facing, wall) {
            ("down", _) => [x, 16.0 - y, 16.0 - z],
            (_, Some(quarters)) => (0..quarters).fold([x, z, 16.0 - y], |p, _| turn(p)),
            _ => p,
        }
    };
    let (a, b) = (place([x0, y0, z0]), place([x1, y1, z1]));
    (
        std::array::from_fn(|i| a[i].min(b[i])),
        std::array::from_fn(|i| a[i].max(b[i])),
    )
}

fn cube(
    draw: &mut dyn BlockEntityDrawContext,
    from: [f32; 3],
    to: [f32; 3],
    sprite: &str,
    grow: f32,
    tint: u32,
) {
    let faces = std::array::from_fn(|_| Some(CubeFace::new(sprite)));
    draw.cube(from.map(|v| v - grow), to.map(|v| v + grow), faces, tint);
}

/// Grey by the state's `level`; a colour is drawn over it by the block entity.
struct Shade;

impl BlockTintSource for Shade {
    fn color(&self, state: &BlockState, metadata: &dyn BlockMetadata) -> u32 {
        let level = state
            .property(metadata, "level")
            .ok()
            .flatten()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        0xFF00_0000 | shown_color(WHITE, level)
    }
}

/// For the mod's `register_block_tint_sources` hook.
pub fn register_tint(event: &mut RegisterBlockTintSourcesEvent<'_>) {
    event.sources.register(
        vec![TintLayer::Source(Arc::new(Shade))],
        LIGHTS.iter().map(|name| format!("{NS}:{name}")).collect(),
    );
}

const MENU: &str = "thermal_rustpansion:light";
const TEXTURE: &str = "thermal_rustpansion:gui/light";
const SIZE: [f32; 2] = [176.0, 100.0];
const MODE_RECT: [f32; 4] = [53.0, 26.0, 70.0, 12.0];
const RESET_RECT: [f32; 4] = [7.0, 22.0, 20.0, 20.0];
const DIM_RECT: [f32; 4] = [29.0, 22.0, 20.0, 20.0];
/// The left of the red, green and blue sliders.
const SLIDERS: [f32; 3] = [8.0, 63.0, 118.0];
const SLIDER_Y: f32 = 58.0;

/// Button ids: 0-5 a mode, 6 reset, 7 dim, 1000 * (channel + 1) + value a colour slider.
fn button_at(at: [f32; 2]) -> Option<i32> {
    if inside(MODE_RECT, at) {
        return Some((((at[0] - MODE_RECT[0]) / MODE_RECT[2] * 6.0) as i32).clamp(0, 5));
    }
    if inside(RESET_RECT, at) {
        return Some(6);
    }
    if inside(DIM_RECT, at) {
        return Some(7);
    }
    SLIDERS.iter().enumerate().find_map(|(channel, &x)| {
        inside([x, SLIDER_Y, 50.0, 12.0], at).then(|| {
            // The outer pixels are the ends.
            let value = ((at[0] - x - 1.0) / 48.0 * 255.0).round().clamp(0.0, 255.0);
            1000 * (channel as i32 + 1) + value as i32
        })
    })
}

fn paint(draw: &mut dyn DrawContext, origin: [f32; 2], data: &[i32]) {
    let value = |i: usize| data.get(i).copied().unwrap_or(0);
    let (mode, dim, modified) = (value(0).clamp(0, 5), value(1) != 0, value(5) != 0);
    let channel = |i: usize| {
        if modified {
            value(2 + i).clamp(0, 255)
        } else {
            255
        }
    };
    let mut page = Page::new(draw, origin, TEXTURE, SIZE);
    page.title("Light", SIZE[0], 6.0);
    // Reset is greyed out until a colour is set.
    page.part(
        [7.0, 22.0],
        [216.0, if modified { 0.0 } else { 40.0 }],
        [20.0, 20.0],
    );
    page.part(
        [29.0, 22.0],
        [if dim { 176.0 } else { 196.0 }, 0.0],
        [20.0, 20.0],
    );
    page.fill(MODE_RECT, 0xFF37_3737);
    page.fill(
        [MODE_RECT[0] + mode as f32 * 68.0 / 5.0, 26.0, 2.0, 12.0],
        0xFFFF_FFFF,
    );
    page.text(MODE_NAMES[mode as usize], [8.0, 45.0], LABEL);
    for (i, x) in SLIDERS.into_iter().enumerate() {
        let n = channel(i);
        let back = 0xFF40_4040 + ((n as u32 / 2) << (16 - 8 * i));
        page.fill([x, SLIDER_Y, 50.0, 12.0], back);
        page.fill(
            [x + n as f32 * 48.0 / 255.0, SLIDER_Y, 2.0, 12.0],
            0xFFFF_FFFF,
        );
        page.text(&n.to_string(), [x + 13.0, 74.0], LABEL);
    }
    let color = (channel(0) << 16 | channel(1) << 8 | channel(2)) as u32;
    page.sprite(
        "thermal_rustpansion:block/lamp_effect",
        [0.0, 0.0, 16.0, 16.0],
        [135.0, 24.0],
        Some(color),
    );
}

pub struct LightMenu;

#[mod_api::horizon_part]
impl MenuPart for LightMenu {
    /// The entity is out of the world during the call; the next tick shows the change.
    fn menu_button_click(&self, _: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let id = event.context.id;
        let Some(entity) = event.entity.as_deref_mut() else {
            return;
        };
        let mut light = load(&entity.nbt);
        match id {
            0..=5 => light.mode = id as u8,
            6 => {
                light.color = WHITE;
                light.modified = false;
            }
            7 => light.dim = !light.dim,
            1000..=3255 => {
                let shift = 16 - 8 * (id / 1000 - 1);
                let value = (id % 1000).min(255) as u32;
                light.color = light.color & !(0xFF << shift) | value << shift;
                light.modified = true;
            }
            _ => return,
        }
        machine::store(&mut entity.nbt, &light);
    }
}

pub fn register(r: &mut dyn Registrar) {
    for name in LIGHTS {
        let id = format!("{NS}:{name}");
        // The drop is built by key, which nothing else may have looked up yet.
        let item = r.item_key(&id);
        game::remember(&id, item);
        let block = r.block_key(&id);
        r.block_container(
            &block,
            ModContainer {
                slots: 1,
                // No face reaches the unused slot.
                faces: std::array::from_fn(|_| Vec::new()),
                inputs: Vec::new(),
                outputs: Vec::new(),
                menu: Some(MENU.into()),
            },
        );
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, LightBlock) {
            log::error!("{id}: {error:?}");
        }
    }
    r.menu_part(MENU, LightMenu);
}
