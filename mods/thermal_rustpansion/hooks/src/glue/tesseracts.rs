//! The tesseract on the engine. The rules are in `thermal::tesseract`; this file keeps each
//! tesseract's state in its block entity, the networks of tesseracts in memory, and hands items,
//! fluid and RF between the tesseracts of one frequency, in any dimension.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::conduit::{FLUID_CONDUIT, FluidConduit};
use rekkit_hooks::page::Page;
use rekkit_hooks::rf::{RF, RfReceiver, RfStore, receiver as rf_receiver};
use rekkit_hooks::{Entity, Game, Stack, bridge, game, machine};
use thermal::machine::Redstone;
use thermal::tesseract::{
    Access, MAX_FREQUENCY, Network, NetworkKey, Pos, Tesseract, TransferKind, TransferMode,
};

use super::friends::{allowed, owner_of};
use super::names::{self, Did};
use super::screens::{TAB_WIDTH, inside, tab, tab_rect};
use super::sides;

const BLOCK: &str = "thermal_rustpansion:tesseract";
/// The dimension a tesseract stands in, kept with it for its removal.
const DIM: &str = "Dim";

/// Every loaded tesseract's place in the network, and its level.
type Loaded = HashMap<Pos, (LevelRef, Option<NetworkKey>)>;

#[derive(Default)]
struct Shared {
    net: Network,
    loaded: Loaded,
}

static SHARED: Mutex<Option<Shared>> = Mutex::new(None);

