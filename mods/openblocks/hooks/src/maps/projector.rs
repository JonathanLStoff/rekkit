//! The height map projector in the world: one slot for a map, whose number it shows. It does
//! nothing by itself: what it knows changes with its slot and with the buttons of its screen.

use mod_api::*;
use ox::base::config::settings;
use ox::maps::items::{EMPTY_MAP, HEIGHT_MAP};
use ox::maps::projector::{Held, NO_MAP, Slot, is_active, light, map_id, shown, slot, turned};
use ox::maps::projector_screen::turn_of;
use rekkit_hooks::game::Game;

use super::items;
use crate::paint::paint_brush::number;
use crate::world::acts::no_screen_when_sneaking;

pub const PROJECTOR: &str = "openblocks:projector";
const ACTIVE: &str = "active";
const ROTATION: &str = "rotation";
const MAP_ID: &str = "mapId";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let maps = [EMPTY_MAP, HEIGHT_MAP].map(|map| r.item_key(map));
    let entity = r
        .block_entity_type("projector")
        .blocks(&["projector"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Projector { maps }) {
        log::error!("{PROJECTOR}: {error:?}");
        return;
    }
    let block = r.block_key(PROJECTOR);
    r.block_container(
        &block,
        ModContainer {
            slots: 1,
            menu: Some(PROJECTOR.into()),
            inputs: vec![0],
            outputs: vec![0],
            faces: std::array::from_fn(|_| vec![0]),
        },
    );
    r.menu_part(PROJECTOR, Rules { maps });
}

/// What it has besides its slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    /// Quarter turns, 0 to 3.
    pub rotation: u8,
    /// The number of the map it shows, or `NO_MAP`.
    pub map_id: i32,
}

pub fn read(data: &Compound) -> State {
    State {
        rotation: turned(number(data, ROTATION).unwrap_or(0), 0),
        map_id: map_id(number(data, MAP_ID).unwrap_or(NO_MAP)),
    }
}

fn write(data: &mut Compound, state: State) {
    data.insert(ROTATION.into(), Tag::Byte(state.rotation as i8));
    data.insert(MAP_ID.into(), Tag::Int(state.map_id));
}

struct Rules {
    maps: [ItemKey; 2],
}

#[mod_api::horizon_part]
impl MenuPart for Rules {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place &= self.maps.contains(&event.stack.item());
            event.max_stack = 1;
        }
    }
}

struct Projector {
    maps: [ItemKey; 2],
}

#[mod_api::horizon_part]
impl BlockPart for Projector {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        no_screen_when_sneaking(host, event)
    }

    /// Asked when the block's state changes and when its chunk is loaded: until then a projector
    /// keeps the light it has, whatever the settings say.
    fn light_emission(&self, host: &dyn Host, event: &mut LightEmissionEvent) -> Option<u8> {
        let states = host.block_states();
        let active = event.state.property(&states, ACTIVE).ok().flatten()?;
        let settings = settings();
        let setting = &settings.projector;
        Some(light(
            active == "true",
            setting.light_up_when_working,
            setting.light_level,
        ))
    }

    fn contents_changed(&self, host: &mut dyn ServerHost, event: &mut ContentsChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        changed(host, event.level, [x, y, z]);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Projector {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut data = Compound::default();
        write(&mut data, read(&Compound::default()));
        Some(data)
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        write(&mut sent, read(&event.entity.nbt));
        Some(sent)
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(self.maps.contains(&event.stack.item()))
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Some(by) = turn_of(event.context.id) else {
            return;
        };
        let mut state = read(&event.entity.nbt);
        state.rotation = turned(state.rotation.into(), by);
        write(&mut event.entity.nbt, state);
        host.block_entity_sync(event.context.pos);
    }
}

fn held(host: &dyn Host, stack: Option<&ItemStack>) -> Held {
    let Some(stack) = stack else {
        return Held::Nothing;
    };
    match stack.item().id(host).as_str() {
        HEIGHT_MAP => Held::HeightMap(items::id_of(stack)),
        EMPTY_MAP => Held::EmptyMap,
        _ => Held::Other,
    }
}

/// `onInventoryChanged`: it shows the map in its slot from now on.
fn changed(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<()> {
    let mut game = Game::at(host, level);
    if game.native_block(pos) != PROJECTOR {
        return None;
    }
    let mut stack = game.item_slot(pos, 0);
    let count = stack.as_ref().map_or(0, ItemStack::count);
    let mut what = slot(held(&*game.host, stack.as_ref()), count);
    if what == Slot::TooMany {
        // A pipe may put in more than the one there is room for.
        let all = stack.take()?;
        let one = ItemResource::of(&all).to_stack(1)?;
        let rest = ItemResource::of(&all).to_stack(count - 1)?;
        if game.set_item_slot(pos, 0, Some(one.clone())) {
            let _ = level.pop_resource(game.host, pos, rest);
        }
        what = slot(held(&*game.host, Some(&one)), 1);
        stack = Some(one);
    }
    let map_id = match what {
        Slot::Shows(id) => id,
        Slot::Upgrade => {
            let map = items::upgrade(&*game.host, stack.as_ref()?);
            let id = shown(map.as_ref().and_then(items::id_of));
            if map.is_some() && game.set_item_slot(pos, 0, map) {
                id
            } else {
                NO_MAP
            }
        }
        Slot::TooMany => NO_MAP,
    };
    game.native_with_mod_block_entity(pos, |entity| {
        let state = read(&entity.nbt);
        if state.map_id != map_id {
            write(&mut entity.nbt, State { map_id, ..state });
        }
    });
    game.sync(pos);
    show_active(host, level, pos, is_active(map_id))
}

/// The block's state says whether it shows a map; its light follows.
fn show_active(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    active: bool,
) -> Option<()> {
    let state = level.block_state(&*host, pos)?;
    let states = host.block_states();
    let old = state.property(&states, ACTIVE).ok().flatten()?;
    let new = if active { "true" } else { "false" };
    if *old != *new {
        let state = state.with(&states, ACTIVE, new).ok()?;
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        level.set_block(host, pos, state, flags).ok()?;
    }
    Some(())
}
