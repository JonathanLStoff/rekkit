use std::sync::Mutex;

use rustbm::sentry::terminal::VISIBLE;

use crate::glue::field::{self, Field, inside};
use crate::glue::machine;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::page::{LABEL, Page};

use super::console;
use super::platform::{GUN, RAILGUN, store_of};

pub const AMMUNITION: &str = "rustbm:turret_platform";
pub const TERMINAL: &str = "rustbm:turret_terminal";
pub const ACCESS: &str = "rustbm:turret_access";
const BULLET: &str = "rustbm:bullet";
const SIZE: [f32; 2] = [176.0, 190.0];
const GREEN: u32 = 0x00_FF00;
const RED: u32 = 0xFF_0000;

const TABS: [(&str, &str, [f32; 4]); 4] = [
    ("Te", "Terminal", [-22.0, 0.0, 22.0, 22.0]),
    ("Ac", "Access", [-22.0, 22.0, 22.0, 22.0]),
    ("Pr", "Protection", [-22.0, 44.0, 22.0, 22.0]),
    ("Am", "Ammunition", [-22.0, 66.0, 22.0, 22.0]),
];

const TAB_MENUS: [&str; 4] = [TERMINAL, ACCESS, AMMUNITION, AMMUNITION];

const LINE: Field = Field {
    rect: [12.0, 165.0, 135.0, 11.0],
    digits: 0,
    minus: false,
    range: [0, 0],
};
const UP: [f32; 4] = [151.0, 21.0, 9.0, 9.0];
const DOWN: [f32; 4] = [151.0, 152.0, 9.0, 9.0];
const TEXT_COLOUR: u32 = 0xE0_E0E0;

static SCROLL: Mutex<usize> = Mutex::new(0);

static SHOWN: Mutex<Option<[i32; 3]>> = Mutex::new(None);

fn board(host: &dyn ClientHost) -> Compound {
    let pos = SHOWN.lock().ok().and_then(|shown| *shown);
    machine::behind(host, pos).unwrap_or_default()
}

#[derive(Clone, Copy)]
pub enum Which {
    Ammunition,
    Terminal,
    Access,
}

pub struct Shell(pub Which);

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(AMMUNITION, Shell(Which::Ammunition));
    r.menu_part(TERMINAL, Shell(Which::Terminal));
    r.menu_part(ACCESS, Shell(Which::Access));
}

pub fn open(host: &mut dyn ServerHost, pos: [i32; 3], uuid: u128, menu: &str) {
    let Some(player) = host.player(uuid) else {
        return;
    };
    let menus = host.menu_keys();
    let Some(key) = menus.into_iter().find(|key| key.id(&*host) == menu) else {
        return;
    };
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let turret = game.native_block([pos[0], pos[1] + 1, pos[2]]);
    let Some(name) = title_of(&turret) else {
        return;
    };
    let buffer = store_of(&turret);
    let dimension = game.level.dimension_id().to_owned();
    let _ = game.native_with_mod_block_entity(pos, |board| {
        machine::set_int(&mut board.nbt, "buffer", buffer as i32);
        board.nbt.insert("turret".into(), Tag::String(name.into()));
        console::show(&mut board.nbt, &dimension, pos);
    });
    game.sync(pos);

    if menu == AMMUNITION {
        if !game.open_menu(pos, player) {
            log::error!("{menu} at {pos:?} did not open");
        }
        return;
    }
    let first = MenuReplace::CloseFirst;
    match player.open_mod_menu(host, key, Text::literal(name), Vec::new(), Some(pos), first) {
        Ok(Some(_)) => {}
        refused => log::error!("{menu} at {pos:?} did not open: {refused:?}"),
    }
}

fn title_of(turret: &str) -> Option<&'static str> {
    match turret {
        GUN => Some("Gun Turret"),
        RAILGUN => Some("Railgun"),
        _ => None,
    }
}

pub fn tab_at(at: [f32; 2]) -> Option<usize> {
    TABS.iter().position(|tab| inside(tab.2, at))
}

fn slot_places() -> Vec<Option<[f32; 2]>> {
    let ammunition = (0..12).map(|i| [8.0 + (i % 4) as f32 * 18.0, 40.0 + (i / 4) as f32 * 18.0]);
    let upgrades = (0..4).map(|i| [89.0 + i as f32 * 18.0, 77.0]);
    ammunition.chain(upgrades).map(Some).collect()
}

pub fn open_tab(host: &mut dyn ServerHost, pos: [i32; 3], player: u128, id: i32) {
    let menu = usize::try_from(id)
        .ok()
        .and_then(|tab| TAB_MENUS.get(tab).copied());
    if let Some(menu) = menu {
        open(host, pos, player, menu);
    }
}

pub fn ammunition_screen() -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: slot_places(),
        inventory_x: 8.0,
        inventory_y: 97.0,
        own_labels: true,
        ..Screen::default()
    }
}

pub fn draw_ammunition(host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
    if let Ok(mut shown) = SHOWN.lock() {
        *shown = event.pos;
    }
    field::unfocus_line();
    let nbt = machine::behind(host, event.pos).unwrap_or_default();
    let mut page = Page::new_half(event.draw, event.origin, "rustbm:gui/gui_base", SIZE);
    page.half("rustbm:gui/gui_platform_slot", SIZE);
    ammunition(&mut page, &nbt);
    tabs(&mut page);
}

