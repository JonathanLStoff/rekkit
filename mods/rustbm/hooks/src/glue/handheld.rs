<<<<<<< HEAD
=======
use rustbm::missile::{CLIMB, Item, Missile, Payload, hand_held_line, hand_held_ok};
use rustbm::protection::Carrier;
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::Game;
use rustbm::missile::{CLIMB, Item, Missile, Payload, hand_held_line, hand_held_ok};
use rustbm::protection::Carrier;

use super::explosive::lit_of;
use super::machine::{self, JOULES_PER_EU};
use super::minecart;
use super::missile;
use super::protection;

const LAUNCHER: &str = "rustbm:rocket_launcher";
const DEFUSER: &str = "rustbm:defuser";

const LAUNCHER_JOULES: f64 = 100_000.0;
const LAUNCH_JOULES: f64 = 5_000.0;

const DEFUSER_JOULES: f64 = 80_000.0;
const DEFUSE_JOULES: f64 = 2_000.0;

const INVENTORY: usize = 36;
const CUSTOM_DATA: &str = "minecraft:custom_data";
const TNT: &str = "minecraft:tnt";
const MINECART: &str = "minecraft:minecart";
const PROTECTED: &str = "Region being is protected.";
const OUT: &str = "Defuser out of electricity!";

pub fn register(r: &mut dyn Registrar) {
    let launcher = r.item_key(LAUNCHER);
    r.item_part(launcher, Launcher);
    charge_item(r, LAUNCHER, LAUNCHER_JOULES);
    let defuser = r.item_key(DEFUSER);
    r.item_part(defuser, Defuser);
    charge_item(r, DEFUSER, DEFUSER_JOULES);
}

pub(super) fn charge_item(r: &mut dyn Registrar, id: &str, capacity: f64) {
    let item = r.item_key(id);
    r.item_part(item, Charge(capacity));
    r.item_capability(&rekkit_hooks::eu::EU_ITEM, id, move |_, place| {
        let handle: Box<dyn rekkit_hooks::eu::EuItem> = Box::new(EuHandle {
            place: place.clone(),
            capacity,
        });
        Some(handle)
    });
}

pub(super) fn custom_data(stack: &ItemStack) -> Compound {
    let patch = stack.components().map(|c| c.as_nbt());
    match patch.and_then(|p| p.get(&CUSTOM_DATA.into())) {
        Some(Tag::Compound(data)) => data.clone(),
        _ => Compound::default(),
    }
}

pub(super) fn joules(stack: &ItemStack) -> f64 {
    machine::joules(&custom_data(stack))
}

pub(super) fn set_joules(stack: &mut ItemStack, value: f64) {
    let mut data = custom_data(stack);
    machine::set_joules(&mut data, value);
    let mut patch = Compound::default();
    patch.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    if let Err(error) = stack.apply_components(&patch) {
        log::error!("the joules were not kept: {error:?}");
    }
}

struct Charge(f64);

impl Charge {
    fn percent(&self, stack: &ItemStack) -> f64 {
        (joules(stack) / self.0 * 100.0).clamp(0.0, 100.0)
    }
}

#[mod_api::horizon_part]
impl ItemPart for Charge {
    fn item_bar(&self, _: &dyn ClientHost, event: &mut ItemBarEvent<'_>) {
        let left = self.percent(event.stack) / 100.0;
        if left > 0.99 {
            return;
        }
        let width = (left * 13.0).round() as i32;
        let red = ((2.0 - left * 2.0).min(1.0) * 255.0) as u32;
        let green = ((left * 2.0).min(1.0) * 255.0) as u32;
        *event.bar = Some((width, red << 16 | green << 8));
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let have = joules(event.stack);
        let colour = if have <= self.0 / 3.0 {
<<<<<<< HEAD
            0xFF00_00AA
        } else if have > self.0 * 2.0 / 3.0 {
            0xFF00_AA00
        } else {
            0xFF00_AAFF
=======
            0xAA_0000
        } else if have > self.0 * 2.0 / 3.0 {
            0x00_AA00
        } else {
            0xFF_AA00
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
        };
        let line = format!(
            "{} - {:.0}%",
            super::emp::short(have),
            self.percent(event.stack)
        );
        event.lines.push((Text::literal(line), colour));
    }
}

struct EuHandle {
    place: ItemPlace,
    capacity: f64,
}

