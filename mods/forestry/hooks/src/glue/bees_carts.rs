//! The bee house and the apiary on rails (`EntityMinecartBeeHousingBase`): the game's own minecart
//! showing the block, with the housing and its bees kept on it. A minecart without them is never touched.

use super::bees::{self, HousingBlock, draw_housing, housing_screen, slot, work};
use super::{engine_stack, held, loose};
use fo::bees::housing::{Housing, Kind};
use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_hooks::{Game, machine};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

const MINECART: &str = "minecraft:minecart";
const RAILS: [&str; 4] = [
    "minecraft:rail",
    "minecraft:powered_rail",
    "minecraft:detector_rail",
    "minecraft:activator_rail",
];
/// A cart stands this far above its rail's block, as the game puts it.
const RAIL_TOP: f64 = 0.0625;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Cart {
    apiary: bool,
    housing: Housing,
    items: Vec<Option<Held>>,
}

impl Cart {
    fn kind(&self) -> Kind {
        if self.apiary {
            Kind::Apiary
        } else {
            Kind::BeeHouse
        }
    }
}

static CART: AttachmentType<Option<Cart>> = AttachmentType {
    namespace: "forestry",
    name: "bee_cart",
    default: Option::<Cart>::default,
    codec: Some(AttachmentCodec {
        encode: |cart| {
            let mut nbt = Compound::default();
            machine::store(&mut nbt, cart);
            Ok(nbt)
        },
        decode: |nbt| machine::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

/// The numbers of the open screen, for its gauge and its trouble.
#[derive(PayloadCodec)]
struct Shown {
    values: Vec<i32>,
}

struct Open {
    cart: u32,
    at: [f64; 3],
    last: Vec<i32>,
}

static SENDER: OnceLock<ToClient<Shown>> = OnceLock::new();
static SHOWN: Mutex<Vec<i32>> = Mutex::new(Vec::new());
/// The cart each player last opened.
static OPEN: Mutex<BTreeMap<u128, Open>> = Mutex::new(BTreeMap::new());
/// Our loaded carts by entity ID: one that is gone can no longer be asked what it held.
static LAST: Mutex<BTreeMap<u32, ([f64; 3], Cart)>> = Mutex::new(BTreeMap::new());

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One of the two cart items; it is also its cart's screen.
#[derive(Clone, Copy)]
struct CartItem {
    apiary: bool,
    shown: BlockKey,
}

impl CartItem {
    fn kind(self) -> Kind {
        if self.apiary {
            Kind::Apiary
        } else {
            Kind::BeeHouse
        }
    }
}

const fn id(apiary: bool) -> &'static str {
    if apiary {
        "forestry:minecart_apiary"
    } else {
        "forestry:minecart_beehouse"
    }
}

const fn block(apiary: bool) -> &'static str {
    if apiary {
        "forestry:apiary"
    } else {
        "forestry:bee_house"
    }
}

pub fn register(r: &mut dyn Registrar) {
    for apiary in [false, true] {
        let item = r.item_key(id(apiary));
        let shown = r.block_key(block(apiary));
        r.item_part(item, CartItem { apiary, shown });
        r.menu_part(id(apiary), CartItem { apiary, shown });
    }
    r.entity_capability(&ENTITY_ITEMS, MINECART, |host, cart, ()| {
        read(host, cart)?;
        let handler: Box<dyn ResourceHandler<ItemResource>> = Box::new(Slots(cart));
        Some(handler)
    });
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let sender =
        view.play_to_client_typed::<Shown>(PayloadId("forestry:bee_cart".into()), |value, _| {
            *lock(&SHOWN) = value.values;
            Ok(())
        });
    let _ = SENDER.set(sender);
}

fn read(host: &mut dyn ServerHost, cart: EntityRef) -> Option<Cart> {
    match CART.get_existing(host, Holder::Entity(cart.id())) {
        Ok(state) => state.flatten(),
        Err(error) => {
            log::error!("a bee cart was not read: {error:?}");
            None
        }
    }
}

fn write(host: &mut dyn ServerHost, cart: EntityRef, value: Cart) -> bool {
    let done = CART.set(host, Holder::Entity(cart.id()), Some(value));
    if let Err(error) = &done {
        log::error!("a bee cart was not saved: {error:?}");
    }
    done.is_ok()
}

#[mod_api::horizon_part]
impl ItemPart for CartItem {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if !RAILS.contains(&game.native_block(event.pos).as_str()) {
            return None;
        }
        let [x, y, z] = event.pos.map(f64::from);
        // Summoned first, so a failed summon takes nothing from the player.
        summon(game.host, [x + 0.5, y + RAIL_TOP, z + 0.5], self)?;
        if !game.is_creative() {
            game.consume_held();
        }
        Some(InteractionResult::Success)
    }
}

