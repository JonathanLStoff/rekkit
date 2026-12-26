//! The cropnalyzer (`HandHeldCropnalyzer`): a right click on a crop tells its scan to the player;
//! one in the air opens its three slots, where a seed is scanned a level at a time with the EU of
//! a battery.

use super::{crops, kit};
use ic2::crops::{cards, seeds};
use ic2::energy::electric_item;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::page::Page;

const ANALYZER: &str = "inrustrialcraft_2:cropnalyzer";
const TITLE: &str = "Cropnalyzer";
const SLOTS: usize = 3;
/// The slots (`ContainerCropnalyzer`): the seed, what was scanned, the battery.
const SEED: usize = 0;
const DONE: usize = 1;
const BATTERY: usize = 2;
/// The tier of battery it takes EU from.
const TIER: i32 = 2;

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(ANALYZER);
    r.item_container(&item, |_: &dyn Host| Some(SLOTS as u32));
    r.item_part(item, Analyzer);
    r.menu_part(ANALYZER, Analyzer);
    let crop = r.block_key(crops::CROP);
    r.block_part(crop, AnalyzerFirst);
}

struct Analyzer;

/// The crop's own click comes before the item's: this comes before both.
struct AnalyzerFirst;

#[mod_api::horizon_part]
impl BlockPart for AnalyzerFirst {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let game = Game::new(host)?;
        if game.item_id(held.item()) != ANALYZER {
            return None;
        }
        let mut game = game.with_player(event.click.player, Some(held));
        let plant = crops::load(&mut game, event.click.pos)?;
        let text = seeds::scanned_text(
            plant.card(),
            plant.growth,
            plant.gain,
            plant.resistance,
            plant.scan,
        )
        .unwrap_or_else(|| "Unknown Crop".to_string());
        game.native_chat(&text);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl ItemPart for Analyzer {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let game = Game::new(&mut *host)?.with_player(event.player, None);
        if game.answered() {
            return Some(InteractionResult::Success);
        }
        let player = host.player(event.player)?;
        let mut menus = host.menu_keys().into_iter();
        let menu = menus.find(|&key| key.id(host) == ANALYZER)?;
        let title = Text::literal(TITLE);
        let first = MenuReplace::CloseFirst;
        let window = player.open_mod_menu(host, menu, title, Vec::new(), None, first);
        let window = window.ok().flatten()?;
        let hand = event.hand;
        let places = (0..SLOTS).map(|slot| MenuSlotPlace::HeldItem { hand, slot });
        if let Err(error) = player.back_mod_menu_slots(host, window, places.collect()) {
            log::error!("{ANALYZER} did not open: {error:?}");
            host.close_menu(event.player);
        }
        Some(InteractionResult::Success)
    }
}

/// `tickCallback`: a seed goes to the second slot a level wiser, for the EU of that level; one that
/// has nothing left to tell goes there as it is.
fn scan(
    host: &dyn Host,
    mut seed: ItemStack,
    battery: Option<ItemStack>,
) -> Option<[Option<ItemStack>; 2]> {
    let mut known = crops::seed_of(&seed)?;
    let Some(cost) = seeds::scan_charge(known.scan) else {
        return Some([Some(seed), battery]);
    };
    let mut battery = battery.filter(|item| item.count() == 1)?;
    let charge = kit::charge_of(&battery);
    let spec = electric_item::spec(&battery.item().id(host).to_string())?;
    if electric_item::discharge(spec, charge, cost, TIER, true) < cost {
        return None;
    }
    kit::set_charge(&mut battery, charge - cost);
    known.scan += 1;
    crops::set_seed(&mut seed, &known);
    Some([Some(seed), Some(battery)])
}

#[mod_api::horizon_part]
impl MenuPart for Analyzer {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        let id = event.stack.item().id(host).to_string();
        event.may_place &= match event.slot {
            SEED => id == seeds::SEED_ITEM,
            DONE => false,
            _ => kit::is_battery(&id),
        };
    }

    fn menu_slot_changed(&self, host: &dyn Host, event: &mut MenuSlotChangedEvent<'_>) {
        let slot = |at| event.context.slot(MenuContainer::Main, at).cloned();
        let (Some(seed), None) = (slot(SEED), slot(DONE)) else {
            return;
        };
        if let Some([seed, battery]) = scan(host, seed, slot(BATTERY)) {
            event.writes.push(MenuSlotWrite::new(SEED, None));
            event.writes.push(MenuSlotWrite::new(DONE, seed));
            event.writes.push(MenuSlotWrite::new(BATTERY, battery));
        }
    }

    /// The original shows only the hotbar; the whole inventory begins where that was.
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: kit::SIZE[0],
            height: kit::SIZE[1] + 58.0,
            slots: vec![Some([8.0, 7.0]), Some([41.0, 7.0]), Some([152.0, 7.0])],
            inventory_x: 8.0,
            inventory_y: 142.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        // The whole menu: the seed slots, the text and the inventory below them (`menu_screen`'s height).
        let size = [kit::SIZE[0], kit::SIZE[1] + 58.0];
        let mut page = Page::new(
            event.draw,
            event.origin,
            "inrustrialcraft_2:gui/gui_cropnalyzer",
            size,
        );
        page.text(TITLE, [74.0, 11.0], 0);
        let menu = host.screen_menu();
        let Some(seed) = menu.and_then(|menu| menu.slot(host, DONE)).flatten() else {
            return;
        };
        // A dark display under the light text; the title above stays on the panel.
        page.fill([4.0, 30.0, 168.0, 110.0], 0xFF_1E232A);
        const WHITE: u32 = 0xFF_FFFF;
        let known = crops::seed_of(&seed);
        let card = known.as_ref().and_then(|seed| cards::card(&seed.card));
        let (Some(known), Some(card)) = (known, card) else {
            return;
        };
        if known.scan <= 0 {
            page.text(seeds::LABELS[0], [8.0, 37.0], WHITE);
            return;
        }
        page.text(card.title, [8.0, 37.0], WHITE);
        if known.scan >= 2 {
            let tier = seeds::tier_text(card.tier);
            page.text(&format!("{}{tier}", seeds::LABELS[1]), [8.0, 50.0], WHITE);
            page.text(seeds::LABELS[2], [8.0, 73.0], WHITE);
            page.text(card.discovered_by, [8.0, 86.0], WHITE);
        }
        if known.scan >= 3 {
            let [first, second] = card.described();
            page.text(&first, [8.0, 109.0], WHITE);
            page.text(&second, [8.0, 122.0], WHITE);
        }
        if known.scan >= 4 {
            let stats = [
                (known.growth, 0xAD_FF2F, 37.0),
                (known.gain, 0xEE_C900, 73.0),
                (known.resistance, 0x00_CED1, 109.0),
            ];
            for (label, (value, colour, y)) in seeds::LABELS[3..].iter().zip(stats) {
                page.text(label, [118.0, y], colour);
                page.text(&value.to_string(), [118.0, y + 13.0], colour);
            }
        }
    }
}
