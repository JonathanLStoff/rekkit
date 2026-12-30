use super::pipes::LINKED;
use super::teleport::{self, FREQUENCY, RECEIVES};
use super::{int, items, on};
use ap::screens::{Face, MODE, SWITCH, cell, row_y};
use ap::{filter, network};
use mod_api::*;
use rekkit_core::inventory::ItemStack as Stack;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Game, bridge, game, machine};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

const FILTERS: &str = "filters";
pub const EXCLUDE: &str = "exclude";

static FILTERING: LazyLock<Mutex<HashMap<u128, i32>>> = LazyLock::new(Mutex::default);

const OWN_SLOTS: usize = 1;

fn menu(face: Face) -> String {
    format!("additional_pipes:{}", face.name())
}

pub fn register(r: &mut dyn Registrar) {
    for face in Face::ALL {
        r.menu_part(&menu(face), PipeMenu(face));
    }
}

pub fn open(game: &mut Game, player: u128, pos: [i32; 3], face: Face) -> bool {
    let (host, name) = (&mut *game.host, menu(face));
    let menu = host
        .menu_keys()
        .into_iter()
        .find(|key| key.id(host) == name);
    let (Some(menu), Some(player)) = (menu, host.player(player)) else {
        return false;
    };
    let title = Text::literal("");
    let first = MenuReplace::CloseFirst;
    let window = player.open_mod_menu(host, menu, title, Vec::new(), Some(pos), first);
    if let Err(error) = &window {
        log::error!("the pipe at {pos:?} did not open: {error:?}");
    }
    let window = window.ok().flatten();
    if let (Face::AdvancedWood, Some(window), Ok(mut open)) = (face, window, FILTERING.lock()) {
        open.insert(player.uuid(), window);
    }
    window.is_some()
}

pub fn closed(player: u128, window: i32) {
    if let Ok(mut open) = FILTERING.lock()
        && open.get(&player) == Some(&window)
    {
        open.remove(&player);
    }
}

pub fn clicked(host: &mut dyn ServerHost, event: &MenuClickedEvent) {
    const PICKUP: i32 = 0;
    let (player, window) = (event.uuid, event.window);
    let ours = FILTERING
        .lock()
        .is_ok_and(|open| open.get(&player) == Some(&window));
    let index = usize::try_from(event.slot).ok();
    let slot = match index.and_then(|index| index.checked_sub(OWN_SLOTS)) {
        Some(index @ 0..27) => index as i32 + 9,
        Some(index @ 27..36) => index as i32 - 27,
        _ => return,
    };
    if !ours || event.mode != PICKUP {
        return;
    }
    let Some(menu) = host.menu(player, window) else {
        return;
    };
    let (slot, cursor) = (ItemPlace::PlayerSlot { player, slot }, menu.cursor());
    let one = event.button == 1;
    let done = match (slot.stack(host), cursor.stack(host)) {
        (Some(there), None) => {
            let count = there.count();
            let count = if one { count.div_ceil(2) } else { count };
            shift(host, &slot, &cursor, &there, count)
        }
        (there, Some(held))
            if there
                .as_ref()
                .is_none_or(|there| ItemResource::of(there) == ItemResource::of(&held)) =>
        {
            let Some(most) =
                Game::new(host).map(|game| bridge::stack(&game.stack(&held)).max_stack_size)
            else {
                return;
            };
            let room = most.saturating_sub(there.map_or(0, |there| there.count()));
            let count = if one { 1 } else { held.count() }.min(room);
            if count == 0 {
                return;
            }
            shift(host, &cursor, &slot, &held, count)
        }
        (Some(there), Some(held)) => swap(host, [&slot, &cursor], [&there, &held]),
        (None, _) => Ok(()),
    };
    if done.is_err() {
        log::warn!("a click on inventory slot {} moved nothing", event.slot);
    }
}

fn shift(
    host: &mut dyn ServerHost,
    from: &ItemPlace,
    to: &ItemPlace,
    stack: &ItemStack,
    count: u32,
) -> Result<(), ()> {
    let what = ItemResource::of(stack);
    host.transaction(|host, tx| {
        let whole = from.extract(host, tx, &what, count) == count
            && to.insert(host, tx, &what, count) == count;
        whole.then_some(()).ok_or(())
    })
}

fn swap(
    host: &mut dyn ServerHost,
    places: [&ItemPlace; 2],
    stacks: [&ItemStack; 2],
) -> Result<(), ()> {
    let whats = stacks.map(ItemResource::of);
    let counts = stacks.map(ItemStack::count);
    host.transaction(|host, tx| {
        let out = (0..2).all(|i| places[i].extract(host, tx, &whats[i], counts[i]) == counts[i]);
        let whole = out
            && (0..2).all(|i| places[1 - i].insert(host, tx, &whats[i], counts[i]) == counts[i]);
        whole.then_some(()).ok_or(())
    })
}

pub fn filters(nbt: &Compound) -> Vec<Option<Stack>> {
    machine::get(nbt, FILTERS).unwrap_or_default()
}

fn behind(host: &dyn ClientHost) -> Option<Compound> {
    let level = host.client_session().client_level()?;
    host.block_entity(level, host.screen_pos()?)?.data(host)
}

