//! Charged items: the state in each stack's custom data, the step every tick, the key presses and
//! the `Tool` hook the items with their own behaviour plug into.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};

use ee2::charge::{self, Charged, Cue, Kind, Sound};
use ee2::item::{self, Item};
use mod_api::*;
use rekkit_hooks::{Game, bridge};

use super::kit;

/// The custom data key the state is saved under, as JSON.
const STATE: &str = "charged";
/// The mod's id as its key mappings are read.
const MOD: &str = "equivalent_rust_2";
/// The namespace of this mod's item ids.
const PREFIX: &str = "equivalent_rust_2:";
/// The slots of a player's main inventory.
const SLOTS: usize = 36;
/// Presses a player's tick takes from the queue at most.
const PRESS_PER_TICK: usize = 4;
/// Level ticks a press waits for its player's tick before it is dropped (the player has left).
const PRESS_LIFE: u64 = 40;
/// The items whose icon switches with their active bit: custom_model_data flag 0 is `active`.
const MODEL_FLAG: [&str; 11] = [
    "ring_of_ignition",
    "zero_ring",
    "black_hole_band",
    "void_ring",
    "body_stone",
    "life_stone",
    "mind_stone",
    "soul_stone",
    "harvest_goddess_band",
    "gem_of_eternal_density",
    "watch_of_flowing_time",
];

/// The keys a player presses; the press carries the index of its action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Charge,
    Toggle,
    Release,
    Extra,
    LeftClick,
}

impl Action {
    const ALL: [Action; 5] = [
        Action::Charge,
        Action::Toggle,
        Action::Release,
        Action::Extra,
        Action::LeftClick,
    ];

    /// The four actions with a key mapping of their own; left click reads the attack key.
    const MAPPED: [Action; 4] = [
        Action::Charge,
        Action::Toggle,
        Action::Release,
        Action::Extra,
    ];

    fn id(self) -> &'static str {
        match self {
            Action::Charge => "charge",
            Action::Toggle => "toggle",
            Action::Release => "release",
            Action::Extra => "extra",
            Action::LeftClick => "left_click",
        }
    }

    /// The label's translation key, which the mod's lang file gives its English name.
    fn label(self) -> &'static str {
        match self {
            Action::Charge => "key.equivalent_rust_2.charge",
            Action::Toggle => "key.equivalent_rust_2.toggle",
            Action::Release => "key.equivalent_rust_2.release",
            Action::Extra => "key.equivalent_rust_2.extra",
            Action::LeftClick => "key.equivalent_rust_2.left_click",
        }
    }

    /// The default key, as the original's configuration has it (`ChargeKey` 47 is V).
    fn key(self) -> &'static str {
        match self {
            Action::Charge => "key.keyboard.v",
            Action::Toggle => "key.keyboard.g",
            Action::Release => "key.keyboard.r",
            Action::Extra => "key.keyboard.c",
            Action::LeftClick => "key.attack",
        }
    }

    fn index(self) -> i32 {
        Self::ALL
            .iter()
            .position(|&action| action == self)
            .and_then(|at| i32::try_from(at).ok())
            .unwrap_or(-1)
    }

    fn from_index(index: i32) -> Option<Action> {
        usize::try_from(index)
            .ok()
            .and_then(|at| Self::ALL.get(at))
            .copied()
    }
}

/// What a press carries from the client to the server.
#[derive(PayloadCodec)]
pub struct Press {
    pub action: VarInt,
}

/// A charged stack's id, kind and state, as an action or a step works on it.
pub struct Held {
    pub id: String,
    pub kind: Kind,
    pub state: Charged,
    /// The inventory slot the press came from; a tool writes its own custom data there.
    pub slot: usize,
}

/// What a charged item does beyond the shared steps. Each method is empty unless the item sets
/// it; `toggle` does the shared flip.
pub trait Tool {
    fn release(&self, _game: &mut Game, _held: &mut Held) {}
    fn extra(&self, _game: &mut Game, _held: &mut Held) {}
    fn toggle(&self, game: &mut Game, held: &mut Held) {
        toggle_base(game, held);
    }
    fn left_click(&self, _game: &mut Game, _held: &mut Held) {}
    fn active(&self, _game: &mut Game, _held: &mut Held) {}
    fn passive(&self, _game: &mut Game, _held: &mut Held) {}
    fn held(&self, _game: &mut Game, _held: &mut Held) {}
}

