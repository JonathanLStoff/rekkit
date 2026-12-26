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
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::rf::{RF, RfReceiver, RfStore, receiver as rf_receiver};
use rekkit_hooks::{Entity, Game, Stack, game, machine};
use thermal::machine::Redstone;
use thermal::tesseract::{
    Access, MAX_FREQUENCY, Network, NetworkKey, Pos, Tesseract, TransferKind, TransferMode,
};

use super::screens::inside;
use super::sides;

const BLOCK: &str = "thermal_expansion:tesseract";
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

/// The owner as the rules keep it: the placer's id.
fn owner_of(player: u128) -> String {
    format!("{player:032x}")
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
fn may_change(tesseract: &Tesseract, player: u128) -> bool {
    tesseract.access.is_public() || tesseract.owner == owner_of(player)
}

/// Sets the frequency (0 to 999) of the tesseract at `xyz`, if `player` may change it.
pub fn set_frequency(
    host: &mut dyn ServerHost,
    level: LevelRef,
    xyz: [i32; 3],
    player: u128,
    frequency: u16,
) -> bool {
    update(host, level, xyz, |t| {
        may_change(t, player) && t.set_frequency(frequency)
    })
}

/// Clears the frequency of the tesseract at `xyz`, if `player` may change it.
pub fn clear_frequency(
    host: &mut dyn ServerHost,
    level: LevelRef,
    xyz: [i32; 3],
    player: u128,
) -> bool {
    update(host, level, xyz, |t| {
        may_change(t, player) && t.clear_frequency()
    })
}

/// Steps the item, fluid or energy mode of the tesseract at `xyz` forward or back, if `player` may change it.
pub fn cycle_mode(
    host: &mut dyn ServerHost,
    level: LevelRef,
    xyz: [i32; 3],
    player: u128,
    kind: TransferKind,
    forward: bool,
) -> bool {
    update(host, level, xyz, |t| {
        if !may_change(t, player) {
            return false;
        }
        t.cycle_mode(kind, forward);
        true
    })
}

/// Sets who may link to the tesseract at `xyz`; only its owner may.
pub fn set_access(
    host: &mut dyn ServerHost,
    level: LevelRef,
    xyz: [i32; 3],
    player: u128,
    access: Access,
) -> bool {
    update(host, level, xyz, |t| {
        if t.owner != owner_of(player) {
            return false;
        }
        t.set_access(access);
        true
    })
}

/// The tesseract's menu: no item slots and three data ints: the frequency plus one (0 for none),
/// the three modes at two bits each (items lowest), and the access.
const MENU: &str = "thermal_expansion:tesseract";
const TEXTURE: &str = "thermal_expansion:gui/tesseract";
const SIZE: [f32; 2] = [176.0, 166.0];
/// The transfer kinds in the order the screen lists them.
const KINDS: [TransferKind; 3] = [
    TransferKind::Item,
    TransferKind::Fluid,
    TransferKind::Energy,
];
const KIND_NAMES: [&str; 3] = ["Items", "Fluids", "Energy"];
const MODE_ROWS: [f32; 3] = [60.0, 82.0, 104.0];
const ACCESS_ROW: f32 = 126.0;
const ACCESS_NAMES: [&str; 3] = ["Public", "Friends", "Private"];
const FREQ_STEPS: [i32; 4] = [-10, -1, 1, 10];
const FREQ_LABELS: [&str; 4] = ["-10", "-1", "+1", "+10"];
const FREQ_RECTS: [[f32; 4]; 4] = [
    [8.0, 18.0, 30.0, 18.0],
    [40.0, 18.0, 30.0, 18.0],
    [106.0, 18.0, 30.0, 18.0],
    [138.0, 18.0, 30.0, 18.0],
];
const CLEAR_RECT: [f32; 4] = [72.0, 18.0, 30.0, 18.0];
const ACCESS_RECT: [f32; 4] = [60.0, ACCESS_ROW, 100.0, 16.0];

fn mode_rect(row: usize) -> [f32; 4] {
    [60.0, MODE_ROWS[row], 100.0, 16.0]
}

/// The button under `at`: 0-3 frequency steps, 4 clear, 5-7 the modes, 11 the access.
fn button_at(at: [f32; 2]) -> Option<i32> {
    if let Some(i) = FREQ_RECTS.iter().position(|rect| inside(*rect, at)) {
        return Some(i as i32);
    }
    if inside(CLEAR_RECT, at) {
        return Some(4);
    }
    if let Some(row) = (0..KINDS.len()).find(|&row| inside(mode_rect(row), at)) {
        return Some(5 + row as i32);
    }
    inside(ACCESS_RECT, at).then_some(11)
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
    ]
}

