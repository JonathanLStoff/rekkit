//! The personal blocks (`ic2/core/block/personal`): the safe, the Trade-O-Mat and the Energy-O-Mat.
//! Only the owner opens one; the rules are in `ic2::personal`.

use super::{eu, kit, net};
use ic2::Direction;
use ic2::personal::{self, Pile};
use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, machine};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Mutex;

const SAFE_SLOTS: usize = 54;
/// The slots of an inventory that a Trade-O-Mat trades into: a chest has 27, a safe 54.
const BIG: usize = 18;
const WANT: usize = 0;
const OFFER: usize = 1;
const INPUT: usize = 2;
const OUTPUT: usize = 3;
const REFERENCE: usize = 0;
const PAY: usize = 1;
const UPGRADE: usize = 2;
/// The menu carries 16 bits a number, so what its screen shows goes in two.
const HALF: i32 = 10_000;
/// The price buttons of `GuiEnergyOMatOpen`: where each is, and what it adds.
const BUTTONS: [([f32; 2], i32); 4] = [
    ([112.0, 43.0], -1000),
    ([140.0, 43.0], -100),
    ([112.0, 55.0], 1000),
    ([140.0, 55.0], 100),
];
const BUTTON: [f32; 2] = [28.0, 12.0];
const STORAGE: &str = "inrustrialcraft_2:energy_storage_upgrade";
const TRANSFORMER: &str = "inrustrialcraft_2:transformer_upgrade";
const SAFE: &str = "inrustrialcraft_2:personal_safe";

#[derive(Clone, Copy)]
enum Kind {
    Safe,
    Trade,
    Energy,
}

const KINDS: [Kind; 3] = [Kind::Safe, Kind::Trade, Kind::Energy];

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Safe => "personal_safe",
            Kind::Trade => "trade_o_mat",
            Kind::Energy => "energy_o_mat",
        }
    }

    /// The slots only the owner may touch.
    fn locked(self) -> &'static [i32] {
        match self {
            Kind::Safe => &[],
            Kind::Trade => &[WANT as i32, OFFER as i32],
            Kind::Energy => &[REFERENCE as i32, UPGRADE as i32],
        }
    }

    fn title(self) -> &'static str {
        match self {
            Kind::Safe => "Personal Safe",
            Kind::Trade => "Trade-O-Mat",
            Kind::Energy => "Energy-O-Mat",
        }
    }
}

/// What a personal block keeps between ticks: its owner, and the counters its screen shows.
#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Personal {
    owner: Option<u128>,
    trades: i32,
    price: i32,
    paid: i32,
    /// The buffer of an Energy-O-Mat as its last tick left it: what is above that came in since.
    held: i32,
}

impl Default for Personal {
    fn default() -> Self {
        Self {
            owner: None,
            trades: 0,
            price: personal::PRICE,
            paid: 0,
            held: 0,
        }
    }
}

/// Who has another player's Trade-O-Mat or Energy-O-Mat open, with the slots that are not theirs
/// to touch (the original's closed screens).
static GUESTS: Mutex<BTreeMap<u128, &'static [i32]>> = Mutex::new(BTreeMap::new());

/// Any other screen ends the visit.
pub fn opening(player: u128) {
    if let Ok(mut guests) = GUESTS.lock() {
        guests.remove(&player);
    }
}

/// Whether a click is one a guest may not make: on the owner's slots, or one that reaches them
/// from elsewhere (a shift click, gathering with a double click).
pub fn refuses(event: &ContainerClickEvent<'_>) -> bool {
    const SHIFT: i32 = 1;
    const GATHER: i32 = 6;
    let Ok(guests) = GUESTS.lock() else {
        return false;
    };
    let locked = guests.get(&event.player).filter(|_| event.window != 0);
    locked
        .is_some_and(|locked| locked.contains(&event.slot) || matches!(event.mode, SHIFT | GATHER))
}

/// Whether `player` may take the block at `pos` away; everyone may if it is not a personal one, or
/// nobody owns it.
pub fn may_take(game: &mut Game, pos: [i32; 3], player: u128) -> bool {
    let id = game.native_block(pos);
    let name = id.strip_prefix("inrustrialcraft_2:");
    if !KINDS.iter().any(|kind| Some(kind.name()) == name) {
        return true;
    }
    let owner = game.native_with_mod_block_entity(pos, |other| {
        machine::load::<Personal>(&other.nbt).and_then(|state| state.owner)
    });
    owner.flatten().is_none_or(|owner| owner == player)
}