/// The items without a tool of their own.
struct Base;

impl Tool for Base {}

/// The tool of a charged item id; None for an item without one.
pub fn tool(id: &str) -> Option<&'static dyn Tool> {
    use super::amulets::{Catalytic, Evertide, Hyperkinetic, Volcanite};
    use super::arcana::Arcana;
    use super::catalyst::Destruction;
    use super::density::{Density, Void};
    use super::divining::Divining;
    use super::harvest::Harvest;
    use super::mercurial::Mercurial;
    use super::passive::{Band, Mind, Stone, Watch};
    use super::rings::{Ignition, Swiftwolf, Zero};
    use super::smite::Smite;
    use super::stone::StoneTool;
    use super::tools::Mining;
    use ee2::tools::{Job, Matter};
    let found: &'static dyn Tool = match id.strip_prefix(PREFIX)? {
        "dark_matter_pickaxe" => &Mining {
            matter: Matter::Dark,
            job: Job::Pickaxe,
        },
        "dark_matter_shovel" => &Mining {
            matter: Matter::Dark,
            job: Job::Shovel,
        },
        "dark_matter_axe" => &Mining {
            matter: Matter::Dark,
            job: Job::Axe,
        },
        "dark_matter_hoe" => &Mining {
            matter: Matter::Dark,
            job: Job::Hoe,
        },
        "dark_matter_shears" => &Mining {
            matter: Matter::Dark,
            job: Job::Shears,
        },
        "dark_matter_hammer" => &Mining {
            matter: Matter::Dark,
            job: Job::Hammer,
        },
        "dark_matter_sword" => &Mining {
            matter: Matter::Dark,
            job: Job::Sword,
        },
        "red_matter_pickaxe" => &Mining {
            matter: Matter::Red,
            job: Job::Pickaxe,
        },
        "red_matter_shovel" => &Mining {
            matter: Matter::Red,
            job: Job::Shovel,
        },
        "red_matter_axe" => &Mining {
            matter: Matter::Red,
            job: Job::Axe,
        },
        "red_matter_hoe" => &Mining {
            matter: Matter::Red,
            job: Job::Hoe,
        },
        "red_matter_shears" => &Mining {
            matter: Matter::Red,
            job: Job::Shears,
        },
        "red_matter_hammer" => &Mining {
            matter: Matter::Red,
            job: Job::Hammer,
        },
        "red_matter_sword" => &Mining {
            matter: Matter::Red,
            job: Job::Sword,
        },
        "red_katar" => &Mining {
            matter: Matter::Red,
            job: Job::Katar,
        },
        "red_morning_star" => &Mining {
            matter: Matter::Red,
            job: Job::Mace,
        },
        "philosophers_stone" => &StoneTool,
        "body_stone" => &Stone::Body,
        "soul_stone" => &Stone::Soul,
        "life_stone" => &Stone::Life,
        "mind_stone" => &Mind,
        "watch_of_flowing_time" => &Watch,
        "black_hole_band" => &Band,
        "evertide_amulet" => &Evertide,
        "volcanite_amulet" => &Volcanite,
        "hyperkinetic_lens" => &Hyperkinetic,
        "catalytic_lens" => &Catalytic,
        "destruction_catalyst" => &Destruction,
        "ring_of_ignition" => &Ignition,
        "zero_ring" => &Zero,
        "swiftwolfs_rending_gale" => &Swiftwolf,
        "harvest_goddess_band" => &Harvest,
        "archangels_smite" => &Smite,
        "gem_of_eternal_density" => &Density,
        "void_ring" => &Void,
        "mercurial_eye" => &Mercurial,
        "divining_rod" => &Divining { tier: 0 },
        "divining_rod_mk2" => &Divining { tier: 1 },
        "divining_rod_mk3" => &Divining { tier: 2 },
        "ring_of_arcana" => &Arcana,
        _ => return None,
    };
    Some(found)
}

/// A press waiting for its player's server tick, with the sweep it came in at.
struct Pending {
    player: u128,
    action: Action,
    stamp: u64,
}