fn summon(host: &mut dyn ServerHost, at: [f64; 3], part: &CartItem) -> Option<()> {
    let dimension = host.dimension();
    let entity = host.summon(dimension, MINECART, at, Compound::default())?;
    let cart = host.entity(entity)?;
    let shown = host.block_state_default(part.shown);
    let shows = match (shown, host.minecart(cart)) {
        (Some(shown), Some(minecart)) => minecart.set_custom_display_block(host, Some(shown)),
        _ => false,
    };
    let state = Cart {
        apiary: part.apiary,
        housing: Housing::default(),
        items: vec![None; part.kind().slots()],
    };
    if !shows || !write(host, cart, state) {
        cart.discard(host);
        return None;
    }
    Some(())
}

/// A cart's items, which its screen shows.
struct Slots(EntityRef);

impl Slots {
    fn item(&self, host: &mut dyn ServerHost, index: usize) -> Option<(ItemResource, Held)> {
        let item = read(host, self.0)?.items.get(index)?.clone()?;
        let stack = engine_stack(&Game::new(host)?, &item)?;
        Some((ItemResource::of(&stack), item))
    }
}

impl ResourceHandler<ItemResource> for Slots {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        read(host, self.0).map_or(0, |cart| cart.items.len())
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        self.item(host, index).map(|(resource, _)| resource)
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        self.item(host, index).map_or(0, |(_, item)| item.count)
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> u32 {
        let (Some(cart), Some(stack)) = (read(host, self.0), resource.to_stack(1)) else {
            return 0;
        };
        let Some(game) = Game::new(host) else {
            return 0;
        };
        let item = held(&game, &stack);
        let fits = cart.kind().accepts(index, &item.item_id);
        if fits { item.max_stack_size } else { 0 }
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let most = self.capacity(host, index, resource);
        let was = self.item(host, index);
        if was.as_ref().is_some_and(|(there, _)| there != resource) {
            return 0;
        }
        let count = was.map_or(0, |(_, item)| item.count);
        let put = amount.min(most.saturating_sub(count));
        let (Some(mut cart), Some(stack)) = (read(host, self.0), resource.to_stack(1)) else {
            return 0;
        };
        let Some(mut item) = Game::new(host).map(|game| slot(&game, &stack)) else {
            return 0;
        };
        item.count = count + put;
        if put == 0 || index >= cart.items.len() {
            return 0;
        }
        cart.items[index] = Some(item);
        if write(host, self.0, cart) { put } else { 0 }
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let Some((there, mut item)) = self.item(host, index) else {
            return 0;
        };
        let Some(mut cart) = read(host, self.0).filter(|_| there == *resource) else {
            return 0;
        };
        let taken = amount.min(item.count);
        item.count -= taken;
        cart.items[index] = (item.count > 0).then_some(item);
        if write(host, self.0, cart) { taken } else { 0 }
    }
}