pub fn register(r: &mut dyn Registrar) {
    for kind in KINDS {
        let name = kind.name();
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, PersonalBlock(kind)) {
            log::error!("inrustrialcraft_2:{name}: {error:?}");
        }
        match kind {
            Kind::Safe => {
                let own: Vec<usize> = (0..SAFE_SLOTS).collect();
                let container = r.block_key(&format!("inrustrialcraft_2:{name}"));
                r.block_container(
                    &container,
                    ModContainer {
                        slots: own.len(),
                        menu: Some("inrustrialcraft_2:generic_9x6".into()),
                        inputs: own.clone(),
                        outputs: own.clone(),
                        faces: std::array::from_fn(|_| own.clone()),
                    },
                );
            }
            Kind::Trade => {
                kit::container(r, name, 4, [&[OUTPUT], &[INPUT], &[INPUT]]);
            }
            Kind::Energy => {
                kit::container(r, name, 3, [&[PAY], &[PAY], &[PAY]]);
                eu::joins(r, &entity, |game, pos, side| side == kit::facing(game, pos));
            }
        }
    }
}

struct PersonalBlock(Kind);

#[mod_api::horizon_part]
impl BlockPart for PersonalBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(kit::level_toward_player(level, event))
    }

    /// Only the owner opens it; a first user becomes the owner (`canAccess`).
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let operator = player.permission_level(host) >= Some(2);
        let game = Game::new(host)?;
        let mut game = game.with_player(event.click.player, None);
        let (pos, uuid) = (event.click.pos, event.click.player);
        let owner = game.native_with_mod_block_entity(pos, |other| {
            let mut state: Personal = machine::load(&other.nbt).unwrap_or_default();
            let mine = personal::claim(&mut state.owner, uuid);
            machine::store(&mut other.nbt, &state);
            mine
        })?;
        if !owner && !operator && matches!(self.0, Kind::Safe) {
            game.native_chat(&format!("This {} belongs to someone else.", self.0.title()));
            return Some(InteractionResult::Success);
        }
        let opened = game.open_menu(pos, player);
        if let (true, false, Ok(mut guests)) = (opened, owner, GUESTS.lock()) {
            guests.insert(uuid, self.0.locked());
        }
        opened.then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PersonalBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        kit::ticked(host, event, |game, pos, entity| {
            tick(game, pos, entity, self.0)
        });
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(match self.0 {
            Kind::Safe => safe_screen(),
            Kind::Trade => kit::screen(&[[24.0, 17.0], [24.0, 53.0], [80.0, 17.0], [80.0, 53.0]]),
            Kind::Energy => kit::screen(&[[24.0, 17.0], [80.0, 17.0], [24.0, 53.0]]),
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let at = |i: usize| event.data.get(i).copied().unwrap_or(0);
        let number = at(0) * HALF + at(1);
        let (texture, size) = match self.0 {
            Kind::Safe => ("inrustrialcraft_2:gui/gui_personal_chest", [176.0, 222.0]),
            Kind::Trade => ("inrustrialcraft_2:gui/gui_trade_o_mat_open", kit::SIZE),
            Kind::Energy => ("inrustrialcraft_2:gui/gui_energy_o_mat_open", kit::SIZE),
        };
        let mut page = Page::new(event.draw, event.origin, texture, size);
        match self.0 {
            Kind::Safe => {
                page.title(self.0.title(), 176.0, 6.0);
                page.text("Inventory", [8.0, 128.0], LABEL);
            }
            Kind::Trade => {
                kit::labels(&mut page, self.0.title());
                page.text("Performed", [112.0, 20.0], LABEL);
                page.text("Trades:", [112.0, 28.0], LABEL);
                page.text(&number.to_string(), [112.0, 36.0], LABEL);
            }
            Kind::Energy => {
                kit::labels(&mut page, self.0.title());
                page.text("Offer:", [112.0, 20.0], LABEL);
                page.text(&format!("{number} EU"), [112.0, 28.0], LABEL);
                for (at, change) in BUTTONS {
                    page.button([at[0], at[1], BUTTON[0], BUTTON[1]], &format!("{change:+}"));
                }
            }
        }
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if !matches!(self.0, Kind::Energy) {
            return None;
        }
        let [x, y] = event.at;
        let hit = |at: [f32; 2]| {
            (at[0]..at[0] + BUTTON[0]).contains(&x) && (at[1]..at[1] + BUTTON[1]).contains(&y)
        };
        let button = BUTTONS.iter().position(|&(at, _)| hit(at))?;
        i32::try_from(button).ok()
    }

    /// `onNetworkEvent`: the owner moves the price.
    fn menu_button(&self, _: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let button = usize::try_from(event.context.id).ok();
        let (Kind::Energy, Some(&(_, change))) = (self.0, button.and_then(|id| BUTTONS.get(id)))
        else {
            return;
        };
        let mut state: Personal = machine::load(&event.entity.nbt).unwrap_or_default();
        if state.owner == Some(event.context.player) {
            state.price = personal::price(state.price, change);
            machine::store(&mut event.entity.nbt, &state);
        }
    }
}