thread_local! {
    /// Set while a tesseract hands something on. A tesseract reached meanwhile refuses, so a loop
    /// of machines and tesseracts stops at the first one.
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

/// Clears the busy mark when the action ends.
struct Busy;

impl Drop for Busy {
    fn drop(&mut self) {
        BUSY.with(|busy| busy.set(false));
    }
}

fn enter() -> Option<Busy> {
    BUSY.with(|busy| {
        if busy.get() {
            return None;
        }
        busy.set(true);
        Some(Busy)
    })
}

/// Runs `f` on the networks, creating them on first use. None if the lock is poisoned.
fn shared<R>(f: impl FnOnce(&mut Shared) -> R) -> Option<R> {
    let mut guard = SHARED.lock().ok()?;
    Some(f(guard.get_or_insert_with(Shared::default)))
}

/// Forgets every network: the server has stopped, and the tesseracts load again with it.
pub fn stopped() {
    if let Ok(mut guard) = SHARED.lock() {
        *guard = None;
    }
}

fn fresh() -> Tesseract {
    let mut tesseract = Tesseract::new("", Access::Public);
    tesseract.redstone = Redstone::Low;
    tesseract
}

fn load(nbt: &Compound) -> Tesseract {
    machine::load::<Tesseract>(nbt).unwrap_or_else(fresh)
}

fn pos_of(level: LevelRef, xyz: [i32; 3]) -> Pos {
    Pos {
        dim: level.dimension_id().to_owned(),
        xyz,
    }
}

fn beside(xyz: [i32; 3], dir: Side) -> [i32; 3] {
    let [x, y, z] = dir.offset();
    [xyz[0] + x, xyz[1] + y, xyz[2] + z]
}

fn stack_of(held: &Held) -> Stack {
    Stack {
        item: held.item_id.clone(),
        count: held.count,
        damage: u32::from(held.damage),
        extra: held.extra.clone(),
    }
}

fn is_tesseract(game: &Game, pos: [i32; 3]) -> bool {
    game.native_block(pos) == BLOCK
}

/// Whether the tesseract takes `kind` in now: it has a frequency, redstone allows and the mode sends.
fn accepts(tesseract: &Tesseract, kind: TransferKind) -> bool {
    tesseract.frequency.is_some()
        && tesseract.redstone.allows(tesseract.powered)
        && tesseract.mode(kind).can_send()
}

fn load_at(host: &mut dyn ServerHost, level: LevelRef, xyz: [i32; 3]) -> Option<Tesseract> {
    Game::at(host, level).native_with_mod_block_entity(xyz, |other| load(&other.nbt))
}

/// Re-indexes a tesseract whose frequency or channel changed, and remembers its level.
fn sync(s: &mut Shared, level: LevelRef, pos: Pos, tesseract: &Tesseract) {
    let key = tesseract.network_key();
    if s.loaded.get(&pos).is_some_and(|(_, held)| *held == key) {
        return;
    }
    s.net.sync(&pos, tesseract);
    s.loaded.insert(pos, (level, key));
}

/// Applies `f` to the tesseract at `xyz`, saves it and re-indexes it. False if no tesseract is
/// there, `f` refuses, or the network is busy.
fn update(
    host: &mut dyn ServerHost,
    level: LevelRef,
    xyz: [i32; 3],
    f: impl FnOnce(&mut Tesseract) -> bool,
) -> bool {
    let Some(_busy) = enter() else {
        return false;
    };
    let Some(mut tesseract) = load_at(host, level, xyz) else {
        return false;
    };
    if !f(&mut tesseract) {
        return false;
    }
    let pos = pos_of(level, xyz);
    Game::at(host, level).native_with_mod_block_entity(xyz, |other| {
        machine::store(&mut other.nbt, &tesseract);
        machine::put(&mut other.nbt, DIM, &pos.dim);
    });
    shared(|s| sync(s, level, pos, &tesseract)).is_some()
}

/// Runs `f` on the tesseract at `xyz` and saves it back. None if no tesseract is there.
fn edit<R>(
    host: &mut dyn ServerHost,
    level: LevelRef,
    xyz: [i32; 3],
    f: impl FnOnce(&mut dyn ServerHost, &mut Tesseract) -> R,
) -> Option<R> {
    let mut tesseract = load_at(host, level, xyz)?;
    let out = f(&mut *host, &mut tesseract);
    Game::at(host, level)
        .native_with_mod_block_entity(xyz, |other| machine::store(&mut other.nbt, &tesseract));
    Some(out)
}

/// Hands an item stack to the neighbours of the tesseract at `target`; returns how many they took.
/// Tesseract neighbours are skipped, so the items never go back into the network.
fn deliver_item(host: &mut dyn ServerHost, loaded: &Loaded, target: &Pos, held: &Held) -> u32 {
    let Some(&(level, _)) = loaded.get(target) else {
        return 0;
    };
    let xyz = target.xyz;
    edit(host, level, xyz, |host, tesseract| {
        let mut game = Game::at(host, level);
        let stack = stack_of(held);
        let mut faces = [false; 6];
        for (i, dir) in Side::ALL.into_iter().enumerate() {
            let near = beside(xyz, dir);
            faces[i] = !is_tesseract(&game, near)
                && game.native_fits(near, game::face(dir.opposite()), &stack);
        }
        tesseract.receive_item(held, faces, faces, |dir, piece| {
            let near = beside(xyz, dir);
            let rest = game
                .native_insert_item(near, game::face(dir.opposite()), stack_of(piece))
                .map_or(0, |rest| rest.count);
            piece.count.saturating_sub(rest)
        })
    })
    .unwrap_or(0)
}

/// Hands RF to the energy machines beside the tesseract at `target`; returns how much they took.
fn deliver_energy(host: &mut dyn ServerHost, loaded: &Loaded, target: &Pos, amount: u64) -> u64 {
    let Some(&(level, _)) = loaded.get(target) else {
        return 0;
    };
    let xyz = target.xyz;
    edit(host, level, xyz, |host, tesseract| {
        let mut game = Game::at(host, level);
        let mut faces = [false; 6];
        for (i, dir) in Side::ALL.into_iter().enumerate() {
            faces[i] = !is_tesseract(&game, beside(xyz, dir))
                && rf_receiver(&mut game, xyz, dir).is_some();
        }
        tesseract.receive_energy(amount, faces, |dir, n| push_rf(&mut game, xyz, dir, n))
    })
    .unwrap_or(0)
}

fn push_rf(game: &mut Game, xyz: [i32; 3], dir: Side, n: u64) -> u64 {
    rf_receiver(game, xyz, dir).map_or(0, |cap| cap.receive_rf(game.host, n, false))
}

/// Hands fluid to the fluid handlers beside the tesseract at `target`; returns how much they took.
fn deliver_fluid(
    host: &mut dyn ServerHost,
    loaded: &Loaded,
    target: &Pos,
    fluid: &str,
    amount: u64,
) -> u64 {
    let Some(&(level, _)) = loaded.get(target) else {
        return 0;
    };
    let xyz = target.xyz;
    let probe = u32::try_from(amount).unwrap_or(u32::MAX);
    edit(host, level, xyz, |host, tesseract| {
        let mut game = Game::at(host, level);
        let mut faces = [false; 6];
        for (i, dir) in Side::ALL.into_iter().enumerate() {
            let near = beside(xyz, dir);
            faces[i] = !is_tesseract(&game, near)
                && game.fill_fluid(near, game::face(dir.opposite()), fluid, probe, false) > 0;
        }
        tesseract.receive_fluid(amount, faces, |dir, n| {
            let near = beside(xyz, dir);
            let mb = u32::try_from(n).unwrap_or(0);
            u64::from(game.fill_fluid(near, game::face(dir.opposite()), fluid, mb, true))
        })
    })
    .unwrap_or(0)
}

/// Puts a stack into the tesseract at `xyz` and sends it on. `Err` gives the stack back untouched.
/// What the network does not take stays in the tesseract's buffer, so `Ok` means all of it is held.
fn insert_items(
    host: &mut dyn ServerHost,
    s: &Shared,
    level: LevelRef,
    xyz: [i32; 3],
    held: Held,
) -> Result<(), Held> {
    let Some(mut tesseract) = load_at(host, level, xyz) else {
        return Err(held);
    };
    let from = pos_of(level, xyz);
    let result = tesseract.insert_item(&from, &s.net, held, |target, piece| {
        deliver_item(host, &s.loaded, target, piece)
    });
    Game::at(host, level)
        .native_with_mod_block_entity(xyz, |other| machine::store(&mut other.nbt, &tesseract));
    result
}

/// Offers fluid from the tesseract at `xyz` to the network; returns how much was taken.
fn fluid_in(
    host: &mut dyn ServerHost,
    level: LevelRef,
    xyz: [i32; 3],
    fluid: &str,
    amount: u64,
) -> u64 {
    let Some(_busy) = enter() else {
        return 0;
    };
    shared(|s| {
        edit(host, level, xyz, |host, tesseract| {
            let from = pos_of(level, xyz);
            tesseract.push_fluid(&from, &s.net, amount, |target, n| {
                deliver_fluid(host, &s.loaded, target, fluid, n)
            })
        })
    })
    .flatten()
    .unwrap_or(0)
}

/// Offers RF from the tesseract at `xyz` to the network; returns how much was taken.
fn energy_in(host: &mut dyn ServerHost, level: LevelRef, xyz: [i32; 3], rf: u64) -> u64 {
    let Some(_busy) = enter() else {
        return 0;
    };
    shared(|s| {
        edit(host, level, xyz, |host, tesseract| {
            let from = pos_of(level, xyz);
            tesseract.push_energy(&from, &s.net, rf, |target, n| {
                deliver_energy(host, &s.loaded, target, n)
            })
        })
    })
    .flatten()
    .unwrap_or(0)
}

/// Whether `player` may change the frequency or the modes: the owner, or anyone on a public tesseract.
fn may_change(host: &dyn ServerHost, tesseract: &Tesseract, player: u128) -> bool {
    allowed(host, tesseract.access, &tesseract.owner, player)
}

/// The owner whose names this tesseract's screen lists; empty for the public ones.
fn names_owner(tesseract: &Tesseract) -> &str {
    if tesseract.access.is_public() {
        ""
    } else {
        &tesseract.owner
    }
}

fn names_key(owner: &str) -> String {
    format!("tesseract {owner}")
}

/// A press on the channel part of `player`'s screen: the check and the cross set the frequency, the plus and the
/// minus the name of a channel.
pub fn act(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    player: u128,
    did: Did,
    channel: Option<u16>,
    name: &str,
) {
    let game = Game::at(host, level);
    if !game.is_loaded(pos) || !is_tesseract(&game, pos) {
        return;
    }
    let Some(tesseract) = load_at(host, level, pos) else {
        return;
    };
    if !may_change(host, &tesseract, player) {
        return;
    }
    let owner = names_owner(&tesseract);
    let name = match (did, channel) {
        // The original's screen sends the whole tile info, so it sets a private one's frequency too.
        (Did::Set, Some(_)) | (Did::Clear, _) => {
            update(host, level, pos, |t| {
                t.frequency = if did == Did::Set { channel } else { None };
                true
            });
            return;
        }
        (Did::Add, Some(_)) if !name.is_empty() => Some(name),
        (Did::Remove, Some(_)) => None,
        _ => return,
    };
    if let Some(channel) = channel {
        names::rename(host, owner, channel, name);
        let list = names::list(host, owner);
        names::changed(host, &names_key(owner), &list);
    }
}

/// The tesseract's menu: no item slots and four data ints: the frequency plus one (0 for none),
/// the three modes at two bits each (items lowest), the access and the redstone control.
const MENU: &str = "thermal_rustpansion:tesseract";
const TEXTURE: &str = "thermal_rustpansion:gui/tesseract";
const SIZE: [f32; 2] = [176.0, 166.0];
/// The transfer kinds in the order the screen lists them.
const KINDS: [TransferKind; 3] = [
    TransferKind::Item,
    TransferKind::Fluid,
    TransferKind::Energy,
];
const KIND_NAMES: [&str; 3] = ["Items", "Fluids", "Energy"];
const ACCESS_NAMES: [&str; 3] = ["Public", "Friends", "Private"];
const REDSTONE_NAMES: [&str; 3] = ["Ignored", "High", "Low"];

/// The tab's button under `at`: 5-7 the modes, 12 the redstone control, 11 the access.
fn button_at(at: [f32; 2]) -> Option<i32> {
    let row = (0..5).find(|&row| inside(tab_rect(row), at))?;
    Some([5, 6, 7, 12, 11][row])
}

/// The frequency in the screen's data.
fn own(data: &[i32]) -> Option<i32> {
    data.first().map(|n| n - 1).filter(|n| *n >= 0)
}

fn mode_of(bits: i32) -> TransferMode {
    match bits & 3 {
        0 => TransferMode::Send,
        1 => TransferMode::Recv,
        2 => TransferMode::SendRecv,
        _ => TransferMode::Blocked,
    }
}

fn mode_label(mode: TransferMode) -> &'static str {
    match mode {
        TransferMode::Send => "Send",
        TransferMode::Recv => "Receive",
        TransferMode::SendRecv => "Both",
        TransferMode::Blocked => "Blocked",
    }
}

