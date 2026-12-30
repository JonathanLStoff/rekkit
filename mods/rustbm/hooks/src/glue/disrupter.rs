use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::page::{LABEL, Page};

use super::field::{self, Field};
use super::handheld::{self, custom_data};
use super::machine;

const DISRUPTER: &str = "rustbm:signal_disrupter";
const DETECTOR: &str = "rustbm:proximity_detector";

const MENU: &str = "rustbm:signal_disrupter";
const TITLE: &str = "Frequency";
const SIZE: [f32; 2] = [176.0, 166.0];
const CUSTOM_DATA: &str = "minecraft:custom_data";
const FREQUENCY: &str = "frequency";

static FIELD: Field = Field {
    rect: [80.0, 50.0, 40.0, 12.0],
    digits: 4,
    minus: false,
    range: [0, 9999],
};

const CAPACITY: f64 = 80_000.0;

const PERIOD: i64 = 20;
const DRAIN: f64 = 20.0;

const INVENTORY: usize = 36;

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(DISRUPTER);
    r.item_part(key, Disrupter);
    r.menu_part(MENU, FrequencyMenu);
    handheld::charge_item(r, DISRUPTER, CAPACITY);
}

pub(super) fn carried(host: &dyn ServerHost, player: PlayerRef) -> Vec<u16> {
    player
        .inventory_slots(host)
        .unwrap_or_default()
        .into_iter()
        .filter(|(slot, _)| (*slot as usize) < INVENTORY)
        .filter(|(_, stack)| &*stack.item().id(host) == DISRUPTER)
        .map(|(_, stack)| u16::try_from(machine::int(&custom_data(&stack), FREQUENCY)).unwrap_or(0))
        .collect()
}

pub fn entity_tick_pre(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    let due = Game::new(host).is_some_and(|game| game.game_time().rem_euclid(PERIOD) == 0);
    if !due {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let Some(player) = host.living(entity).and_then(|living| living.player(&*host)) else {
        return;
    };
    let Some(slots) = player.inventory_slots(&*host) else {
        return;
    };
    for (slot, stack) in slots {
        if &*stack.item().id(&*host) != DISRUPTER {
            continue;
        }
        let have = handheld::joules(&stack);
        if have <= 0.0 {
            continue;
        }
        let mut drained = stack.clone();
        handheld::set_joules(&mut drained, (have - DRAIN).max(0.0));
        if let Err(error) = player.set_inventory_slot(host, slot, Some(drained)) {
            log::error!("the disrupter's joules were not kept: {error:?}");
        }
    }
}

struct Disrupter;

#[mod_api::horizon_part]
impl ItemPart for Disrupter {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        super::designators::frequency_line(event);
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };

        if Game::new(host)?.with_player(event.player, None).answered() {
            return None;
        }
        open(host, event.player);
        Some(InteractionResult::Success)
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        copy(host, event)
    }
}

fn open(host: &mut dyn ServerHost, uuid: u128) {
    let Some(player) = host.player(uuid) else {
        return;
    };
    let mut menus = host.menu_keys().into_iter();
    let Some(menu) = menus.find(|&key| key.id(host) == MENU) else {
        return;
    };
    let title = Text::literal(TITLE);
    let first = MenuReplace::CloseFirst;
    if let Err(error) = player.open_mod_menu(host, menu, title, Vec::new(), None, first) {
        log::error!("{MENU} did not open: {error:?}");
    }
}

struct FrequencyMenu;

#[mod_api::horizon_part]
impl MenuPart for FrequencyMenu {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: vec![Some([-9999.0, -9999.0])],
            inventory_x: -9999.0,
            inventory_y: -9999.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn menu_screen_click(
        &self,
        host: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        field::click(host, std::slice::from_ref(&FIELD), event.at);
        None
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let mut page = Page::new_half(event.draw, event.origin, "rustbm:gui/gui_empty", SIZE);
        page.text(TITLE, [62.0, 6.0], LABEL);
        page.text("Frequency:", [15.0, 52.0], LABEL);
        field::draw(&mut page, host, 0, &FIELD, held_frequency(host));
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let Some((0, c)) = field::split(event.context.id) else {
            return;
        };
        let uuid = event.context.player;
        for hand in [Hand::Main, Hand::Off] {
            let place = ItemPlace::PlayerHand { player: uuid, hand };
            let Some(stack) = place.stack(&mut *host) else {
                continue;
            };
            if &*stack.item().id(&*host) != DISRUPTER {
                continue;
            }
            let current = machine::int(&custom_data(&stack), FREQUENCY);
            let value = field::clamp(&FIELD, field::edit(current, &FIELD, c));
            if value != current {
                let mut disrupter = stack.clone();
                set_frequency(&mut disrupter, value);
                let _ = host.transaction(|host, tx| {
                    Ok::<bool, ()>(place.edit(host, tx, |slot| *slot = disrupter))
                });
            }
            return;
        }
    }
}

fn held_frequency(host: &dyn ClientHost) -> i32 {
    [EquipmentSlot::MainHand, EquipmentSlot::OffHand]
        .into_iter()
        .filter_map(|slot| host.local_equipment(slot))
        .find(|stack| &*stack.item().id(host) == DISRUPTER)
        .map_or(0, |stack| machine::int(&custom_data(&stack), FREQUENCY))
}

fn copy(host: &mut dyn ServerHost, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    if !game.is_sneaking() || game.native_block(event.pos) != DETECTOR {
        return None;
    }
    let frequency = game
        .native_with_mod_block_entity(event.pos, |entity| machine::int(&entity.nbt, FREQUENCY))?;
    let mut disrupter = event.stack.clone();
    set_frequency(&mut disrupter, frequency);
    let held = game.stack(&disrupter);
    game.set_held(&held);
    game.native_chat(&format!("Signal disrupter frequency Set: {frequency}"));
    game.answer()
}

fn set_frequency(stack: &mut ItemStack, value: i32) {
    let mut data = custom_data(stack);
    data.insert(FREQUENCY.into(), Tag::Int(value));
    let mut patch = Compound::default();
    patch.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    if let Err(error) = stack.apply_components(&patch) {
        log::error!("the frequency was not kept: {error:?}");
    }
}
