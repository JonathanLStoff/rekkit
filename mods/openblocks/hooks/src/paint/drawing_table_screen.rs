//! The drawing table in the world, its slot and its screen. The chosen pattern is the screen's
//! alone, as in the original: each time it opens it begins with the first.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::base::facing::towards_player;
use ox::paint::drawing_table::{UNPREPARED, drawn};
use ox::paint::drawing_table_screen::{
    ARROW, BACK, DRAW, INVENTORY, NEXT, Press, SIZE, SLOT, press,
};
use ox::paint::layers::Stencil;
use ox::redstone::bigbutton_screen::slot_frame;

use super::buttons::Buttons;
use super::canvas::{STENCIL, stencil_stack};
use crate::base::panel::Panel;
use crate::world::acts::no_screen_when_sneaking;

const TABLE: &str = "openblocks:drawingtable";
const FACING: &str = "facing";
const READY: &str = "ready";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let unprepared = r.item_key(UNPREPARED);
    let entity = r
        .block_entity_type("drawingtable")
        .blocks(&["drawingtable"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Table { unprepared }) {
        log::error!("{TABLE}: {error:?}");
    }
    let block = r.block_key(TABLE);
    r.block_container(
        &block,
        ModContainer {
            slots: 1,
            menu: Some(TABLE.into()),
            inputs: vec![0],
            outputs: vec![0],
            faces: std::array::from_fn(|_| vec![0]),
        },
    );
    r.menu_part(TABLE, Slot { unprepared });
}

/// The screen that is open here, and the pattern chosen in it.
static OPEN: Mutex<Option<(MenuRef, Stencil)>> = Mutex::new(None);

fn open() -> MutexGuard<'static, Option<(MenuRef, Stencil)>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The pattern chosen in the screen of `menu`; the first in one just opened.
fn chosen(menu: MenuRef) -> Stencil {
    let mut open = open();
    match *open {
        Some((of, chosen)) if of == menu => chosen,
        _ => {
            *open = Some((menu, Stencil::CreeperFace));
            Stencil::CreeperFace
        }
    }
}

struct Slot {
    unprepared: ItemKey,
}

#[mod_api::horizon_part]
impl MenuPart for Slot {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place &= event.stack.item() == self.unprepared;
        }
    }
}

struct Table {
    unprepared: ItemKey,
}

#[mod_api::horizon_part]
impl BlockPart for Table {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = towards_player(event.context.yaw);
        Some(event.state.with(&level.block_states(), FACING, facing).ok())
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        no_screen_when_sneaking(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Table {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, _: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        // The engine gives a new block entity its slot with its first written tick.
        let nbt = &mut event.entity.nbt;
        if nbt.get(&READY.into()).is_none() {
            nbt.insert(READY.into(), Tag::Byte(1));
        } else {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(event.stack.item() == self.unprepared)
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: vec![Some(SLOT)],
            inventory_x: INVENTORY[0],
            inventory_y: INVENTORY[1],
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    /// The number of the pattern goes to the server when the button is pressed.
    fn screen_click(&self, host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let menu = host.screen_menu()?;
        let now = chosen(menu);
        match press(event.at, now)? {
            Press::Draw => i32::try_from(now.number()).ok(),
            Press::Choose(next) => {
                *open() = Some((menu, next));
                None
            }
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if !settings().switches.has(STENCIL) {
            return;
        }
        let Some(place) = event.entity.items.first_mut() else {
            return;
        };
        let Some(stack) = place.as_ref() else {
            return;
        };
        let item = stack.item().id(&*host).to_string();
        let Some(mut made) =
            drawn(&item, event.context.id).and_then(|pattern| stencil_stack(&*host, pattern))
        else {
            return;
        };
        if made.set_count(stack.count()).is_ok() {
            *place = Some(made);
        }
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let origin = event.origin;
        let draw = &mut *event.draw;
        let panel = Panel {
            size: SIZE,
            title: "openblocks.gui.drawingtable",
            frames: &[slot_frame(SLOT)],
            inventory: INVENTORY,
        };
        panel.draw(host, draw, origin);
        let buttons = Buttons { host, origin };
        // The original has the word in its code, in no language file.
        buttons.text(draw, DRAW, "Draw");
        buttons.icon(draw, BACK, ARROW, false);
        buttons.icon(draw, NEXT, ARROW, true);
        if let Some(menu) = host.screen_menu() {
            chosen(menu);
        }
    }
}

/// The chosen pattern, black over the unprepared stencil in the slot.
pub fn screen_render_foreground(
    host: &dyn ClientHost,
    event: &mut ScreenRenderForegroundEvent<'_>,
) {
    let Some(menu) = host.screen_menu() else {
        return;
    };
    let Some(pattern) = open().and_then(|(of, chosen)| (of == menu).then_some(chosen)) else {
        return;
    };
    let ready = menu
        .slot(host, 0)
        .flatten()
        .is_some_and(|stack| stack.item().id(host) == UNPREPARED);
    if ready {
        let [x, y, ..] = event.screen.rect;
        let to = [x + SLOT[0], y + SLOT[1], 16.0, 16.0];
        let black = Some(0xFF00_0000);
        event
            .draw
            .sprite(pattern.paint_sprite(), [0.0, 0.0, 16.0, 16.0], to, black);
    }
}
