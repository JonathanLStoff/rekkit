use blood_magic::sigil::holding::{self, SLOTS};
use blood_magic::world::Owner;
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};

use super::{network, screens, sigil, sigils_two};

const CURRENT: &str = "CurrentSigil";
const TITLE: &str = "Sigil of Holding";

static CYCLE_SENDER: std::sync::OnceLock<ToServer<Cycle>> = std::sync::OnceLock::new();

#[derive(PayloadCodec)]
pub struct Cycle {
    pub slot: VarInt,
    pub back: VarInt,
}

fn part_of(id: &str) -> Option<Box<dyn ItemPart>> {
    sigil::part_of(id).or_else(|| sigils_two::part_of(id))
}

fn key(field: &str, slot: i32) -> String {
    format!("{field}{slot}")
}

fn stored(holder: &ItemStack, slot: i32) -> Option<Stack> {
    let data = bridge::custom_data(holder);
    Some(Stack {
        item: data.get(&key("Item", slot))?.clone(),
        count: data.get(&key("Count", slot))?.parse().ok()?,
        damage: data
            .get(&key("Damage", slot))
            .and_then(|value| value.parse().ok())
            .unwrap_or(0),
        extra: data
            .get(&key("Extra", slot))
            .filter(|value| !value.is_empty())
            .cloned(),
    })
}

fn items(
    host: &mut dyn ServerHost,
    place: &ItemPlace,
) -> Option<Capability<dyn ResourceHandler<ItemResource>>> {
    place.capability(host, &ITEM_ITEMS)
}

fn held_in(host: &mut dyn ServerHost, place: &ItemPlace, slot: i32) -> Option<ItemStack> {
    let index = usize::try_from(slot).ok().filter(|_| slot < SLOTS)?;
    let handler = items(host, place)?;
    let resource = handler.resource(host, index)?;
    let count = handler.amount(host, index);
    resource.to_stack(count)
}

fn store(host: &mut dyn ServerHost, place: &ItemPlace, slot: i32, sigil: &ItemStack) -> bool {
    let (Ok(index), Some(handler)) = (usize::try_from(slot), items(host, place)) else {
        return false;
    };
    let done: Result<(), ()> = host.transaction(|host, tx| {
        if let Some(old) = handler.resource(host, index) {
            let count = handler.amount(host, index);
            if handler.extract(host, tx, index, &old, count) != count {
                return Err(());
            }
        }
        let put = handler.insert(host, tx, index, &ItemResource::of(sigil), sigil.count());
        if put == sigil.count() {
            Ok(())
        } else {
            Err(())
        }
    });
    done.is_ok()
}

fn migrate(host: &mut dyn ServerHost, place: &ItemPlace) {
    for slot in 0..SLOTS {
        let Some(old) = place
            .stack(&mut *host)
            .and_then(|holder| stored(&holder, slot))
        else {
            continue;
        };
        let Some(sigil) = Game::new(host).and_then(|game| game.engine(&old)) else {
            continue;
        };
        if held_in(host, place, slot).is_some() || !store(host, place, slot, &sigil) {
            continue;
        }
        if let Some(mut holder) = place.stack(&mut *host) {
            for field in ["Item", "Count", "Damage", "Extra"] {
                bridge::remove_custom_data(&mut holder, &key(field, slot));
            }
            set_place(host, place, &holder);
        }
    }
}

fn current(holder: &ItemStack) -> i32 {
    let stored = bridge::custom_data(holder)
        .get(CURRENT)
        .and_then(|value| value.parse().ok());
    holding::current(stored)
}