static PRESSES: Mutex<Vec<Pending>> = Mutex::new(Vec::new());
static SWEEPS: AtomicU64 = AtomicU64::new(0);
static PRESS: OnceLock<ToServer<Press>> = OnceLock::new();
/// Whether the attack key was down at the last client tick, for its edge.
static ATTACK_DOWN: AtomicBool = AtomicBool::new(false);

pub fn register(r: &mut dyn Registrar) {
    for action in Action::MAPPED {
        r.register_key_mapping(
            KeyRegistration::new(action.id(), action.key())
                .label(action.label())
                .category("key.categories.equivalent_rust_2"),
        );
    }
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let press = view.play_to_server_typed::<Press>(
        PayloadId("equivalent_rust_2:press".into()),
        |value, cx| {
            let player = cx.player().map_err(|error| format!("{error:?}"))?;
            if let Some(action) = Action::from_index(value.action.0) {
                let stamp = SWEEPS.load(Ordering::Relaxed);
                queue().push(Pending {
                    player: player.uuid(),
                    action,
                    stamp,
                });
            }
            Ok(())
        },
    );
    let _ = PRESS.set(press);
}

fn queue() -> MutexGuard<'static, Vec<Pending>> {
    PRESSES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// `Hooks::server_stopped`: nothing waits any more.
pub fn stopped() {
    queue().clear();
}

/// Once a level tick: a press whose player never took it in time is dropped.
pub fn sweep() {
    let now = SWEEPS.fetch_add(1, Ordering::Relaxed) + 1;
    queue().retain(|press| now.saturating_sub(press.stamp) < PRESS_LIFE);
}

fn send(host: &mut dyn ClientHost, action: Action) {
    if let Some(press) = PRESS.get() {
        let _ = press.send(
            host,
            &Press {
                action: VarInt(action.index()),
            },
        );
    }
}

/// Client tick: a key pressed with no screen open is sent to the server; so is a press of the
/// attack key, on its edge.
pub fn keys(host: &mut dyn ClientHost) {
    for action in Action::MAPPED {
        if host.consume_click(MOD, action.id()) {
            send(host, action);
        }
    }
    let down = host
        .mapping("key.attack")
        .ok()
        .flatten()
        .is_some_and(|key| key.down);
    let was_down = ATTACK_DOWN.swap(down, Ordering::Relaxed);
    if down && !was_down && host.playing() {
        send(host, Action::LeftClick);
    }
}

/// Server tick of a player: their presses, then every charged item in their inventory takes its
/// step; the stack in the selected hotbar slot also gets the tool's held step.
pub fn tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let Some(selected) = player.selected_slot(&*host) else {
        return;
    };
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(uuid, None);
    let presses: Vec<Action> = {
        let mut all = queue();
        let mut mine = Vec::new();
        all.retain(|press| {
            if press.player != uuid || mine.len() >= PRESS_PER_TICK {
                return true;
            }
            mine.push(press.action);
            false
        });
        mine
    };
    for action in presses {
        press(&mut game, selected, action);
    }
    for slot in 0..SLOTS {
        step(&mut game, slot, slot == selected);
    }
}

/// The stack in a player's inventory slot, as the engine has it.
fn read(game: &mut Game, slot: usize) -> Option<ItemStack> {
    let stack = game.slot(slot)?;
    game.engine(&stack)
}

fn write(game: &mut Game, slot: usize, stack: &ItemStack) {
    let copy = game.stack(stack);
    game.set_slot(slot, Some(&copy));
}

/// The id, kind and saved state of a stack, or None for an item that is not charged.
pub(super) fn state_of(game: &Game, stack: &ItemStack) -> Option<Held> {
    state_on(&*game.host, stack)
}

/// `state_of` for either side: a client has no `Game`.
pub(super) fn state_on(host: &dyn Host, stack: &ItemStack) -> Option<Held> {
    let id = stack.item().id(host).to_string();
    let kind = charge::kind(&id)?;
    let state = bridge::custom_data(stack)
        .get(STATE)
        .and_then(|json| ::serde_json::from_str(json).ok())
        .unwrap_or_default();
    Some(Held {
        id,
        kind,
        state,
        slot: 0,
    })
}

