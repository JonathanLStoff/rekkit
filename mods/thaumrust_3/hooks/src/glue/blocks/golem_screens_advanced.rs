//! The screens of the advanced clay and stone golems (`tc::golem_screens_advanced`).
//!
//! The golem's slots (its `ENTITY_ITEMS`) are given in `golem_screens`. Only the server knows a golem's state, so
//! it sends the client what the open screen shows.

use super::golem_screens::{show_slots, slots_anew};
use crate::glue::entities::golems::{body, render};
use mod_api::*;
use rekkit_core::inventory::ItemStack as CoreStack;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use tc::golem_screens as plain;
use tc::golem_screens_advanced::{self as rules, View};
use tc::golems::state::GolemKind;

const MOD: &str = "thaumrust_3:";
/// How far from the golem the screen stays open, squared.
const REACH_SQ: f64 = 64.0;

const WHITE: u32 = 0xFFFD_FDFD;
const GREY: u32 = 0xFFDD_DDDD;
const LINE_AT: [f32; 2] = [39.0, 10.0];
const LINE_SCALE: f32 = 0.75;
const LINE_HEIGHT: f32 = 9.0 * LINE_SCALE;

struct Open {
    player: u128,
    window: i32,
    golem: u32,
    at: [f64; 3],
    /// The golem's level.
    level: Option<LevelRef>,
    gone: bool,
    /// Which of its lines it says, the same as long as the screen is open.
    line: usize,
    sent: Option<View>,
    /// The golem's slots as the player last saw them.
    filter: Vec<Option<CoreStack>>,
}

static OPEN: Mutex<Vec<Open>> = Mutex::new(Vec::new());

/// No other call into the engine while this is held: it may close a menu, and that comes back to [`closed`].
fn open_menus() -> MutexGuard<'static, Vec<Open>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The golem's entity id, the number of its line, then its `View`.
#[derive(PayloadCodec)]
struct Shown {
    values: Vec<i32>,
}

/// The client's: the golem of the open screen.
#[derive(Clone, Copy)]
struct Showing {
    golem: u32,
    line: &'static str,
    view: View,
}

static SENDER: OnceLock<ToClient<Shown>> = OnceLock::new();
static SHOWN: Mutex<Option<Showing>> = Mutex::new(None);

pub fn register(r: &mut dyn Registrar) {
    for kind in rules::KINDS {
        if let (Some(name), Some(number)) = (rules::menu_name(kind), kind.screen()) {
            r.menu_part(&format!("{MOD}{name}"), GolemMenu(kind));
            body::set_screen(number, open);
        }
    }
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let channel = view.play_to_client_typed::<Shown>(
        PayloadId("thaumrust_3:golem_screen_advanced".into()),
        |shown, _| {
            if let [golem, line, ref view @ ..] = shown.values[..]
                && let Ok(view) = <[i32; 7]>::try_from(view)
            {
                let line = usize::try_from(line).ok();
                let showing = Showing {
                    golem: golem.cast_unsigned(),
                    line: line
                        .and_then(|i| rules::LINES.get(i).copied())
                        .unwrap_or_default(),
                    view: View::decode(view),
                };
                *SHOWN.lock().unwrap_or_else(PoisonError::into_inner) = Some(showing);
            }
            Ok(())
        },
    );
    let _ = SENDER.set(channel);
}

// Opening and closing.

fn open(host: &mut dyn ServerHost, player: PlayerRef, golem: EntityRef) -> bool {
    let Some(state) = body::state(host, golem) else {
        return false;
    };
    let Some(name) = rules::menu_name(state.kind) else {
        return false;
    };
    let name = format!("{MOD}{name}");
    let keys = host.menu_keys();
    let Some(key) = keys.into_iter().find(|key| key.id(&*host) == name) else {
        log::error!("no menu {name}");
        return false;
    };
    let (Some(at), Some(uuid)) = (golem.position(host), player.entity().uuid(host)) else {
        return false;
    };
    let bound = rules::LINES.len() as i32;
    let line = golem
        .level(host)
        .and_then(|level| level.with_random(host, |random| random.next_int_bound(bound).ok()))
        .flatten()
        .and_then(|line| usize::try_from(line).ok())
        .unwrap_or(0);
    // Before the screen, so that its first frame is right.
    let view = View::of(&state);
    let sent = send(host, player, golem.id(), line, view).then_some(view);
    let title = Text::literal("");
    let opened = player.open_mod_menu(host, key, title, Vec::new(), None, MenuReplace::CloseFirst);
    let window = match opened {
        Ok(Some(window)) => window,
        Ok(None) => return false,
        Err(error) => {
            log::warn!("a golem's screen did not open: {error:?}");
            return false;
        }
    };
    open_menus().push(Open {
        player: uuid,
        window,
        golem: golem.id(),
        at,
        level: golem.level(host),
        gone: false,
        line,
        sent,
        filter: state.filter().to_vec(),
    });
    if let Err(refusal) = show_slots(host, player, window, golem, rules::SLOTS.len()) {
        log::warn!("a golem's screen has no slots: {refusal:?}");
        host.close_menu(uuid);
        return false;
    }
    body::pause(host, golem);
    true
}