pub fn tab_name(at: [f32; 2]) -> Option<String> {
    tab_at(at).map(|tab| TABS[tab].1.to_string())
}

fn tabs(page: &mut Page) {
    for (label, _, rect) in TABS {
        page.button(rect, label);
    }
}

fn rows(which: Which, nbt: &Compound) -> usize {
    match which {
        Which::Access => console::users_of(nbt).users().len(),
        _ => console::console_lines(nbt).len(),
    }
}

fn scroll_of(count: usize) -> usize {
    let max = count.saturating_sub(VISIBLE);
    match SCROLL.lock() {
        Ok(mut scroll) => {
            *scroll = (*scroll).min(max);
            *scroll
        }
        Err(_) => 0,
    }
}

fn arrow(host: &dyn ClientHost, which: Which, at: [f32; 2]) -> bool {
    let up = inside(UP, at);
    if !up && !inside(DOWN, at) {
        return false;
    }
    let nbt = board(host);
    let max = rows(which, &nbt).saturating_sub(VISIBLE);
    if let Ok(mut scroll) = SCROLL.lock() {
        let next = if up {
            scroll.saturating_sub(1)
        } else {
            *scroll + 1
        };
        *scroll = next.min(max);
    }
    true
}

fn row_at(host: &dyn ClientHost, at: [f32; 2]) -> Option<i32> {
    let i = (0..VISIBLE).find(|&i| inside([13.0, 23.0 + 10.0 * i as f32, 132.0, 12.0], at))?;
    let nbt = board(host);
    let count = rows(Which::Access, &nbt);
    let index = scroll_of(count) + i;
    (index < count).then_some(console::ROW + index as i32)
}

fn ammunition(page: &mut Page, nbt: &Compound) {
    let name = match nbt.get(&"turret".into()) {
        Some(Tag::String(name)) => name.to_string_lossy().to_string(),
        _ => String::new(),
    };
    let stored = machine::joules(nbt);
    let buffer = f64::from(machine::int(nbt, "buffer"));
    let colour = if !machine::disabled(nbt) && stored >= buffer {
        GREEN
    } else {
        RED
    };
    let gauge = format!(
        "{}/{}",
        machine::display(stored, machine::JOULE, true),
        machine::display(buffer, machine::JOULE, true)
    );
    page.title(&name, SIZE[0], 4.0);
    page.text("Ammunition", [8.0, 30.0], LABEL);
    page.text("Energy Per Shot", [85.0, 43.0], LABEL);
    page.text(&gauge, [87.0, 53.0], colour);
    page.text("Upgrades", [87.0, 66.0], LABEL);
}

#[mod_api::horizon_part]
impl MenuPart for Shell {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(match self.0 {
            Which::Ammunition => return None,

            _ => Screen {
                width: SIZE[0],
                height: SIZE[1],
                slots: vec![Some([-9999.0, -9999.0])],
                inventory_x: -9999.0,
                inventory_y: -9999.0,
                own_labels: true,
                ..Screen::default()
            },
        })
    }

    fn menu_screen_click(
        &self,
        host: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        if matches!(self.0, Which::Terminal | Which::Access) {
            if field::click_line(host, LINE.rect, event.at) {
                return None;
            }
            if arrow(host, self.0, event.at) {
                return None;
            }
            if let Some(id) = matches!(self.0, Which::Access)
                .then(|| row_at(host, event.at))
                .flatten()
            {
                return Some(id);
            }
        }
        tab_at(event.at).map(|tab| tab as i32)
    }

    fn menu_screen_tooltip(&self, _: &dyn ClientHost, event: &mut MenuScreenTooltipEvent<'_>) {
        event.lines.extend(tab_name(event.at));
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let nbt = board(host);
        let mut page = Page::new_half(event.draw, event.origin, "rustbm:gui/gui_base", SIZE);
        page.half("rustbm:gui/gui_platform_terminal", SIZE);
        match self.0 {
            Which::Ammunition => return,
            Which::Terminal => {
                page.title("Terminal", SIZE[0], 4.0);
                let lines = console::console_lines(&nbt);
                let scroll = scroll_of(lines.len());
                for (i, text) in lines.iter().skip(scroll).take(VISIBLE).enumerate() {
                    page.text(text, [25.0, 16.0 + 10.0 * i as f32], TEXT_COLOUR);
                }
                field::focus_first(host);
                field::draw_line(&mut page, host, LINE.rect);
            }
            Which::Access => {
                page.title("User Access", SIZE[0], 4.0);
                let users = console::users_of(&nbt);
                let scroll = scroll_of(users.users().len());
                for (i, user) in users.users().iter().skip(scroll).take(VISIBLE).enumerate() {
                    let text = format!("{} ({})", user.username, user.level.display_name());
                    page.text(&text, [15.0, 25.0 + 10.0 * i as f32], TEXT_COLOUR);
                }
                field::focus_first(host);
                field::draw_line(&mut page, host, LINE.rect);
            }
        }
        tabs(&mut page);
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let Some(pos) = event.context.pos else {
            return;
        };
        let access = matches!(self.0, Which::Access);
        if matches!(self.0, Which::Terminal | Which::Access)
            && console::button(host, pos, event.context.player, access, event.context.id)
        {
            return;
        }
        open_tab(host, pos, event.context.player, event.context.id);
    }

    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main || event.slot >= 12 {
            return;
        }
        event.may_place &= &*event.stack.item().id(host) == BULLET;
    }
}