/// Saves the state into the stack, sets its bar to match and, for the items with an icon that
/// switches, its custom model flag.
pub(super) fn save(game: &Game, stack: &mut ItemStack, held: &Held) {
    let Ok(json) = ::serde_json::to_string(&held.state) else {
        return;
    };
    bridge::set_custom_data(stack, &HashMap::from([(STATE.to_string(), json)]), None);
    let name = held.id.strip_prefix(PREFIX).unwrap_or_default();
    if MODEL_FLAG.contains(&name) {
        set_model_flag(stack, held.state.active);
    }
    let mut shown = game.stack(stack);
    shown.damage = charge::damage(&held.state, held.kind);
    if let Some(engine) = game.engine(&shown) {
        *stack = engine;
    }
}

/// Sets custom_model_data's flag 0: 1 when active, 0 when not.
fn set_model_flag(stack: &mut ItemStack, on: bool) {
    let mut data = Compound::default();
    data.insert("flags".into(), Tag::List(vec![Tag::Byte(i8::from(on))]));
    let mut patch = Compound::default();
    patch.insert("minecraft:custom_model_data".into(), Tag::Compound(data));
    if let Err(error) = stack.apply_components(&patch) {
        log::error!("a charged item's model flag could not be written: {error:?}");
    }
}

/// Switches a charged item on, as the chest and the condenser do to the rings in their slots; an
/// item that is not charged, or already on, is left as it is.
pub(super) fn switch_on(game: &Game, stack: &mut ItemStack) {
    let Some(mut held) = state_of(game, stack) else {
        return;
    };
    if !held.state.active {
        held.state.active = true;
        save(game, stack, &held);
    }
}

/// Writes the held state into `slot`, but only when the same item is still there: a tool may
/// have changed its own slot.
fn commit(game: &mut Game, slot: usize, held: &Held) {
    let Some(mut now) = read(game, slot) else {
        return;
    };
    if game.item_id(now.item()) != held.id {
        return;
    }
    save(game, &mut now, held);
    write(game, slot, &now);
}

/// Plays a cue at the player's feet.
fn play(game: &mut Game, cue: Option<Cue>) {
    let Some(cue) = cue else {
        return;
    };
    let name = match cue.sound {
        Sound::ChargeTick => "chargetick",
        Sound::Flash => "flash",
        Sound::Break => "break",
        Sound::Heal => "heal",
    };
    if let Some(at) = game.feet() {
        kit::sound(game, at, name, cue.volume, cue.pitch);
    }
}

/// `doToggle`: flips the active bit of the held item and plays its cue.
pub fn toggle_base(game: &mut Game, held: &mut Held) {
    let roll = f32::from(u16::try_from(kit::roll(game, 1000)).unwrap_or(0)) / 1000.0;
    let cue = charge::toggle(&mut held.state, held.kind, roll);
    play(game, cue);
}

/// A key press on the charged item in the selected slot: charge or uncharge (sneaking), or the
/// item's own tool. With an empty hand the keys are the armour's.
fn press(game: &mut Game, slot: usize, action: Action) {
    let Some(stack) = read(game, slot) else {
        super::armour::press(game, action);
        return;
    };
    let Some(mut held) = state_of(game, &stack) else {
        // These have no charge: the extra key opens the tablet, and reports a Klein star's points.
        if !matches!(action, Action::Extra) {
            return;
        }
        let item = super::kit::seen(game, &stack);
        if game.item_id(stack.item()) == "equivalent_rust_2:transmutation_tablet_item" {
            if let Some(player) = game.player() {
                super::tablet::open(game.host, player, None);
            }
        } else if item.star().is_some() {
            game.native_chat(&format!(
                "This Klein Star currently holds {} EMC.",
                item.points
            ));
        }
        return;
    };
    held.slot = slot;
    let item: &dyn Tool = tool(&held.id).unwrap_or(&Base);
    match action {
        Action::Charge if game.is_sneaking() => {
            play(game, charge::uncharge(&mut held.state, held.kind));
        }
        Action::Charge => charge::charge(&mut held.state, held.kind),
        Action::Toggle => item.toggle(game, &mut held),
        Action::Release => item.release(game, &mut held),
        Action::Extra => item.extra(game, &mut held),
        Action::LeftClick => item.left_click(game, &mut held),
    }
    commit(game, slot, &held);
}