fn safe_screen() -> Screen {
    let slots = (0..6)
        .flat_map(|row| {
            (0..9).map(move |column| Some([8.0 + 18.0 * column as f32, 18.0 + 18.0 * row as f32]))
        })
        .collect();
    Screen {
        width: 176.0,
        height: 222.0,
        slots,
        inventory_x: 8.0,
        inventory_y: 140.0,
        own_labels: true,
        ..Screen::default()
    }
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: Kind) {
    let mut state: Personal = machine::load(&entity.nbt).unwrap_or_default();
    match kind {
        Kind::Safe => {}
        Kind::Trade => {
            trade(game, pos, entity, &mut state);
            entity.data = vec![state.trades / HALF, state.trades % HALF];
        }
        Kind::Energy => {
            energy(game, pos, entity, &mut state);
            entity.data = vec![state.price / HALF, state.price % HALF];
        }
    }
    machine::store(&mut entity.nbt, &state);
}

/// `TileEntityTradeOMat#g`: trades the input for the offer in the first neighbour that has the stock.
fn trade(game: &mut Game, pos: [i32; 3], entity: &mut Entity, state: &mut Personal) {
    let (Some(want), Some(offer), Some(input)) = (
        seen_at(game, &entity.items, WANT),
        seen_at(game, &entity.items, OFFER),
        seen_at(game, &entity.items, INPUT),
    ) else {
        return;
    };
    let output = seen_at(game, &entity.items, OUTPUT);
    let room_out = output.as_ref().is_none_or(|out| {
        out.item_id == offer.item_id && out.count + offer.count <= out.max_stack_size
    });
    if input.item_id != want.item_id || input.count < want.count || !room_out {
        return;
    }
    let (Some(want_item), Some(offer_item), Some(input_item)) = (
        entity.items.get(WANT).cloned().flatten(),
        entity.items.get(OFFER).cloned().flatten(),
        entity.items.get(INPUT).cloned().flatten(),
    ) else {
        return;
    };
    for side in Direction::ALL {
        let target = beside(pos, side);
        let stacks: Vec<Option<ic2::Stack>> = {
            let stored = game.stored(target);
            let view = &*game;
            stored
                .iter()
                .map(|slot| slot.as_ref().map(|item| kit::seen(view, item)))
                .collect()
        };
        if stacks.len() < BIG || !may_take_from(game, target, state.owner) {
            continue;
        }
        let piles: Vec<Option<Pile>> = stacks.iter().map(|slot| slot.as_ref().map(pile)).collect();
        let room = personal::room(&piles, &want.item_id, want.max_stack_size, &offer.item_id);
        let out = output.as_ref().map(|out| (out.count, out.max_stack_size));
        let room_out = personal::output_room(out, offer.max_stack_size);
        let n = personal::trades(input.count, want.count, &room, room_out, offer.count);
        if n == 0 {
            continue;
        }
        take(game, target, &offer.item_id, offer.count * n);
        put(game, target, &want_item, want.count * n);
        if let Some(slot) = entity.items.get_mut(INPUT) {
            *slot = kit::less(game, &input_item, want.count * n);
        }
        let gained = offer.count * n;
        let output_item = match output.as_ref() {
            Some(held) => with_count(game, &offer_item, held.count + gained),
            None => with_count(game, &offer_item, gained),
        };
        if let Some(slot) = entity.items.get_mut(OUTPUT) {
            *slot = output_item;
        }
        state.trades += n as i32;
        kit::sound(game, pos, "machines.o_mat");
        break;
    }
}