impl rekkit_hooks::eu::EuItem for EuHandle {
    fn charge(&self, host: &mut dyn ServerHost, energy: i32, _tier: i32, simulate: bool) -> i32 {
        let Some(mut stack) = self.place.stack(host) else {
            return 0;
        };
        let have = joules(&stack);
        let room = ((self.capacity - have) / JOULES_PER_EU).floor().max(0.0) as i32;
        let took = energy.clamp(0, room);
        if took > 0 && !simulate {
            set_joules(&mut stack, have + f64::from(took) * JOULES_PER_EU);
            let _ = host.transaction(|host, tx| {
                Ok::<bool, ()>(self.place.edit(host, tx, |slot| *slot = stack))
            });
        }
        took
    }

    fn discharge(
        &self,
        _host: &mut dyn ServerHost,
        _room: i32,
        _tier: i32,
        _simulate: bool,
    ) -> i32 {
        0
    }
}

fn banned(game: &Game, feet: [f64; 3], payload: Option<Payload>) -> bool {
    let cell = feet.map(|c| c.floor() as i32);
    let (host, dimension) = (&*game.host, game.level.dimension_id());
    protection::banned_carrier(host, dimension, cell, Carrier::Missile)
        || matches!(payload, Some(Payload::Kind(kind)) if protection::banned_kind(host, dimension, cell, kind))
}

struct Launcher;

#[mod_api::horizon_part]
impl ItemPart for Launcher {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        fire(host, event)
    }
}

fn fire(host: &mut dyn ServerHost, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
    if joules(event.stack) < LAUNCH_JOULES {
        return None;
    }
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    let feet = game.feet()?;
    let [_, look] = game.sight()?;
    let [yaw, pitch] = game.look()?;
    let (start, target) = hand_held_line(feet, look);
    for slot in 0..INVENTORY {
        let Some(stack) = game.slot(slot) else {
            continue;
        };
        let Some(Item::Missile(id)) = missile::item_of(&stack.item) else {
            continue;
        };
        let payload = Payload::from_id(id);
        if banned(&game, feet, payload) {
            game.native_chat(PROTECTED);
            continue;
        }
        let Some(payload) = payload.filter(|&p| hand_held_ok(p)) else {
            continue;
        };
        let shot = Missile::hand_held(payload, start, f64::from(yaw), f64::from(pitch));
        if !missile::fire(&mut game, shot, target, CLIMB) {
            return Some(InteractionResult::Success);
        }
        if !game.is_creative() {
            game.set_slot(slot, None);
        }
        let mut launcher = event.stack.clone();
        set_joules(&mut launcher, joules(event.stack) - LAUNCH_JOULES);
        let held = game.stack(&launcher);
        game.set_held(&held);
        return Some(InteractionResult::Success);
    }
    None
}

struct Defuser;

#[mod_api::horizon_part]
impl ItemPart for Defuser {
    fn on_left_click_entity(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnLeftClickEntityEvent<'_>,
    ) -> Flow {
        defuse(host, event)
    }
}

fn defuse(host: &mut dyn ServerHost, event: &OnLeftClickEntityEvent<'_>) -> Flow {
    let Some(mut game) = Game::new(host).map(|g| g.with_player(event.player, Some(event.stack)))
    else {
        return Flow::Continue;
    };
    if joules(event.stack) <= DEFUSE_JOULES {
        game.native_chat(OUT);
        return Flow::Continue;
    }
    if event.kind == TNT {
        defuse_tnt(&mut game, event.entity);
    } else if event.kind == MINECART {
        minecart::defuse(game.host, event.entity);
    }
    let mut defuser = event.stack.clone();
    set_joules(&mut defuser, joules(event.stack) - DEFUSE_JOULES);
    let held = game.stack(&defuser);
    game.set_held(&held);
    Flow::Cancel
}

fn defuse_tnt(game: &mut Game, id: i32) {
    let Some(entity) = u32::try_from(id).ok().and_then(|id| game.host.entity(id)) else {
        return;
    };
    let Some(at) = entity.position_at(&*game.host, 0.0) else {
        return;
    };
    let tags = entity.tags(&*game.host).unwrap_or_default();
    let item = match lit_of(&tags) {
        Some((kind, _)) => format!("rustbm:{}", kind.block()),
        None => TNT.to_string(),
    };

    protection::drop_item(game, &item, at, 10);
    entity.discard(game.host);
}