fn press(face: Face, nbt: &mut Compound, button: usize, held: Option<Stack>) {
    match face {
        Face::Teleport if button == SWITCH => {
            let receives = !on(nbt, RECEIVES);
            nbt.insert(RECEIVES.into(), Tag::Byte(receives.into()));
        }
        Face::Teleport => {
            let frequency = network::step(int(nbt, FREQUENCY), button);
            nbt.insert(FREQUENCY.into(), Tag::Int(frequency));
        }
        Face::Distributor => {
            let mut turns = items::turns(nbt);
            turns.press(button);
            items::set_turns(nbt, &turns);
        }
        Face::AdvancedWood if button == MODE => {
            let exclude = !on(nbt, EXCLUDE);
            nbt.insert(EXCLUDE.into(), Tag::Byte(exclude.into()));
        }
        Face::AdvancedWood => {
            let mut filters = filters(nbt);
            filters.resize(filter::SLOTS, None);
            if let Some(cell) = filters.get_mut(button) {
                *cell = held.map(|stack| Stack { count: 1, ..stack });
            }
            machine::put(nbt, FILTERS, &filters);
        }
    }
}

struct PipeMenu(Face);

#[mod_api::horizon_part]
impl MenuPart for PipeMenu {

    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place = false;
        }
    }

    fn blockless_menu_still_valid(
        &self,
        _: &dyn LoopContext,
        event: &mut BlocklessMenuStillValidEvent<'_>,
    ) {
        let Some(pos) = event.pos else {
            return;
        };
        let far = (0..3).map(|i| (event.eye[i] - f64::from(pos[i]) - 0.5).powi(2));
        event.valid = far.sum::<f64>() <= 64.0;
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let (Some(pos), Ok(button)) = (event.context.pos, usize::try_from(event.context.id)) else {
            return;
        };
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let kind = ap::Kind::from_id(&game.native_block(pos));
        let known = kind.and_then(Face::of) == Some(self.0);
        if !known || button >= self.0.buttons().len() {
            return;
        }
        let held = event
            .carried
            .as_ref()
            .map(|stack| bridge::stack(&game.stack(stack)));
        game.native_with_mod_block_entity(pos, |entity| {
            press(self.0, &mut entity.nbt, button, held);
        });
        game.sync(pos);
    }

    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {

        const AWAY: f32 = -9999.0;
        let [width, height] = self.0.size();
        let [inventory_x, inventory_y] = match self.0 {
            Face::AdvancedWood => [8.0, 76.0],
            _ => [AWAY, AWAY],
        };
        Some(Screen {
            width,
            height,
            slots: vec![Some([AWAY, AWAY])],
            inventory_x,
            inventory_y,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn menu_screen_click(
        &self,
        _: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        self.0.hit(event.at).map(|button| button as i32)
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let nbt = behind(host).unwrap_or_default();
        let texture = match self.0 {
            Face::Teleport => "additional_pipes:gui/teleport",
            Face::Distributor => "additional_pipes:gui/distributor",
            Face::AdvancedWood => "additional_pipes:gui/advanced_wood",
        };
        let mut page = Page::new(event.draw, event.origin, texture, self.0.size());
        let buttons = self.0.buttons();
        match self.0 {
            Face::Teleport => {
                for (rect, step) in buttons.iter().zip(network::STEPS) {
                    page.button(*rect, &format!("{step:+}"));
                }
                page.button(buttons[SWITCH], "Switch");
                let frequency = int(&nbt, FREQUENCY);
                page.text(&format!("Frequency: {frequency}"), [8.0, 6.0], LABEL);
                let linked = int(&nbt, LINKED);
                page.text(&format!("Connected Pipes: {linked}"), [100.0, 6.0], LABEL);
                let receives = on(&nbt, RECEIVES);
                page.text(&format!("Can Receive: {receives}"), [8.0, 42.0], LABEL);
                let owner = teleport::owner(&nbt);
                page.text(&format!("Owner: {owner}"), [8.0, 75.0], LABEL);
            }
            Face::Distributor => {
                for (i, rect) in buttons.iter().enumerate() {
                    page.button(*rect, if i % 2 == 0 { "-" } else { "+" });
                }
                for (row, number) in items::turns(&nbt).numbers.iter().enumerate() {
                    page.button([53.0, row_y(row), 30.0, 17.0], &number.to_string());
                }
            }
            Face::AdvancedWood => {
                let mode = match on(&nbt, EXCLUDE) {
                    true => "These items are excluded",
                    false => "These items are required",
                };
                page.button(buttons[MODE], mode);
                page.text("Filters", [8.0, 6.0], LABEL);
                page.text("Inventory", [8.0, 66.0], LABEL);
                for (slot, stack) in filters(&nbt).iter().enumerate() {
                    let Some(stack) = stack else { continue };
                    let stack = bridge::engine_stack(stack);
                    let key = Identifier::parse(&stack.item).ok();
                    let key = key.and_then(|id| host.item_key(&id));
                    if let Some(shown) = key.and_then(|key| game::build(key, &stack)) {
                        let [x, y, ..] = cell(slot);
                        let at = [event.origin[0] + x, event.origin[1] + y];
                        event.draw.item_stack(&shown, at, 16.0);
                    }
                }
            }
        }
    }
}