fn send(host: &mut dyn ServerHost, player: PlayerRef, golem: u32, line: usize, view: View) -> bool {
    let Some(sender) = SENDER.get() else {
        return false;
    };
    let mut values = vec![golem.cast_signed(), line as i32];
    values.extend(view.encode());
    sender.send(host, player, &Shown { values }).is_ok()
}

/// `menu_closed`: the golem works again once nobody has its screen open.
pub fn closed(host: &mut dyn ServerHost, event: &MenuClosedEvent) {
    let golem = {
        let mut open = open_menus();
        let ours = |menu: &Open| menu.player == event.uuid && menu.window == event.window;
        let Some(at) = open.iter().position(ours) else {
            return;
        };
        let golem = open.remove(at).golem;
        if open.iter().any(|menu| menu.golem == golem) {
            return;
        }
        golem
    };
    if let Some(golem) = host.entity(golem) {
        body::resume(host, golem);
    }
}

/// `level_tick_post` on the server: where the golems of the open screens are, and what is new to show.
pub fn tick(host: &mut dyn ServerHost) {
    let open: Vec<_> = open_menus()
        .iter()
        .map(|menu| {
            let shown = (menu.line, menu.sent, menu.filter.clone());
            (menu.player, menu.window, menu.golem, shown)
        })
        .collect();
    for (uuid, window, id, (line, sent, seen)) in open {
        let golem = host.entity(id);
        let at = golem.and_then(|golem| golem.position(host));
        let state = golem.and_then(|golem| body::state(host, golem));
        let view = state.as_ref().map(View::of);
        let filter = golem.zip(state.as_ref()).and_then(|(golem, state)| {
            let slots = rules::SLOTS.len();
            slots_anew(host, (uuid, window), golem, state.filter(), &seen, slots)
        });
        let new = view.filter(|view| sent != Some(*view)).filter(|&view| {
            let player = host.player(uuid);
            player.is_some_and(|player| send(host, player, id, line, view))
        });
        let mut menus = open_menus();
        let ours = |menu: &&mut Open| menu.player == uuid && menu.window == window;
        if let Some(menu) = menus.iter_mut().find(ours) {
            // Another part of the level does not know the golem, which is not gone for that.
            let last = menu.level.map(|level| (level, menu.at));
            let holds = last.map(|last| super::held::holds(host, last));
            menu.gone = at.is_none() && super::held::is_gone(menu.gone, holds);
            menu.at = at.unwrap_or(menu.at);
            menu.level = golem.and_then(|golem| golem.level(host)).or(menu.level);
            menu.sent = new.or(menu.sent);
            if let Some(filter) = filter {
                menu.filter = filter;
            }
        }
    }
}

/// `server_stopped`.
pub fn stopped() {
    open_menus().clear();
}

// The screen.

struct GolemMenu(GolemKind);

impl GolemMenu {
    fn sheet(&self) -> &'static str {
        match self.0 {
            GolemKind::AdvancedStone => "thaumrust_3:gui/guigolemstone2",
            _ => "thaumrust_3:gui/guigolemclay2",
        }
    }
}

/// Draws at places counted from the panel's top left.
struct Panel<'a> {
    draw: &'a mut dyn DrawContext,
    origin: [f32; 2],
    sheet: &'static str,
}