fn access_index(access: Access) -> i32 {
    match access {
        Access::Public => 0,
        Access::Friends => 1,
        Access::Private => 2,
    }
}

/// The data ints the screen shows (see `MENU`).
fn shown(tesseract: &Tesseract) -> Vec<i32> {
    let modes: i32 = KINDS
        .iter()
        .enumerate()
        .map(|(row, kind)| (tesseract.mode(*kind) as i32) << (2 * row))
        .sum();
    vec![
        tesseract.frequency.map_or(0, |f| i32::from(f) + 1),
        modes,
        access_index(tesseract.access),
        match tesseract.redstone {
            Redstone::Disabled => 0,
            Redstone::High => 1,
            Redstone::Low => 2,
        },
    ]
}

fn paint(draw: &mut dyn DrawContext, origin: [f32; 2], data: &[i32]) {
    let value = |i: usize| data.get(i).copied().unwrap_or(0);
    let mut page = Page::new(draw, origin, TEXTURE, SIZE);
    page.title("Tesseract", SIZE[0], 6.0);
    let mode = |row: usize| mode_label(mode_of(value(1) >> (2 * row)));
    tab(
        &mut page,
        &[
            (KIND_NAMES[0], mode(0)),
            (KIND_NAMES[1], mode(1)),
            (KIND_NAMES[2], mode(2)),
            ("Redstone", REDSTONE_NAMES[value(3).clamp(0, 2) as usize]),
            ("Access", ACCESS_NAMES[value(2).clamp(0, 2) as usize]),
        ],
    );
}