/// A minecart's own tick: the bees of one of ours work where it is.
pub fn entity_tick_pre(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    if event.kind != MINECART {
        return;
    }
    let Some(cart) = host.entity(event.entity) else {
        return;
    };
    let Some(mut state) = read(host, cart) else {
        return;
    };
    let (Some(at), Some(level)) = (cart.position(&*host), host.level(event.dimension)) else {
        return;
    };
    let before = state.clone();
    let kind = state.kind();
    state.housing.slots = std::mem::take(&mut state.items);
    let pos = at.map(|along| along.floor() as i32);
    work(
        &mut Game::at(host, level),
        pos,
        &mut state.housing,
        kind,
        None,
    );
    state.items = std::mem::take(&mut state.housing.slots);
    let values = bees::data(&state.housing);
    if state != before {
        write(host, cart, state.clone());
    }
    lock(&LAST).insert(event.entity, (at, state));
    for (player, open) in lock(&OPEN).iter_mut() {
        if open.cart != event.entity {
            continue;
        }
        open.at = at;
        if open.last != values
            && let (Some(sender), Some(player)) = (SENDER.get(), host.player(*player))
            && sender
                .send(
                    host,
                    player,
                    &Shown {
                        values: values.clone(),
                    },
                )
                .is_ok()
        {
            open.last.clone_from(&values);
        }
    }
}

/// A cart that is gone for good leaves its bees, and one that was broken its block beside the
/// game's minecart (`killMinecart`, `setDead`).
pub fn left(host: &mut dyn ServerHost, event: &EntityLeaveLevelEvent<'_>) {
    if event.kind != MINECART {
        return;
    }
    let Some((at, cart)) = lock(&LAST).remove(&event.entity) else {
        return;
    };
    lock(&OPEN).retain(|_, open| open.cart != event.entity);
    if !event.reason.should_destroy() {
        return;
    }
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    let mut game = Game::at(host, level);
    let broken = event.reason == LeaveReason::Killed;
    let housing = broken.then(|| Held::new(block(cart.apiary), 1));
    for item in cart.items.iter().flatten().chain(&housing) {
        game.pop_resource(at.map(|along| along.floor() as i32), loose(item));
    }
}

/// A click on one of our carts opens it; nobody rides it.
pub fn interact(
    host: &mut dyn ServerHost,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    if event.kind != MINECART {
        return None;
    }
    let cart = host.entity(event.entity as u32)?;
    let state = read(host, cart)?;
    let uuid = host.acting_player()?.uuid();
    let player = host.player(uuid)?;
    let id = id(state.apiary);
    let menu = host
        .menu_keys()
        .into_iter()
        .find(|key| key.id(&*host) == id)?;
    let title = Text::translate(format!("item.{}", id.replace(':', ".")), Vec::new());
    let window = player
        .open_mod_menu(host, menu, title, Vec::new(), None, MenuReplace::CloseFirst)
        .ok()
        .flatten()?;
    let places =
        (0..state.items.len()).map(|slot| MenuSlotPlace::EntityItems { entity: cart, slot });
    if let Err(error) = player.back_mod_menu_slots(host, window, places.collect()) {
        log::error!("{id} did not open: {error:?}");
        host.close_menu(uuid);
        return None;
    }
    let at = cart.position(&*host)?;
    let now = Open {
        cart: cart.id(),
        at,
        last: Vec::new(),
    };
    lock(&OPEN).insert(uuid, now);
    Some(InteractionResult::SuccessServer)
}

pub fn forget() {
    lock(&LAST).clear();
    lock(&OPEN).clear();
}

#[mod_api::horizon_part]
impl MenuPart for CartItem {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if matches!(event.container, MenuContainer::Main) {
            let id = event.stack.item().id(host).to_string();
            event.may_place &= self.kind().accepts(event.slot, &id);
        }
    }

    fn blockless_menu_still_valid(
        &self,
        _: &dyn LoopContext,
        event: &mut BlocklessMenuStillValidEvent<'_>,
    ) {
        event.valid = lock(&OPEN).get(&event.player).is_some_and(|open| {
            let far: f64 = (0..3).map(|i| (event.eye[i] - open.at[i]).powi(2)).sum();
            far < 64.0
        });
    }

    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(housing_screen(self.kind()))
    }

    fn menu_screen_draw(&self, _: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let (sheet, title) = HousingBlock(self.kind()).sheet();
        draw_housing(event.draw, event.origin, &lock(&SHOWN), sheet, title);
    }
}