fn set_hand(host: &mut dyn ServerHost, player: u128, stack: &ItemStack) {
    let Some(entity) = host.player(player).map(|found| found.entity()) else {
        return;
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    if let Err(error) = living.set_equipment(host, EquipmentSlot::MainHand, Some(stack.clone())) {
        log::error!("the sigil of holding was not put in the hand: {error:?}");
    }
}

pub(super) fn set_place(host: &mut dyn ServerHost, place: &ItemPlace, stack: &ItemStack) {
    let old = place.stack(&mut *host);
    let done: Result<(), ()> = host.transaction(|host, tx| {
        if let Some(old) = &old
            && place.extract(host, tx, &ItemResource::of(old), old.count()) != old.count()
        {
            return Err(());
        }
        let put = place.insert(host, tx, &ItemResource::of(stack), stack.count());
        if put == stack.count() {
            Ok(())
        } else {
            Err(())
        }
    });
    if done.is_err() {
        log::error!("a stack was not written to its slot");
    }
}

fn hand_of(player: u128) -> ItemPlace {
    ItemPlace::PlayerHand {
        player,
        hand: Hand::Main,
    }
}

fn is_holder(host: &mut dyn ServerHost, stack: &ItemStack) -> bool {
    Game::new(host).is_some_and(|game| game.item_id(stack.item()) == holding::ITEM)
}

fn main_hand(host: &mut dyn ServerHost, player: u128) -> Option<ItemStack> {
    let entity = host.player(player)?.entity();
    host.living(entity)?
        .equipment(&*host, EquipmentSlot::MainHand)
}

fn bind_holder(host: &mut dyn ServerHost, stack: &ItemStack, player: u128) -> Option<ItemStack> {
    let item = Game::new(host)?.item_id(stack.item());
    if item != holding::ITEM {
        return None;
    }
    let name = host
        .player(player)
        .and_then(|found| found.name(&*host))
        .unwrap_or_default();
    let mut bound = stack.clone();
    let fresh = network::owner_of(&bound).is_none();
    if !network::bind(&mut bound, &item, Owner(player), &name, true) {
        return None;
    }
    if fresh {
        set_hand(host, player, &bound);
    }
    Some(bound)
}

fn inner_of(
    host: &mut dyn ServerHost,
    place: &ItemPlace,
    slot: i32,
) -> Option<(ItemStack, Box<dyn ItemPart>)> {
    let stack = held_in(host, place, slot)?;
    let id = Game::new(host)?.item_id(stack.item());
    if !holding::may_hold(&id) {
        return None;
    }
    Some((stack, part_of(&id)?))
}

fn ready(host: &mut dyn ServerHost, stack: &ItemStack, player: u128) -> Option<ItemStack> {
    bind_holder(host, stack, player)?;
    let place = hand_of(player);
    migrate(host, &place);
    place.stack(host)
}

fn open(host: &mut dyn ServerHost, player: u128, hand: Hand) -> Option<()> {
    let found = host.player(player)?;
    let mut menus = host.menu_keys().into_iter();
    let menu = menus.find(|&key| key.id(host) == holding::ITEM)?;
    let title = Text::literal(TITLE);
    let first = MenuReplace::CloseFirst;
    let window = found.open_mod_menu(host, menu, title, Vec::new(), None, first);
    let window = window.ok().flatten()?;
    let places = (0..SLOTS as usize).map(|slot| MenuSlotPlace::HeldItem { hand, slot });
    if let Err(error) = found.back_mod_menu_slots(host, window, places.collect()) {
        log::error!("the sigil of holding did not open: {error:?}");
        host.close_menu(player);
    }
    Some(())
}

fn settle(host: &mut dyn ServerHost, holder: &ItemStack, slot: i32, player: u128) {
    let now = main_hand(host, player).filter(|now| now.item() != holder.item());
    set_hand(host, player, holder);
    let Some(now) = now else {
        return;
    };
    let id = Game::new(host).map(|game| game.item_id(now.item()));
    if !id.is_some_and(|id| holding::may_hold(&id)) || !store(host, &hand_of(player), slot, &now) {
        log::error!("the sigil of holding kept its sigil: the part's result may not go in a slot");
    }
}

fn set_mode(holder: &mut ItemStack, mode: i32) {
    let mut data = bridge::custom_data(holder);
    data.insert(CURRENT.into(), mode.to_string());
    bridge::set_custom_data(holder, &data, None);
}

fn cycle_holder(host: &mut dyn ServerHost, player: u128, slot: i32, back: bool) {
    if !(0..9).contains(&slot) {
        return;
    }
    let place = ItemPlace::PlayerSlot { player, slot };
    let Some(mut holder) = place.stack(&mut *host) else {
        return;
    };
    if !is_holder(host, &holder) {
        return;
    }
    let mode = current(&holder);
    let next = if back {
        holding::prev(mode)
    } else {
        holding::next(mode)
    };
    set_mode(&mut holder, next);
    set_place(host, &place, &holder);
}

struct Holding;

#[mod_api::horizon_part]
impl ItemPart for Holding {

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let game = Game::new(&mut *host)?.with_player(event.player, None);
        if game.answered() {
            return Some(InteractionResult::Success);
        }
        let sneaking = game.is_sneaking();
        let holder = ready(host, event.stack, event.player)?;
        if sneaking {
            open(host, event.player, event.hand)?;
            return Some(InteractionResult::Success);
        }
        let slot = current(&holder);
        let (inner, part) = inner_of(host, &hand_of(event.player), slot)?;
        let player = event.player;

        set_hand(host, player, &inner);
        let mut inner_event = UseItemEvent {
            stack: &inner,
            hand: event.hand,
            player,
            player_entity_id: event.player_entity_id,
        };
        let result = part.use_item(HostSide::Server(&mut *host), &mut inner_event);
        settle(host, &holder, slot, player);
        result
    }

    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.hand != Hand::Main {
            return None;
        }
        let player = event.click.player;
        let holder = ready(host, event.stack, player)?;
        let slot = current(&holder);
        let (inner, part) = inner_of(host, &hand_of(player), slot)?;
        set_hand(host, player, &inner);
        let mut inner_event = OnItemUseFirstEvent {
            stack: &inner,
            click: event.click,
        };
        let result = part.on_item_use_first(host, &mut inner_event);
        settle(host, &holder, slot, player);
        result
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let holder = ready(host, event.stack, event.player)?;
        let slot = current(&holder);
        let (inner, part) = inner_of(host, &hand_of(event.player), slot)?;
        let player = event.player;
        set_hand(host, player, &inner);
        let mut inner_event = UseOnEvent {
            stack: &inner,
            pos: event.pos,
            face: event.face,
            hand: event.hand,
            hit: event.hit,
            player,
            player_entity_id: event.player_entity_id,
        };
        let result = part.use_on(HostSide::Server(&mut *host), &mut inner_event);
        settle(host, &holder, slot, player);
        result
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(player) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let place = ItemPlace::PlayerSlot {
            player,
            slot: event.slot,
        };

        let Some(holder) = place.stack(&mut *host) else {
            return;
        };
        if !is_holder(host, &holder) {
            return;
        }
        migrate(host, &place);
        for slot in 0..SLOTS {
            let Some((stack, part)) = inner_of(host, &place, slot) else {
                continue;
            };
            let Some(holder) = place.stack(&mut *host) else {
                return;
            };
            let mut inner_event = InventoryTickEvent {
                stack: &stack,
                slot: event.slot,
                selected: event.selected,
            };
            part.inventory_tick(host, &mut inner_event);
            let now = place.stack(&mut *host);
            match now.filter(|now| now.item() != holder.item()) {
                Some(now) => {
                    set_place(host, &place, &holder);
                    store(host, &place, slot, &now);
                }
                None if place.stack(&mut *host).is_none() => set_place(host, &place, &holder),
                None => {}
            }
        }
    }
}