impl Panel<'_> {
    fn at(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [self.origin[0] + x, self.origin[1] + y]
    }

    fn part(&mut self, src: [f32; 4], at: [f32; 2], tint: Option<u32>) {
        let [x, y] = self.at(at);
        self.draw
            .sprite(self.sheet, src, [x, y, src[2], src[3]], tint);
    }

    fn swatch(&mut self, slot: usize, color: i8) {
        if let Some(rgb) = plain::color_rgb(color) {
            let [x, y] = rules::picker(slot);
            let tint = Some(0xFF00_0000 | rgb);
            self.part([200.0, 0.0, 6.0, 6.0], [x + 8.0, y + 1.0], tint);
        }
    }

    /// Above the middle of the six slots, whichever of them the pointer is over.
    fn color_name(&mut self, color: i8) {
        let name = plain::color_name(color);
        let half = (self.draw.text_width(name) / 2.0).floor();
        let at = self.at([133.0 - half, -6.0]);
        self.draw.text(name, at, WHITE, false);
    }

    fn amount_switch(&mut self, any: bool) {
        let x = if any { 81.0 } else { 76.0 };
        self.part([176.0, 72.0, 5.0, 5.0], [x, 66.0], None);
        let text = plain::amount_text(any);
        let at = self.at([70.0 - self.draw.text_width(text) * 0.5, 67.0]);
        self.draw.text_scaled(text, at, WHITE, false, 0.5);
    }

    fn says(&mut self, line: &str) {
        let lines = plain::wrap(line, rules::LINE_WIDTH, |text| self.draw.text_width(text));
        let mut at = self.at(LINE_AT);
        for line in lines {
            self.draw.text_scaled(&line, at, GREY, false, LINE_SCALE);
            at[1] += LINE_HEIGHT;
        }
    }
}

#[mod_api::horizon_part]
impl MenuPart for GolemMenu {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: plain::SIZE[0],
            height: plain::SIZE[1],
            slots: rules::SLOTS.into_iter().map(Some).collect(),
            inventory_x: 8.0,
            inventory_y: 84.0,
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let shown = *SHOWN.lock().unwrap_or_else(PoisonError::into_inner);
        let cursor = host.cursor();
        let over = [cursor[0] - event.origin[0], cursor[1] - event.origin[1]];
        let mut panel = Panel {
            draw: &mut *event.draw,
            origin: event.origin,
            sheet: self.sheet(),
        };
        let [w, h] = plain::SIZE;
        panel.part([0.0, 0.0, w, h], [0.0, 0.0], None);
        let Some(Showing { golem, line, view }) = shown else {
            return;
        };
        for (slot, color) in view.colors.into_iter().enumerate() {
            panel.swatch(slot, color);
        }
        if self.0.has_toggle() {
            panel.amount_switch(view.any_amount);
        }
        if let Some(golem) = host.entity(golem) {
            let head = plain::head(self.0, false);
            render::in_screen(&mut *panel.draw, golem, event.origin, head);
        }
        panel.says(line);
        if let Some(slot) = rules::over_picker(over) {
            panel.color_name(view.colors[slot]);
        }
    }

    fn menu_screen_click(
        &self,
        _: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        // Any mouse button, as in the original.
        rules::button_at(self.0, event.at)
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let player = event.context.player;
        let golem = {
            let open = open_menus();
            // The newest: an older one of the same player is about to close.
            open.iter()
                .rev()
                .find(|menu| menu.player == player)
                .map(|menu| menu.golem)
        };
        let Some(golem) = golem.and_then(|id| host.entity(id)) else {
            return;
        };
        let id = event.context.id;
        if body::update(host, golem, |state| rules::press(state, id)) == Some(true) {
            golem.play_sound(host, "minecraft:ui.button.click", 0.2, 0.8);
        }
    }

    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main && self.0 == GolemKind::AdvancedStone {
            event.max_stack = event.max_stack.min(1);
        }
    }

    fn blockless_menu_still_valid(
        &self,
        _: &dyn LoopContext,
        event: &mut BlocklessMenuStillValidEvent<'_>,
    ) {
        event.valid &= open_menus().iter().any(|menu| {
            let away = (0..3).map(|i| (event.eye[i] - menu.at[i]).powi(2));
            menu.player == event.player && !menu.gone && away.sum::<f64>() <= REACH_SQ
        });
    }
}
