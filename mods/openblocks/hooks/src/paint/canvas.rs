use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError};

use mod_api::*;
use ox::paint::Side;
use ox::paint::canvas::{CANVAS, Canvas, Click, SIDES, canvas_for, is_canvas, meant};
use ox::paint::covered;
use ox::paint::layers::{Laid, Layer, Layers, MOST, Stencil, WHITE};
use rekkit_hooks::game::Game;

use super::canvas_draw;
use crate::base::kind;

type Pos = [i32; 3];

pub const STENCIL: &str = "openblocks:stencil";

const TOOLS: [&str; 3] = [
    super::squeegee::SQUEEGEE,
    super::paint_brush::BRUSH,
    STENCIL,
];

const COVERED: &str = "paintedBlock";
const META: &str = "paintedBlockMeta";
const COLOURS: &str = "baseColors";

const SIZE: &str = "size";
const LAYER: &str = "layer_";
const COLOUR: &str = "color";
const ROTATION: &str = "rotation";
const PATTERN: &str = "stencil";
const COVER: &str = "hasStencilCover";

pub fn is_tool(item: &str) -> bool {
    TOOLS.contains(&item)
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let entity = r
        .block_entity_type("canvas")
        .blocks(&["canvas", "canvasglass"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Block) {
        log::error!("{CANVAS}: {error:?}");
    }
}

fn number(data: &Compound, name: &str) -> Option<i32> {
    match data.get(&name.into())? {
        Tag::Byte(number) => Some((*number).into()),
        Tag::Short(number) => Some((*number).into()),
        Tag::Int(number) => Some(*number),
        _ => None,
    }
}

fn text(data: &Compound, name: &str) -> Option<String> {
    match data.get(&name.into())? {
        Tag::String(text) => text.to_string().ok(),
        _ => None,
    }
}

pub fn read(data: &Compound) -> Canvas {
    let colours = match data.get(&COLOURS.into()) {
        Some(Tag::IntArray(colours)) => colours.clone(),
        _ => Vec::new(),
    };
    let colour = |side: usize| colours.get(side).map_or(WHITE, |colour| *colour as u32);
    let sides = SIDES.map(|name| match data.get(&name.into()) {
        Some(Tag::Compound(side)) => read_side(side),
        _ => Layers::default(),
    });
    Canvas::load(
        text(data, COVERED).as_deref(),
        number(data, META).unwrap_or(0),
        [0, 1, 2, 3, 4, 5].map(colour),
        sides,
    )
}

fn read_side(data: &Compound) -> Layers {
    let size = number(data, SIZE).unwrap_or(0).clamp(0, MOST as i32);
    Layers::load((0..size).filter_map(|index| {
        let Tag::Compound(layer) = data.get(&format!("{LAYER}{index}").as_str().into())? else {
            return None;
        };
        let stencil = Stencil::saved_as(&text(layer, PATTERN)?)?;
        Some(Layer::new(
            number(layer, COLOUR).unwrap_or(0) as u32,
            number(layer, ROTATION).unwrap_or(0) as u8,
            Some(stencil),
            number(layer, COVER).unwrap_or(0) != 0,
        ))
    }))
}

fn write(data: &mut Compound, canvas: &Canvas) {
    let block = Tag::String(canvas.saved_block().into());
    data.insert(COVERED.into(), block);
    data.insert(META.into(), Tag::Int(canvas.meta()));
    let colours = canvas.colours().map(|colour| colour as i32);
    data.insert(COLOURS.into(), Tag::IntArray(colours.into()));
    for (side, name) in Side::ALL.into_iter().zip(SIDES) {
        let side = write_side(canvas.layers(side));
        data.insert(name.into(), Tag::Compound(side));
    }
}

fn write_side(layers: &Layers) -> Compound {
    let mut data = Compound::default();
    data.insert(SIZE.into(), Tag::Int(layers.len() as i32));
    for (index, layer) in layers.iter().enumerate() {
        let mut saved = Compound::default();
        saved.insert(COLOUR.into(), Tag::Int(layer.colour as i32));
        saved.insert(ROTATION.into(), Tag::Byte(layer.rotation() as i8));
        if let Some(stencil) = layer.stencil {
            let name = Tag::String(stencil.saved_name().into());
            saved.insert(PATTERN.into(), name);
        }
        saved.insert(COVER.into(), Tag::Byte(layer.cover.into()));
        let name = format!("{LAYER}{index}");
        data.insert(name.as_str().into(), Tag::Compound(saved));
    }
    data
}

pub fn side_of(normal: Pos) -> Option<Side> {
    Side::ALL.into_iter().find(|side| side.offset() == normal)
}

fn change<R>(game: &mut Game, pos: Pos, act: impl FnOnce(&mut Canvas) -> R) -> Option<R> {
    if !is_canvas(&game.native_block(pos)) {
        return None;
    }
    let done = game.native_with_mod_block_entity(pos, |entity| {
        let before = read(&entity.nbt);
        let mut canvas = before.clone();
        let done = act(&mut canvas);
        let changed = canvas != before;
        if changed {
            write(&mut entity.nbt, &canvas);
        }
        (done, changed)
    });
    let (done, changed) = done?;
    if changed {
        game.sync(pos);
    }
    Some(done)
}

pub fn make(game: &mut Game, pos: Pos) -> bool {
    let block = game.native_block(pos);
    let Some(canvas) = canvas_for(&block) else {
        return false;
    };
    let axis = game.native_block_property(pos, "axis");
    let over = Canvas::over(&block, covered::meta(&block, axis.as_deref()));
    game.set_block(pos, canvas) && change(game, pos, |canvas| *canvas = over).is_some()
}

pub fn paint(game: &mut Game, pos: Pos, side: Side, sneaks: bool, colour: u32) -> bool {
    let sides = meant(side, sneaks);
    change(game, pos, |canvas| canvas.paint(colour, &sides)) == Some(true)
}

pub fn clean(game: &mut Game, pos: Pos, side: Side, sneaks: bool) -> bool {
    let sides = meant(side, sneaks);
    let done = change(game, pos, |canvas| {
        let dropped = canvas.clean(&sides);
        let block = canvas.uncovered();
        (dropped, block.map(|(block, meta)| (block.to_owned(), meta)))
    });
    let Some((dropped, uncovered)) = done else {
        return false;
    };
    for (side, stencil) in dropped {
        drop_stencil(game, pos, side, stencil);
    }
    if let Some((block, meta)) = uncovered {
        match covered::axis(&block, meta) {
            Some(axis) => game.set_block_with(pos, &block, &[("axis", axis)]),
            None => game.set_block(pos, &block),
        };
    }
    true
}

pub fn lay_stencil(game: &mut Game, pos: Pos, side: Side, stencil: Stencil) -> bool {
    match change(game, pos, |canvas| canvas.lay(side, stencil)) {
        Some(Laid::New) => true,
        Some(Laid::Instead(old)) => {
            drop_stencil(game, pos, side, old);
            true
        }
        Some(Laid::Refused) | None => false,
    }
}

fn stencil_item(host: &dyn Host) -> Option<ItemKey> {
    host.item_key(&Identifier::parse(STENCIL).ok()?)
}

pub fn stencil_stack(host: &dyn Host, stencil: Stencil) -> Option<ItemStack> {
    stencil_of(stencil_item(host)?, stencil)
}

fn stencil_of(item: ItemKey, stencil: Stencil) -> Option<ItemStack> {
    let mut stack = ItemStack::new(item, 1)?;
    kind::set(&mut stack, stencil.number());
    Some(stack)
}

fn drop_stencil(game: &mut Game, pos: Pos, side: Side, stencil: Stencil) {
    let out = side.offset();
    let at = [0, 1, 2].map(|axis| pos[axis] + out[axis]);
    if let Some(stack) = stencil_stack(&*game.host, stencil) {
        let _ = game.level.pop_resource(game.host, at, stack);
    }
}

#[derive(Default)]
struct Broken {
    covered: HashMap<Pos, String>,
    drops: HashMap<String, Vec<(Pos, String)>>,
}

static BROKEN: LazyLock<Mutex<Broken>> = LazyLock::new(Mutex::default);

fn broken() -> MutexGuard<'static, Broken> {
    BROKEN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    if !level.state_block(event.state).is_some_and(is_canvas) {
        return;
    }
    let BlockPos { x, y, z } = event.pos;
    let pos = [x, y, z];
    let data = event
        .block_entity
        .and_then(|entity| level.block_entity_data(entity));
    let covers = match data {
        Some(data) => read(&data).covers().map(str::to_owned),
        None => broken().covered.remove(&pos),
    };
    if let Some(block) = covers {
        event.drops.clear();
        let dimension = event.dimension.key().id().to_string();
        let mut broken = broken();
        broken
            .drops
            .entry(dimension)
            .or_default()
            .push((pos, block));
    }
}