/// The tab's buttons: the modes (a right click steps back) and the redstone control for whom the access lets in,
/// and the access itself for the owner. The channel's part of the screen goes through `act`.
pub struct TesseractMenu;

#[mod_api::horizon_part]
impl MenuPart for TesseractMenu {
    /// The entity is out of the world during the call, so the change goes into the event's.
    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let (id, uuid) = (event.context.id, event.context.player);
        let Some(entity) = event.entity.as_deref_mut() else {
            return;
        };
        let mut tesseract = load(&entity.nbt);
        let t = &mut tesseract;
        let changed = match id {
            5..=10 if may_change(host, t, uuid) => {
                t.cycle_mode(KINDS[((id - 5) % 3) as usize], id < 8);
                true
            }
            11 if t.owner == owner_of(uuid) => {
                t.set_access(match t.access {
                    Access::Public => Access::Friends,
                    Access::Friends => Access::Private,
                    Access::Private => Access::Public,
                });
                let owner = names_owner(t);
                let list = names::list(host, owner);
                names::show(host, uuid, names_key(owner), &list, None);
                true
            }
            12 if may_change(host, t, uuid) => {
                t.redstone = t.redstone.next();
                true
            }
            _ => false,
        };
        // The next tick puts the change in the networks.
        if changed {
            machine::store(&mut entity.nbt, &tesseract);
        }
    }
}