/// The step of the charged item in a slot: its charge, then the tool's passive, active and, for
/// the selected slot, held steps; saved only when its state changed.
fn step(game: &mut Game, slot: usize, selected: bool) {
    let Some(stack) = read(game, slot) else {
        return;
    };
    let Some(mut held) = state_of(game, &stack) else {
        return;
    };
    held.slot = slot;
    let before = held.state;
    let cue = charge::tick(&mut held.state, held.kind);
    play(game, cue);
    let item: &dyn Tool = tool(&held.id).unwrap_or(&Base);
    item.passive(game, &mut held);
    if held.state.active {
        item.active(game, &mut held);
    }
    if selected {
        item.held(game, &mut held);
    }
    if held.state != before {
        commit(game, slot, &held);
    }
}

/// `ConsumeReagent`: takes 32 Klein points from a star or one fuel item from the player, and adds
/// the fuel ticks it buys to `fuel`. False, with nothing taken, when there is no fuel.
pub fn consume_reagent(game: &mut Game, fuel: &mut i32) -> bool {
    let before = fuel_slots(game);
    let mut owned = before.clone();
    let Some(reagent) = charge::consume_reagent(&fuel_view(&owned)) else {
        return false;
    };
    let Some(entry) = owned.get_mut(reagent.slot) else {
        return false;
    };
    let taken = match reagent.take {
        charge::Take::Item => item::take_one(entry).is_some(),
        charge::Take::KleinPoints(points) => entry.as_mut().is_some_and(|star| star.drain(points)),
    };
    if !(taken && write_back(game, &before, &owned)) {
        return false;
    }
    *fuel += reagent.ticks;
    true
}

/// `EntityHyperkinesis.ConsumeReagent`: the fuel of a shot of `cost`, taken whole or not at all.
pub fn consume_hyperkinesis(game: &mut Game, cost: u8) -> bool {
    let before = fuel_slots(game);
    let mut owned = before.clone();
    let Some(fuel) = charge::hyperkinesis_fuel(&fuel_view(&owned), cost) else {
        return false;
    };
    let taken = match fuel {
        charge::HyperFuel::KleinPoints { slot, points } => owned
            .get_mut(slot)
            .and_then(Option::as_mut)
            .is_some_and(|star| star.drain(points)),
        charge::HyperFuel::Items { id, count } => take_items(&mut owned, id, count),
    };
    taken && write_back(game, &before, &owned)
}

/// The player's inventory as the fuel search reads it.
fn fuel_slots(game: &mut Game) -> Vec<Option<Item>> {
    (0..SLOTS)
        .map(|slot| read(game, slot).map(|stack| kit::seen(game, &stack)))
        .collect()
}

fn fuel_view(owned: &[Option<Item>]) -> Vec<charge::Slot<'_>> {
    owned
        .iter()
        .map(|slot| match slot {
            Some(item) => charge::Slot {
                id: item.id(),
                count: item.stack.count,
                klein_points: item.points,
            },
            None => charge::Slot {
                id: "",
                count: 0,
                klein_points: 0,
            },
        })
        .collect()
}

/// Takes `count` items of `id` from the slots, first to last; false, with nothing taken, when fewer are held.
fn take_items(owned: &mut [Option<Item>], id: &str, count: u32) -> bool {
    let held: u32 = owned
        .iter()
        .flatten()
        .filter(|item| item.id() == id)
        .map(|item| item.stack.count)
        .sum();
    if held < count {
        return false;
    }
    let mut left = count;
    for slot in owned.iter_mut() {
        if left == 0 {
            break;
        }
        let Some(item) = slot.as_mut().filter(|item| item.id() == id) else {
            continue;
        };
        let n = item.stack.count.min(left);
        item.stack.count -= n;
        left -= n;
        if item.stack.count == 0 {
            *slot = None;
        }
    }
    true
}

/// Writes the slots that changed back to the game; false, with nothing written, when one will not make.
fn write_back(game: &mut Game, before: &[Option<Item>], now: &[Option<Item>]) -> bool {
    let mut writes = Vec::new();
    for (slot, (old, new)) in before.iter().zip(now).enumerate() {
        if old == new {
            continue;
        }
        let copy = match new {
            Some(item) => match kit::made(game, item) {
                Some(stack) => Some(game.stack(&stack)),
                None => return false,
            },
            None => None,
        };
        writes.push((slot, copy));
    }
    for (slot, copy) in writes {
        game.set_slot(slot, copy.as_ref());
    }
    true
}
