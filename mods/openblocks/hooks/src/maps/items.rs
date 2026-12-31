//! The empty map and the height map as items: their numbers, their scale, and what they tell.

use mod_api::*;
use ox::base::config::settings;
use ox::maps::items::{EMPTY_MAP, HEIGHT_MAP, SCALE, map_id, map_lines, scale_line};
use ox::maps::record::{self, State};

use super::data;
use crate::base::kind;

const DATA: &str = "minecraft:custom_data";
/// The grey of the lines under an item's name.
const GREY: u32 = 0xFFAA_AAAA;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let empty = r.item_key(EMPTY_MAP);
    r.item_part(empty, EmptyMap);
    let map = r.item_key(HEIGHT_MAP);
    r.item_part(map, HeightMap);
}

pub fn modify_default_components(event: &mut ModifyDefaultComponentsEvent<'_>) {
    if event.item == HEIGHT_MAP {
        kind::plain(event);
    }
}

/// The number of a height map's stack.
pub fn id_of(stack: &ItemStack) -> Option<u32> {
    map_id(&stack.custom_model_data_floats())
}

/// What the mod keeps on a stack.
pub fn data_of(stack: &ItemStack) -> Compound {
    match stack
        .components()
        .and_then(|patch| patch.as_nbt().get(&DATA.into()).cloned())
    {
        Some(Tag::Compound(data)) => data,
        _ => Compound::new(),
    }
}

/// None if the game does not take it.
pub fn with_data(mut stack: ItemStack, data: Compound) -> Option<ItemStack> {
    let mut patch = Compound::new();
    patch.insert(DATA.into(), Tag::Compound(data));
    match stack.apply_components(&patch) {
        Ok(()) => Some(stack),
        Err(error) => {
            log::error!("the data of a map could not be written: {error:?}");
            None
        }
    }
}

/// The scale of an empty map's stack.
pub fn scale_of(stack: &ItemStack) -> u8 {
    record::scale(match data_of(stack).get(&SCALE.into()) {
        Some(Tag::Byte(scale)) => (*scale).into(),
        Some(Tag::Short(scale)) => (*scale).into(),
        Some(Tag::Int(scale)) => (*scale).into(),
        _ => 0,
    })
}

/// `MapDataBuilder.upgradeToMap`, for what takes maps in: an empty map becomes a height map with a
/// new record, a height map stays itself. None for another item, for a height map no record can
/// belong to, and if there can be no more maps.
pub fn upgrade(host: &dyn ServerHost, stack: &ItemStack) -> Option<ItemStack> {
    match stack.item().id(host).as_str() {
        HEIGHT_MAP => {
            let id = id_of(stack);
            (data::get(host, id) != State::Invalid).then(|| stack.clone())
        }
        EMPTY_MAP if settings().switches.has(HEIGHT_MAP) => {
            let key = host.item_key(&Identifier::parse(HEIGHT_MAP).ok()?)?;
            let id = data::create(host, scale_of(stack))?;
            let mut map = ItemStack::new(key, 1)?;
            kind::set(&mut map, id);
            Some(map)
        }
        _ => None,
    }
}

struct EmptyMap;

#[mod_api::horizon_part]
impl ItemPart for EmptyMap {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let line = scale_line(scale_of(event.stack));
        event.lines.push((Text::literal(line), GREY));
    }
}

struct HeightMap;

#[mod_api::horizon_part]
impl ItemPart for HeightMap {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let State::Valid(record) = data::copy_or_ask(id_of(event.stack)) {
            let lines = map_lines(&record).into_iter();
            event
                .lines
                .extend(lines.map(|line| (Text::literal(line), GREY)));
        }
    }
}