/// The custom data entry a broken tesseract keeps its frequency and modes under, as JSON.
const KEPT: &str = "tesseract";

/// A tesseract's frequency, then its energy, fluid and item modes.
type Kept = (Option<u16>, TransferMode, TransferMode, TransferMode);

struct TesseractBlock;

#[mod_api::horizon_part]
impl BlockPart for TesseractBlock {
    /// A wrench turns the tesseract (or takes it down); anything else reaches the menu.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        super::tools::tool_click(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        if Game::at(host, level)
            .with_player(event.click.player, None)
            .is_sneaking()
        {
            return None;
        }
        let (pos, uuid) = (event.click.pos, player.uuid());
        let tesseract = load_at(host, level, pos)?;
        if !may_change(host, &tesseract, uuid) {
            let _ = player.tell(host, Text::literal("This block is secured by its owner."));
            return Some(InteractionResult::Success);
        }
        if !Game::at(host, level).open_menu(pos, player) {
            return None;
        }
        let owner = names_owner(&tesseract);
        let list = names::list(host, owner);
        let opened = Some(tesseract.frequency);
        names::show(host, uuid, names_key(owner), &list, opened);
        Some(InteractionResult::Success)
    }

    /// The owner is the placer; the frequency and modes come back from the item.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let kept = event.stack.and_then(|stack| {
            bridge::custom_data(stack)
                .get(KEPT)
                .and_then(|text| ::serde_json::from_str::<Kept>(text).ok())
        });
        let owner = event
            .placer
            .and_then(|placer| placer.uuid(host))
            .map(owner_of);
        if owner.is_none() && kept.is_none() {
            return;
        }
        update(host, event.level, event.pos, |t| {
            if let Some(owner) = owner {
                t.owner = owner;
            }
            if let Some((frequency, energy, fluid, item)) = kept {
                t.frequency = frequency.filter(|f| *f <= MAX_FREQUENCY);
                t.energy_mode = energy;
                t.fluid_mode = fluid;
                t.item_mode = item;
            }
            true
        });
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for TesseractBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0] + TAB_WIDTH,
            height: SIZE[1],
            // The original's screen has no player slots; at 0 they would lie over the buttons and take the clicks.
            inventory_x: -9999.0,
            inventory_y: -9999.0,
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    /// The engine gives a press on a block's own screen to the block, and the button to the menu.
    fn screen_click(&self, host: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if names::click(host, &names::TESSERACT, event.at, own(event.data), None) {
            return None;
        }
        let id = button_at(event.at)?;
        Some(if event.right && (5..=7).contains(&id) {
            id + 3
        } else {
            id
        })
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        paint(event.draw, event.origin, event.data);
        let own = own(event.data);
        names::draw(host, event.draw, &names::TESSERACT, event.origin, own, None);
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(_busy) = enter() else {
            return;
        };
        let Some(level) = Game::new(host).map(|game| game.level) else {
            return;
        };
        let xyz = event.pos;
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        let mut tesseract = load(&entity.nbt);
        tesseract.powered = Game::at(host, level).native_neighbor_signal(xyz) > 0;
        let me = pos_of(level, xyz);
        shared(|s| {
            sync(s, level, me.clone(), &tesseract);
            if tesseract.item_buffer.is_some() {
                tesseract.flush_items(&me, &s.net, |target, held| {
                    deliver_item(host, &s.loaded, target, held)
                });
            }
        });
        machine::put(&mut entity.nbt, DIM, &me.dim);
        machine::store(&mut entity.nbt, &tesseract);
        entity.data = shown(&tesseract);
        let shown = if tesseract.frequency.is_some() {
            "true"
        } else {
            "false"
        };
        let mut game = Game::at(host, level);
        if game.native_block_property(xyz, "active").as_deref() != Some(shown) {
            game.native_set_block_property(xyz, "active", shown);
        }
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn pre_remove_side_effects(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if host.is_client_side() {
            return;
        }
        let BlockPos { x, y, z } = event.pos;
        let dim = machine::get::<String>(&event.entity.nbt, DIM).unwrap_or_default();
        let key = Pos {
            dim,
            xyz: [x, y, z],
        };
        if let Ok(mut guard) = SHARED.try_lock()
            && let Some(s) = guard.as_mut()
        {
            s.net.remove(&key);
            s.loaded.remove(&key);
        }
        // One tesseract item, with its frequency and modes; the loot table is empty.
        let tesseract = load(&event.entity.nbt);
        let kept: Kept = (
            tesseract.frequency,
            tesseract.energy_mode,
            tesseract.fluid_mode,
            tesseract.item_mode,
        );
        let item = Stack {
            item: BLOCK.into(),
            count: 1,
            damage: 0,
            extra: None,
        };
        if let (Some(key), Ok(text)) = (game::known_key(BLOCK), ::serde_json::to_string(&kept))
            && let Some(mut made) = game::build(key, &item)
        {
            bridge::set_custom_data(&mut made, &HashMap::from([(KEPT.to_string(), text)]), None);
            event.drops.push(made);
        }
        if let Some(held) = load(&event.entity.nbt).item_buffer {
            let stack = stack_of(&held);
            match game::known_key(&stack.item).and_then(|key| game::build(key, &stack)) {
                Some(made) => event.drops.push(made),
                None => log::error!(
                    "thermal_rustpansion:tesseract: {} was lost on removal",
                    stack.item
                ),
            }
        }
    }
}