fn paint(draw: &mut dyn DrawContext, origin: [f32; 2], data: &[i32]) {
    let value = |i: usize| data.get(i).copied().unwrap_or(0);
    let mut page = Page::new(draw, origin, TEXTURE, SIZE);
    page.title("Tesseract", SIZE[0], 6.0);
    let frequency = match value(0) {
        0 => "none".to_owned(),
        n => (n - 1).to_string(),
    };
    page.text(&format!("Frequency: {frequency}"), [8.0, 44.0], LABEL);
    for (rect, label) in FREQ_RECTS.iter().zip(FREQ_LABELS) {
        page.button(*rect, label);
    }
    page.button(CLEAR_RECT, "Clear");
    for (row, name) in KIND_NAMES.iter().enumerate() {
        page.text(name, [8.0, MODE_ROWS[row] + 4.0], LABEL);
        page.button(mode_rect(row), mode_label(mode_of(value(1) >> (2 * row))));
    }
    page.text("Access", [8.0, ACCESS_ROW + 4.0], LABEL);
    page.button(ACCESS_RECT, ACCESS_NAMES[value(2).clamp(0, 2) as usize]);
}

/// The tesseract's buttons. The frequency steps and clear, the mode buttons (right click steps
/// back) and the access all go through the same owner rules as the functions above.
pub struct TesseractMenu;

#[mod_api::horizon_part]
impl MenuPart for TesseractMenu {
    fn menu_screen_click(
        &self,
        _: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        let id = button_at(event.at)?;
        Some(if event.right && (5..=7).contains(&id) {
            id + 3
        } else {
            id
        })
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let id = event.context.id;
        let (Some(xyz), Some(player)) = (event.context.pos, host.player(event.context.player))
        else {
            return;
        };
        let uuid = player.uuid();
        let Some(level) = player.level(host) else {
            return;
        };
        let Some(tesseract) = load_at(host, level, xyz) else {
            return;
        };
        match id {
            0..=3 => {
                let current = tesseract.frequency.map_or(0, i32::from);
                let next = (current + FREQ_STEPS[id as usize]).clamp(0, i32::from(MAX_FREQUENCY));
                set_frequency(host, level, xyz, uuid, next as u16);
            }
            4 => {
                clear_frequency(host, level, xyz, uuid);
            }
            5..=10 => {
                let kind = KINDS[((id - 5) % 3) as usize];
                cycle_mode(host, level, xyz, uuid, kind, id < 8);
            }
            11 => {
                let next = match tesseract.access {
                    Access::Public => Access::Friends,
                    Access::Friends => Access::Private,
                    Access::Private => Access::Public,
                };
                set_access(host, level, xyz, uuid, next);
            }
            _ => {}
        }
    }
}

struct TesseractBlock;

#[mod_api::horizon_part]
impl BlockPart for TesseractBlock {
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
        Game::at(host, level)
            .open_menu(event.click.pos, player)
            .then_some(InteractionResult::Success)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(player) = event.placer.and_then(|placer| placer.uuid(host)) else {
            return;
        };
        update(host, event.level, event.pos, |t| {
            t.owner = owner_of(player);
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
            width: SIZE[0],
            height: SIZE[1],
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        paint(event.draw, event.origin, event.data);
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
        if let Some(held) = load(&event.entity.nbt).item_buffer {
            let stack = stack_of(&held);
            match game::known_key(&stack.item).and_then(|key| game::build(key, &stack)) {
                Some(made) => event.drops.push(made),
                None => log::error!(
                    "thermal_expansion:tesseract: {} was lost on removal",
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
        log::error!("thermal_expansion:tesseract: {error:?}");
    }
    r.block_entity_capability(&RF, &entity, |_, at| Some(Box::new(RfPort { at })));
    r.block_entity_capability(&ITEMS, &entity, |_, at| Some(Box::new(ItemPort { at })));
    r.block_entity_capability(&FLUIDS, &entity, |_, at| Some(Box::new(FluidPort { at })));
    r.block_entity_capability(&FLUID_CONDUIT, &entity, |_, at| {
        Some(Box::new(PipePort { at }))
    });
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
