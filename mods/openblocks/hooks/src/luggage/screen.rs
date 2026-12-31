//! The luggage's screens: 27 slots, or 54 for the special form. Both show the mob's own inventory.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::luggage::container::usable;
use ox::luggage::inventory;
use ox::luggage::screen::{inventory as players, size, slots};
use ox::redstone::bigbutton_screen::slot_frame;
use rekkit_hooks::page::LABEL;

use super::item::LUGGAGE;
use super::mob::read;
use crate::base::panel::{Panel, title_left};

const SPECIAL: &str = "openblocks:luggage_special";
const TITLE: &str = "openblocks.gui.luggage";
/// From a standing player's feet to the eyes.
const EYES: f64 = 1.62;

/// A luggage somebody looks into.
#[derive(Clone, Copy)]
struct Open {
    mob: EntityRef,
    /// The dimension it was opened in: a handle means nothing in another one.
    level: &'static str,
    at: [f64; 3],
    /// None until the game has opened it.
    window: Option<i32>,
}

/// By player.
static OPEN: Mutex<BTreeMap<u128, Open>> = Mutex::new(BTreeMap::new());

fn opened() -> MutexGuard<'static, BTreeMap<u128, Open>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    r.menu_part(LUGGAGE, Menu);
    r.menu_part(SPECIAL, Menu);
}

/// Told in each tick of a luggage.
pub fn moved(mob: EntityRef, to: [f64; 3]) {
    for open in opened().values_mut().filter(|open| open.mob == mob) {
        open.at = to;
    }
}

/// Closes the screens of what died, was taken along or left the level. The game's own question
/// whether a menu may stay cannot see the mob.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    let here = level.dimension_id();
    let open: Vec<_> = opened()
        .iter()
        .filter(|(_, open)| open.level == here && open.window.is_some())
        .map(|(player, open)| (*player, open.mob))
        .collect();
    for (player, mob) in open {
        let stays = mob.level(&*host).map(|level| level.dimension_id()) == Some(here);
        if !stays || mob.is_alive(&*host) != Some(true) {
            // What the cursor holds goes back to the player.
            host.close_menu(player);
        }
    }
}

/// Also when the player leaves. A luggage opened from another's screen closes that one after its
/// own entry is there.
pub fn menu_closed(player: u128, window: i32) {
    let mut opened = opened();
    if opened.get(&player).and_then(|open| open.window) == Some(window) {
        opened.remove(&player);
    }
}

pub fn server_stopped() {
    opened().clear();
}

pub fn open(host: &mut dyn ServerHost, mob: EntityRef, player: PlayerRef) -> Option<()> {
    let at = mob.position(&*host)?;
    let level = mob.level(&*host)?.dimension_id();
    let special = read(host, mob)?.special;
    let id = if special { SPECIAL } else { LUGGAGE };
    let mut menus = host.menu_keys().into_iter();
    let menu = menus.find(|&key| key.id(&*host) == id)?;
    let name = mob.custom_name(&*host).ok().flatten();
    // The client draws the title in the middle and is told the name for it.
    let told = name.as_ref().map(Text::plain).unwrap_or_default();
    let title = name.unwrap_or_else(|| Text::translate(TITLE, Vec::new()));
    // Before the menu: the game asks at once whether it may stay.
    let uuid = player.uuid();
    let entry = Open {
        mob,
        level,
        at,
        window: None,
    };
    opened().insert(uuid, entry);
    let first = MenuReplace::CloseFirst;
    let window = player.open_mod_menu(host, menu, title, told.into_bytes(), None, first);
    let Some(window) = window.ok().flatten() else {
        opened().remove(&uuid);
        return None;
    };
    if let Some(open) = opened().get_mut(&uuid) {
        open.window = Some(window);
    }
    let places = (0..inventory::size(special))
        .map(|slot| MenuSlotPlace::EntityItems { entity: mob, slot })
        .collect();
    if let Err(error) = player.back_mod_menu_slots(host, window, places) {
        log::error!("a luggage did not open: {error:?}");
        host.close_menu(uuid);
    }
    None
}

struct Menu;

#[mod_api::horizon_part]
impl MenuPart for Menu {
    fn blockless_menu_still_valid(
        &self,
        _: &dyn LoopContext,
        event: &mut BlocklessMenuStillValidEvent<'_>,
    ) {
        let [x, y, z] = event.eye;
        let feet = [x, y - EYES, z];
        let open = opened().get(&event.player).copied();
        event.valid = open.is_some_and(|open| usable(open.at, feet));
    }

    fn menu_screen(&self, _: &dyn ClientHost, event: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        let special = event.menu == SPECIAL;
        let [width, height] = size(special);
        let [inventory_x, inventory_y] = players(special);
        Some(Screen {
            width,
            height,
            slots: slots(inventory::size(special)).map(Some).collect(),
            inventory_x,
            inventory_y,
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let special = event.menu == SPECIAL;
        let frames: Vec<_> = slots(inventory::size(special)).map(slot_frame).collect();
        let name = host.screen_extra_data().unwrap_or_default();
        let name = String::from_utf8(name).unwrap_or_default();
        let panel = Panel {
            size: size(special),
            // A name of its own is no key of the language file.
            title: if name.is_empty() { TITLE } else { "" },
            frames: &frames,
            inventory: players(special),
        };
        panel.draw(host, &mut *event.draw, event.origin);
        if !name.is_empty() {
            let left = title_left(size(special)[0], event.draw.text_width(&name));
            let at = [event.origin[0] + left, event.origin[1] + 6.0];
            event.draw.text(&name, at, 0xFF00_0000 | LABEL, false);
        }
    }
}