/// The tesseract's item side: items go in from a neighbour, never out.
struct ItemPort {
    at: BlockSide,
}

impl ResourceHandler<ItemResource> for ItemPort {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, _: &mut dyn ServerHost, _: usize) -> Option<ItemResource> {
        None
    }

    fn amount(&self, _: &mut dyn ServerHost, _: usize) -> u32 {
        0
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, _: &ItemResource) -> u32 {
        let open = index == 0
            && load_at(host, self.at.level, self.at.pos)
                .is_some_and(|t| t.item_buffer.is_none() && accepts(&t, TransferKind::Item));
        if open { u32::MAX } else { 0 }
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let Some(_busy) = enter() else {
            return 0;
        };
        let Some(engine) = resource.to_stack(amount).filter(|_| index == 0) else {
            return 0;
        };
        let held = sides::held_of(&Game::at(host, self.at.level), &engine);
        let count = held.count;
        shared(|s| insert_items(host, s, self.at.level, self.at.pos, held).map_or(0, |()| count))
            .unwrap_or(0)
    }

    fn extract(
        &self,
        _: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        _: &ItemResource,
        _: u32,
    ) -> u32 {
        0
    }
}

/// The tesseract's fluid side, as the engine's tanks: fluid goes in, never out.
struct FluidPort {
    at: BlockSide,
}

