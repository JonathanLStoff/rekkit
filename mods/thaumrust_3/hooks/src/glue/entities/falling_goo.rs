use mod_api::*;
use std::sync::{Arc, Mutex, PoisonError};

pub const FALLING_GOO: &str = "thaumrust_3:falling_flux_goo";
const GOO: &str = "thaumrust_3:flux_goo";
const LAYERS: &str = "layers";
const FULL: u8 = 8;

const SIZE: f64 = 0.5;
const MIDDLE: f64 = SIZE / 2.0;
const GRAVITY: f64 = 0.04;
const DRAG: f64 = 0.98;

const WEB: f64 = 0.05;
const LIFETIME: i32 = 300;

const MAY_LEAVE: i32 = 100;

const ENGINE_GRAVITY: f64 = 0.03;
const ENGINE_DRAG: f64 = 0.99;
const ENGINE_WATER_DRAG: f64 = 0.8;

const ASTRAY: f64 = 1.0e-3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Fall {
    ticks: i32,
    speed: f64,
    in_web: bool,
    start: [i32; 3],

    at: [f64; 3],
}

static FALL: AttachmentType<Fall> = AttachmentType {
    namespace: "thaumrust_3",
    name: "falling_flux_goo",
    default: Fall::default,
    codec: None,
    copy_on_death: false,
    sync: false,
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell {
    Goo(u8),

    Open,
    Web,

    Moving,
    Other,
}

impl Cell {
    fn of(block: &str, layers: Option<u8>) -> Self {
        match block {
            GOO => Self::Goo(layers.unwrap_or(1).clamp(1, FULL)),
            "minecraft:air"
            | "minecraft:cave_air"
            | "minecraft:void_air"
            | "minecraft:fire"
            | "minecraft:soul_fire"
            | "minecraft:water"
            | "minecraft:bubble_column"
            | "minecraft:lava" => Self::Open,
            "minecraft:cobweb" => Self::Web,
            "minecraft:moving_piston" => Self::Moving,
            _ => Self::Other,
        }
    }

    fn takes_a_layer(self) -> bool {
        matches!(self, Self::Goo(layers) if layers < FULL)
    }

    fn lets_goo_in(self) -> bool {
        self == Self::Open || self.takes_a_layer()
    }
}

impl Fall {
    fn step(&mut self) -> f64 {
        self.ticks += 1;
        self.speed -= GRAVITY;
        if std::mem::take(&mut self.in_web) {
            let step = self.speed * WEB;
            self.speed = 0.0;
            return step;
        }
        self.speed
    }

    fn slow(&mut self, touched: &[Cell]) {
        for cell in touched {
            match cell {
                Cell::Goo(layers) => self.speed *= 1.0 - 0.1 * f64::from(layers - 1),
                Cell::Web => self.in_web = true,
                _ => {}
            }
        }
        self.speed *= DRAG;
    }

    fn is_over(&self, y: i32, bottom: i32, top: i32) -> bool {
        self.ticks > LIFETIME || self.ticks > MAY_LEAVE && !(bottom..=top).contains(&y)
    }
}

fn lands(on_ground: bool, here: Cell, below: Cell) -> bool {
    on_ground || here.takes_a_layer() || below == Cell::Goo(FULL)
}

fn landed(here: Cell, below: Cell) -> Option<u8> {
    match here {
        Cell::Goo(layers) if layers < FULL => Some(layers + 1),
        Cell::Goo(_) => below.lets_goo_in().then_some(FULL),
        _ => below.lets_goo_in().then_some(1),
    }
}

fn sweep(at: [f64; 3], dy: f64, blocks: &[[f64; 6]]) -> f64 {
    if dy >= 0.0 {
        return dy;
    }
    let [x, y, z] = at;
    let beside = |from: f64, to: f64, middle: f64| from < middle + MIDDLE && to > middle - MIDDLE;
    let under = blocks
        .iter()
        .filter(|b| beside(b[0], b[3], x) && beside(b[2], b[5], z) && b[4] <= y + 1.0e-7);
    under.fold(dy, |step, block| step.max(block[4] - y).min(0.0))
}

fn for_engine(step: f64, wet: bool) -> f64 {
    let drag = if wet { ENGINE_WATER_DRAG } else { ENGINE_DRAG };
    step / drag + ENGINE_GRAVITY
}

fn floor(value: f64) -> i32 {
    value.floor() as i32
}

fn cell_of([x, y, z]: [f64; 3]) -> [i32; 3] {
    [floor(x), floor(y + MIDDLE), floor(z)]
}

fn cells(at: [f64; 3], low: f64, high: f64) -> Vec<[i32; 3]> {
    let span = |middle: f64| floor(middle - MIDDLE + 0.001)..=floor(middle + MIDDLE - 0.001);
    let mut cells = Vec::new();
    for y in floor(low)..=floor(high) {
        for x in span(at[0]) {
            cells.extend(span(at[2]).map(|z| [x, y, z]));
        }
    }
    cells
}

fn drop_point([x, y, z]: [i32; 3], [east, south]: [f32; 2]) -> [f64; 3] {
    let off = |draw: f32| 0.3 + f64::from(draw) * 0.4;
    [
        f64::from(x) + off(east),
        f64::from(y),
        f64::from(z) + off(south),
    ]
}

pub fn drop_goo(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<EntityRef> {
    let draws = level.with_random(host, |r| [r.next_float(), r.next_float()])?;
    let dimension = level.dimension().id(&*host)?;
    let at = drop_point(pos, draws);
    let id = host.summon(&dimension, FALLING_GOO, at, Compound::default())?;
    host.entity(id)
}

pub fn can_fall_into(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    look(host, level, pos).lets_goo_in()
}

fn look(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Cell {
    let Some(block) = level.block(host, pos) else {
        return Cell::Other;
    };
    let layers = level.block_property(host, pos, LAYERS);
    Cell::of(&block.id(host), layers.and_then(|n| n.parse().ok()))
}

fn set_layers(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], layers: u8) {
    let name = if layers == 0 { "minecraft:air" } else { GOO };
    let mut nbt = Compound::default();
    nbt.insert("Name".into(), Tag::String(name.into()));
    if layers > 0 {
        let count = Tag::String(layers.to_string().as_str().into());
        let properties = [(LAYERS.into(), count)].into();
        nbt.insert("Properties".into(), Tag::Compound(properties));
    }
    let Some(state) = host.block_state_from_nbt(&nbt) else {
        log::error!("no block state for {layers} layers of {GOO}");
        return;
    };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    if let Err(error) = level.set_block(host, pos, state, flags) {
        log::error!("flux goo at {pos:?} is not set: {error:?}");
    }
}

fn boxes(host: &dyn ServerHost, level: LevelRef, at: [f64; 3], dy: f64) -> Vec<[f64; 6]> {
    let mut found = Vec::new();
    for pos in cells(at, at[1] + dy - 1.0, at[1]) {
        let Some(state) = level.block_state(host, pos) else {
            continue;
        };
        let shape = level.block_shape(host, state, pos, BlockShapeKind::Collision);
        let corner = pos.map(f64::from);
        let placed = |b: [f64; 6]| std::array::from_fn(|i| b[i] + corner[i % 3]);
        found.extend(shape.unwrap_or_default().into_iter().map(placed));
    }
    found
}

pub fn impact(event: &ProjectileImpactEvent<'_>) -> bool {
    event.kind == FALLING_GOO
}

pub fn tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) -> bool {
    if event.kind != FALLING_GOO {
        return false;
    }
    let (Some(level), Some(entity)) = (host.level(event.dimension), host.entity(event.entity))
    else {
        return false;
    };
    let Some(real) = entity.position(&*host) else {
        return false;
    };
    let holder = Holder::Entity(entity.id());
    let known = FALL.get_existing(host, holder).ok().flatten();
    let mut fall = known.unwrap_or_else(|| Fall {
        start: cell_of(real),
        at: real,
        ..Fall::default()
    });
    let at = fall.at;
    if (0..3).any(|i| (at[i] - real[i]).abs() > ASTRAY) {
        entity.teleport_to(host, at, None);
    }

    let wanted = fall.step();
    let step = sweep(at, wanted, &boxes(&*host, level, at, wanted));
    let on_ground = step > wanted;
    if on_ground {
        fall.speed = 0.0;
    }
    let to = [at[0], at[1] + step, at[2]];
    let touched = cells(to, to[1] + 0.001, to[1] + SIZE - 0.001);
    let touched: Vec<Cell> = touched
        .into_iter()
        .map(|pos| look(&*host, level, pos))
        .collect();
    fall.slow(&touched);

    let pos = cell_of(to);
    let here = look(&*host, level, pos);
    if fall.ticks == 1 {
        let Cell::Goo(layers) = here else {
            entity.discard(host);
            return true;
        };
        set_layers(host, level, pos, layers - 1);
    } else if pos != fall.start {
        let under = look(&*host, level, [pos[0], pos[1] - 1, pos[2]]);
        if lands(on_ground, here, under) {
            if here != Cell::Moving {
                entity.discard(host);
                if let Some(layers) = landed(here, under) {
                    set_layers(host, level, pos, layers);
                }
                return true;
            }
            fall.speed *= -0.5;
        }
    }

    let shape = level.dimension_shape(&*host);
    let (bottom, top) = shape.map_or((i32::MIN, i32::MAX), |s| (s.min_y, s.min_y + s.height));
    if fall.is_over(pos[1], bottom, top) {
        entity.discard(host);
        return true;
    }
    fall.at = to;
    let wet = entity.is_in_water(&*host).unwrap_or(false);
    entity.set_velocity(host, [0.0, for_engine(step, wet), 0.0]);
    if let Err(error) = FALL.set(host, holder, fall) {
        log::error!("falling flux goo cannot keep its state: {error:?}");
        entity.discard(host);
        return true;
    }
    false
}

const MODEL: &str = "thaumrust_3:block/falling_flux_goo";
const YAW: &str = "thaumrust_3:camera_yaw";
const PITCH: &str = "thaumrust_3:camera_pitch";

const COLOR: u32 = 0xCCFF_FFFF;

const SQUARE: f32 = 0.8;

static GOO_MODEL: Mutex<Option<ModelRef>> = Mutex::new(None);

pub fn models(event: &mut StandaloneModelsEvent<'_>) {
    event.models.push(MODEL.into());
}

pub fn models_baked(host: &dyn ClientHost) {
    let model = Identifier::parse(MODEL)
        .ok()
        .and_then(|id| host.render_assets().model(&id).ok());
    if model.is_none() {
        log::warn!("no model {MODEL}: falling flux goo is not drawn");
    }
    *GOO_MODEL.lock().unwrap_or_else(PoisonError::into_inner) = model;
}

pub fn renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event
        .renderers
        .register(FALLING_GOO.into(), Arc::new(Square));
}