/// `TileEntityEnergyOMat#g`: a payment buys energy from the net, which comes in by the front and goes
/// out on every other side.
fn energy(game: &mut Game, pos: [i32; 3], entity: &mut Entity, state: &mut Personal) {
    let mut buffer = eu::load(&entity.nbt);
    state.paid = (state.paid - (buffer.energy - state.held).max(0)).max(0);
    let facing = kit::facing(game, pos);
    let reference = seen_at(game, &entity.items, REFERENCE);
    let pay = seen_at(game, &entity.items, PAY);
    let pay_item = entity.items.get(PAY).cloned().flatten();
    let storage = upgrades(
        game,
        entity.items.get(UPGRADE).and_then(Option::as_ref),
        STORAGE,
    );
    let transformers = upgrades(
        game,
        entity.items.get(UPGRADE).and_then(Option::as_ref),
        TRANSFORMER,
    );
    if let (Some(reference), Some(pay), Some(item)) = (&reference, &pay, &pay_item)
        && reference.item_id == pay.item_id
    {
        state.paid += personal::paid(state.price, reference.count, pay.count);
        pay_out(game, pos, item, state.owner);
        if let Some(slot) = entity.items.get_mut(PAY) {
            *slot = None;
        }
    }
    let max = personal::buffer_max(storage);
    buffer.energy = buffer.energy.min(max);
    let give = personal::output_rate(transformers)
        .min(buffer.energy)
        .max(0);
    let sides: Vec<Direction> = Direction::ALL
        .into_iter()
        .filter(|&side| side != facing)
        .collect();
    let left = net::emit(game, pos, &sides, give);
    buffer.energy -= give - left;
    buffer.max_in = i32::MAX;
    buffer.capacity = buffer.energy + personal::demand(state.paid, buffer.energy, max);
    state.held = buffer.energy;
    eu::store(&mut entity.nbt, &buffer);
}

/// The payment goes to the neighbours that take it; what none takes is lost, as in the original.
fn pay_out(game: &mut Game, pos: [i32; 3], item: &ItemStack, owner: Option<u128>) {
    let mut left = kit::seen(game, item).count;
    for side in Direction::ALL {
        if left == 0 {
            break;
        }
        let target = beside(pos, side);
        if may_take_from(game, target, owner) {
            left = put(game, target, item, left);
        }
    }
}

fn seen_at(game: &Game, items: &[Option<ItemStack>], slot: usize) -> Option<ic2::Stack> {
    items.get(slot)?.as_ref().map(|item| kit::seen(game, item))
}

fn pile(stack: &ic2::Stack) -> Pile<'_> {
    Pile {
        item: &stack.item_id,
        count: stack.count,
        max: stack.max_stack_size,
    }
}

fn upgrades(game: &Game, slot: Option<&ItemStack>, id: &str) -> u32 {
    match slot {
        Some(item) if game.item_id(item.item()) == id => kit::seen(game, item).count,
        _ => 0,
    }
}

/// `item` with `count` in it, the rest of its own kind and data.
fn with_count(game: &Game, item: &ItemStack, count: u32) -> Option<ItemStack> {
    let mut stack = game.stack(item);
    stack.count = count;
    game.engine(&stack)
}

/// The neighbour of `pos` on `side`.
fn beside(pos: [i32; 3], side: Direction) -> [i32; 3] {
    let [x, y, z] = pos;
    match side {
        Direction::Down => [x, y - 1, z],
        Direction::Up => [x, y + 1, z],
        Direction::North => [x, y, z - 1],
        Direction::South => [x, y, z + 1],
        Direction::West => [x - 1, y, z],
        Direction::East => [x + 1, y, z],
    }
}

/// A personal safe takes items only from its owner; any other inventory is open to all.
fn may_take_from(game: &mut Game, target: [i32; 3], owner: Option<u128>) -> bool {
    if game.native_block(target) != SAFE {
        return true;
    }
    game.native_with_mod_block_entity(target, |other| {
        machine::load::<Personal>(&other.nbt)
            .unwrap_or_default()
            .owner
    })
    .flatten()
        == owner
}

/// Takes up to `amount` of the item `id` out of the slots of `pos`.
fn take(game: &mut Game, pos: [i32; 3], id: &str, mut amount: u32) {
    for (slot, held) in game.stored(pos).into_iter().enumerate() {
        let Some(item) = held else { continue };
        if amount == 0 {
            break;
        }
        if game.item_id(item.item()) != id {
            continue;
        }
        let used = kit::seen(game, &item).count.min(amount);
        let rest = kit::less(game, &item, used);
        game.set_item_slot(pos, slot as u32, rest);
        amount -= used;
    }
}

/// Puts `amount` of the kind of `like` into the slots of `pos`; returns what did not fit.
fn put(game: &mut Game, pos: [i32; 3], like: &ItemStack, mut amount: u32) -> u32 {
    let id = game.item_id(like.item());
    let max = kit::seen(game, like).max_stack_size;
    for (slot, held) in game.stored(pos).into_iter().enumerate() {
        if amount == 0 {
            break;
        }
        let (have, base) = match &held {
            None => (0, like),
            Some(item) if game.item_id(item.item()) == id => (kit::seen(game, item).count, item),
            Some(_) => continue,
        };
        let add = max.saturating_sub(have).min(amount);
        if add == 0 {
            continue;
        }
        if let Some(stack) = with_count(game, base, have + add) {
            game.set_item_slot(pos, slot as u32, Some(stack));
            amount -= add;
        }
    }
    amount
}