impl ResourceHandler<FluidResource> for FluidPort {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, _: &mut dyn ServerHost, _: usize) -> Option<FluidResource> {
        None
    }

    fn amount(&self, _: &mut dyn ServerHost, _: usize) -> u32 {
        0
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, _: &FluidResource) -> u32 {
        let open = index == 0
            && load_at(host, self.at.level, self.at.pos)
                .is_some_and(|t| accepts(&t, TransferKind::Fluid));
        if open { u32::MAX } else { 0 }
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        if index != 0 {
            return 0;
        }
        let Some(key) = resource.fluid().key() else {
            return 0;
        };
        let fluid = key.id(host);
        let taken = fluid_in(host, self.at.level, self.at.pos, &fluid, u64::from(amount));
        u32::try_from(taken).unwrap_or(0)
    }

    fn extract(
        &self,
        _: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        _: &FluidResource,
        _: u32,
    ) -> u32 {
        0
    }
}

/// The fluid conduit side: a pipe or machine that pushes fluid in joins the network.
struct PipePort {
    at: BlockSide,
}

impl FluidConduit for PipePort {
    fn connects_fluids(&self, _: &mut dyn ServerHost) -> bool {
        true
    }

    fn fill_fluid(&self, host: &mut dyn ServerHost, fluid_id: &str, amount_mb: u32) -> u32 {
        let taken = fluid_in(
            host,
            self.at.level,
            self.at.pos,
            fluid_id,
            u64::from(amount_mb),
        );
        u32::try_from(taken).unwrap_or(0)
    }
}

/// The RF side: RF pushed in by a neighbour goes out to the network.
struct RfPort {
    at: BlockSide,
}

impl RfReceiver for RfPort {
    fn store(&self, _: &mut dyn ServerHost) -> RfStore {
        RfStore {
            stored: 0,
            capacity: 0,
            max_receive: u64::MAX,
            max_extract: 0,
        }
    }

    fn receive_rf(&self, host: &mut dyn ServerHost, rf: u64, simulate: bool) -> u64 {
        if simulate {
            // Approximate: the real call returns the exact amount taken.
            let open = load_at(host, self.at.level, self.at.pos)
                .is_some_and(|t| accepts(&t, TransferKind::Energy));
            return if open { rf } else { 0 };
        }
        energy_in(host, self.at.level, self.at.pos, rf)
    }

    fn extract_rf(&self, _: &mut dyn ServerHost, _: u64, _: bool) -> u64 {
        0
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("tesseract")
        .blocks(&["tesseract"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, TesseractBlock) {
        log::error!("thermal_rustpansion:tesseract: {error:?}");
    }
    r.block_entity_capability(&RF, &entity, |_, at| Some(Box::new(RfPort { at })));
    // Ahead of the engine's own container, which has no face a hopper could use.
    r.block_entity_capability_before_game(&ITEMS, &entity, |_, at| Some(Box::new(ItemPort { at })));
    r.block_entity_capability(&FLUIDS, &entity, |_, at| Some(Box::new(FluidPort { at })));
    r.block_entity_capability(&FLUID_CONDUIT, &entity, |_, at| {
        Some(Box::new(PipePort { at }))
    });
    // The drop is built by key, which nothing else may have looked up yet.
    let item = r.item_key(BLOCK);
    game::remember(BLOCK, item);
    let block = r.block_key(BLOCK);
    r.block_container(
        &block,
        ModContainer {
            slots: 1,
            faces: std::array::from_fn(|_| Vec::new()),
            inputs: Vec::new(),
            outputs: Vec::new(),
            menu: Some(MENU.into()),
        },
    );
    r.menu_part(MENU, TesseractMenu);
}