pub fn render_states(event: &mut RegisterEntityRenderStateModifiersEvent<'_>) {
    event
        .modifiers
        .register(FALLING_GOO.into(), Arc::new(Facing));
}

struct Facing;

impl EntityRenderStateModifier for Facing {
    fn modify(
        &self,
        host: &dyn ClientHost,
        _entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        if let Some(camera) = host.camera() {
            values.set(YAW, Tag::Double(f64::from(camera.yaw).to_bits()));
            values.set(PITCH, Tag::Double(f64::from(camera.pitch).to_bits()));
        }
        Ok(())
    }
}

struct Square;

impl EntityRenderer for Square {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(model) = *GOO_MODEL.lock().unwrap_or_else(PoisonError::into_inner) else {
            return Ok(());
        };
        let angle = |key: &str| match entity.values.get(key) {
            Some(Tag::Double(bits)) => f64::from_bits(*bits) as f32,
            _ => 0.0,
        };
        draw.translate([0.0, MIDDLE as f32, 0.0]);
        draw.rotate_about([0.0, 1.0, 0.0], 180.0 - angle(YAW), [0.0; 3]);
        draw.rotate_about([1.0, 0.0, 0.0], -angle(PITCH), [0.0; 3]);
        draw.scale([SQUARE; 3]);
        draw.translate([-0.5, -0.5, -0.5]);
        let options = TerrainModelOptions::default().with_shade(TerrainShade::Off);