static STENCIL_ITEM: OnceLock<Option<ItemKey>> = OnceLock::new();

pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    STENCIL_ITEM.get_or_init(|| stencil_item(host));
    let waiting = {
        let mut broken = broken();
        broken.covered.clear();
        !broken.drops.is_empty()
    };
    if !waiting {
        return;
    }
    let Some(dimension) = level.dimension().id(&*host) else {
        return;
    };
    let Some(drops) = broken().drops.remove(&dimension) else {
        return;
    };
    for (pos, block) in drops {
        let Some((space, name)) = block.split_once(':') else {
            continue;
        };
        let table = format!("{space}:blocks/{name}");
        let middle = pos.map(|v| f64::from(v) + 0.5);
        let loot = level.roll_loot(host, &table, middle, None, None);
        for stack in loot.ok().flatten().unwrap_or_default() {
            let _ = level.pop_resource(host, pos, stack);
        }
    }
}

pub fn server_stopped() {
    *broken() = Broken::default();
}

struct Block;

#[mod_api::horizon_part]
impl BlockPart for Block {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let mut game = Game::new(host)?.with_player(click.player, None);
        let held = click.stack.map(|stack| game.item_id(stack.item()));
        if held.is_some_and(|held| is_tool(&held)) {
            return None;
        }
        let side = side_of(click.hit.face)?;
        let sneaks = game.is_sneaking();
        match change(&mut game, click.pos, |canvas| canvas.click(side, sneaks))? {
            Click::Passed => return None,
            Click::Turned => {}
            Click::Removed(stencil) => drop_stencil(&mut game, click.pos, side, stencil),
        }
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Block {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut data = Compound::default();
        write(&mut data, &Canvas::default());
        Some(data)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        write(&mut sent, &read(&event.entity.nbt));
        Some(sent)
    }

    fn block_entity_data_received(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockEntityDataReceivedEvent<'_>,
    ) {
        if let Some(pos) = event.entity.position(host) {
            canvas_draw::received(pos, &read(event.tag));
        }
    }

    fn on_chunk_unloaded(&self, host: HostSide, event: &mut OnChunkUnloadedEvent<'_>) {
        if let HostSide::Client(_) = host {
            canvas_draw::forget(event.pos);
        }
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let canvas = read(&event.entity.nbt);
        if let Some(covered) = canvas.covers() {
            let BlockPos { x, y, z } = event.pos;
            broken().covered.insert([x, y, z], covered.to_owned());
        }
        if let Some(Some(item)) = STENCIL_ITEM.get() {
            let stencils = canvas.stencils();
            let dropped = stencils.filter_map(|stencil| stencil_of(*item, stencil));
            event.drops.extend(dropped);
        }
    }
}