#[mod_api::horizon_part]
impl MenuPart for Holding {

    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place &= holding::may_hold(&event.stack.item().id(host).to_string());
        }
    }

    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(&screens::HOLDING))
    }

    fn menu_screen_draw(&self, _: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        screens::draw(event.draw, event.origin, &screens::HOLDING);
    }
}

pub fn scroll(host: &mut dyn ClientHost, event: &mut MouseScrollingEvent) {
    let steps = event.accumulated[1];
    if steps == 0 || !host.playing() {
        return;
    }
    let sneaking = host
        .mapping("key.sneak")
        .ok()
        .flatten()
        .is_some_and(|key| key.down);
    let holds = host
        .local_held_stack(Hand::Main)
        .is_some_and(|held| held.item().id(&*host) == holding::ITEM);
    if !sneaking || !holds {
        return;
    }
    let Some(slot) = host.local_selected_slot().map(i32::from) else {
        return;
    };
    let Some(sender) = CYCLE_SENDER.get() else {
        return;
    };
    for _ in 0..steps.unsigned_abs() {
        let _ = sender.send(
            host,
            &Cycle {
                slot: VarInt(slot),
                back: VarInt(i32::from(steps > 0)),
            },
        );
    }
    event.cancelled = true;
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(holding::ITEM);
    r.item_container(&key, |_: &dyn Host| Some(SLOTS as u32));
    r.item_part(key, Holding);
    r.menu_part(holding::ITEM, Holding);
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let cycle = view.play_to_server_typed::<Cycle>(
        PayloadId("blood_magic:cycle_sigil".into()),
        |value, cx| {
            let player = cx.player().map_err(|error| format!("{error:?}"))?;
            let host = cx.server_host().map_err(|error| format!("{error:?}"))?;
            cycle_holder(host, player.uuid(), value.slot.0, value.back.0 != 0);
            Ok(())
        },
    );
    let _ = CYCLE_SENDER.set(cycle);
}