        let _ = draw.terrain_model_colored(model, options, COLOR);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STONE: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];

    #[test]
    fn goo_falls_into_air_fire_water_lava_and_goo_with_room() {
        for block in ["air", "fire", "water", "lava"] {
            assert!(Cell::of(&format!("minecraft:{block}"), None).lets_goo_in());
        }
        assert!(Cell::of(GOO, Some(7)).lets_goo_in());
        assert!(!Cell::of(GOO, Some(8)).lets_goo_in());
        for block in ["stone", "cobweb", "short_grass", "moving_piston"] {
            assert!(!Cell::of(&format!("minecraft:{block}"), None).lets_goo_in());
        }
    }

    #[test]
    fn a_layer_adds_to_goo_up_to_eight() {
        assert_eq!(landed(Cell::Goo(1), Cell::Other), Some(2));
        assert_eq!(landed(Cell::Goo(7), Cell::Other), Some(8));
        assert_eq!(landed(Cell::Goo(8), Cell::Other), None);
        assert_eq!(landed(Cell::Goo(8), Cell::Open), Some(8));
    }

    #[test]
    fn a_layer_is_new_goo_only_above_a_cell_goo_falls_into() {
        assert_eq!(landed(Cell::Open, Cell::Other), None);
        assert_eq!(landed(Cell::Open, Cell::Goo(8)), None);
        assert_eq!(landed(Cell::Open, Cell::Goo(3)), Some(1));
        assert_eq!(landed(Cell::Other, Cell::Open), Some(1));
    }

    #[test]
    fn it_lands_on_ground_in_goo_with_room_and_on_full_goo() {
        assert!(lands(true, Cell::Open, Cell::Other));
        assert!(lands(false, Cell::Goo(7), Cell::Other));
        assert!(lands(false, Cell::Open, Cell::Goo(8)));
        assert!(!lands(false, Cell::Open, Cell::Goo(7)));
        assert!(!lands(false, Cell::Goo(8), Cell::Open));
    }

    #[test]
    fn it_falls_by_gravity_then_drag() {
        let mut fall = Fall::default();
        assert_eq!(fall.step(), -0.04);
        fall.slow(&[Cell::Open]);
        assert!((fall.step() + 0.0792).abs() < 1.0e-9);
    }

    #[test]
    fn full_goo_slows_it_to_three_tenths_and_one_layer_not_at_all() {
        let slowed = |layers| {
            let mut fall = Fall {
                speed: -1.0,
                ..Fall::default()
            };
            fall.slow(&[Cell::Goo(layers)]);
            fall.speed
        };
        assert!((slowed(8) + 0.3 * DRAG).abs() < 1.0e-9);
        assert_eq!(slowed(1), -DRAG);
    }

    #[test]
    fn a_cobweb_holds_it_for_longer_than_it_lives() {
        let mut fall = Fall::default();
        fall.slow(&[Cell::Web]);
        let mut fallen = 0.0;
        while !fall.is_over(5, 0, 256) {
            fallen += fall.step();
            fall.slow(&[Cell::Web]);
        }
        assert_eq!(fall.ticks, 301);
        assert!(fallen > -0.7, "{fallen}");
    }

    #[test]
    fn out_of_the_world_it_goes_after_a_hundred_ticks() {
        let at = |ticks| Fall {
            ticks,
            ..Fall::default()
        };
        assert!(!at(100).is_over(-65, -64, 320));
        assert!(at(101).is_over(-65, -64, 320));
        assert!(!at(300).is_over(5, -64, 320));
        assert!(at(301).is_over(5, -64, 320));
    }

    #[test]
    fn a_step_stops_on_the_block_under_it_only() {
        assert_eq!(sweep([0.5, 1.5, 0.5], -1.0, &[STONE]), -0.5);
        assert_eq!(sweep([0.5, 1.0, 0.5], -1.0, &[STONE]), 0.0);
        assert_eq!(sweep([0.5, 1.5, 0.5], -0.25, &[STONE]), -0.25);
        assert_eq!(sweep([1.5, 1.5, 0.5], -1.0, &[STONE]), -1.0);

        assert_eq!(sweep([0.5, 0.5, 0.5], -1.0, &[STONE]), -1.0);
    }

    #[test]
    fn the_engine_makes_the_step_it_is_given() {
        for (wet, drag) in [(false, 0.99), (true, 0.8)] {
            for step in [-0.04, -1.5, 0.0] {
                let moved = (for_engine(step, wet) - 0.03) * drag;
                assert!((moved - step).abs() < 1.0e-9);
            }
        }
    }

    #[test]
    fn it_is_drawn_as_one_blended_square_with_its_own_sprite() {
        let model = include_str!(
            "../../../../content/assets/thaumrust_3/models/block/falling_flux_goo.json"
        );
        let model: ::serde_json::Value = ::serde_json::from_str(model).unwrap();
        let goo = &model["textures"]["goo"];
        assert_eq!(goo["sprite"], "thaumrust_3:block/falling_flux_goo");
        assert_eq!(goo["force_translucent"], true);
        let elements = model["elements"].as_array().unwrap();
        assert_eq!(elements.len(), 1);
        assert_eq!(elements[0]["from"][2], elements[0]["to"][2]);
        let faces = elements[0]["faces"].as_object().unwrap();
        assert!(faces.keys().eq(["south"]));
    }

    #[test]
    fn a_drop_starts_in_its_own_column() {
        for draws in [[0.0, 0.0], [1.0, 1.0]] {
            let at = drop_point([3, -2, -7], draws);
            assert_eq!(cell_of(at), [3, -2, -7]);
            assert_eq!(cells(at, at[1], at[1] + 0.4), [[3, -2, -7]]);
        }
    }
}
