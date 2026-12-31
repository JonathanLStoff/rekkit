//! What a computer finds at its sides: other computers, disk drives, monitors and modems, and any
//! other mod's block that answers `rekkit_hooks::peripheral`.

use super::computers::{self, Place, beside};
use super::{drive, monitor, printer};
use cc::computer::{Answer, Attached, Computer, Data, SIDES, World};
use cc::peripherals::{self, Message, Modem, modem_range};
use cc::turtle::{MODEM, Room, Turtle, Upgrade, WORKBENCH};
use mod_api::*;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::Game;
use rekkit_hooks::game::face;
use rekkit_hooks::peripheral::{self, Caller, Peripheral, Value};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// A modem on a running computer.
struct Radio {
    modem: Modem,
    /// Its computer, the side of it, and which start of the computer opened the channels.
    owner: Place,
    side: usize,
    boot: u32,
    /// The tick its computer last had it.
    seen: u64,
}

static RADIOS: LazyLock<Mutex<HashMap<Place, Radio>>> = LazyLock::new(Mutex::default);

/// The computer's world for one tick.
pub struct Around<'a, 'g> {
    pub game: &'a mut Game<'g>,
    pub place: Place,
    pub sides: [Direction; 6],
    pub tick: u64,
    pub turtle: Option<&'a mut Turtle>,
    pub room: Room,
}

impl Around<'_, '_> {
    fn at(&self, side: usize) -> Place {
        (self.place.0.clone(), beside(self.place.1, self.sides[side]))
    }

    /// The turtle's own peripheral on this side.
    fn own(&self, side: usize) -> Option<&'static Upgrade> {
        let [left, right] = self.turtle.as_ref()?.sides();
        let on = match side {
            4 => left,
            5 => right,
            _ => None,
        };
        on.filter(|u| u.damage.is_none())
    }

    /// Another mod's peripheral on this side.
    fn foreign(&mut self, side: usize) -> Option<Capability<dyn Peripheral>> {
        if self.own(side).is_some() {
            return None;
        }
        let block = self.game.native_block(self.at(side).1);
        if block.starts_with("computercraft:") || block == "minecraft:crafting_table" {
            return None;
        }
        let to = Side::ALL
            .into_iter()
            .find(|to| face(*to) == self.sides[side])?;
        peripheral::beside(self.game, self.place.1, to)
    }

    fn caller(&self, computer: &Computer) -> Caller {
        let [x, y, z] = self.place.1;
        Caller {
            id: computer.id.cast_signed(),
            x,
            y,
            z,
        }
    }

    /// What stands at each side of `computer`.
    pub fn look(&mut self, computer: &Computer) -> [Option<Attached>; 6] {
        std::array::from_fn(|side| {
            if let Some(own) = self.own(side) {
                if own.name == MODEM {
                    self.hold_modem(self.place.clone(), computer, side);
                }
                return Some(Attached {
                    kind: own.name.into(),
                    key: 1,
                    disk: None,
                });
            }
            let place = self.at(side);
            let block = self.game.native_block(place.1);
            let Some(name) = block.strip_prefix("computercraft:") else {
                let found = self.foreign(side)?;
                if computer.is_on() {
                    let caller = self.caller(computer);
                    found.attached(self.game.host, caller);
                }
                return Some(Attached {
                    kind: found.kind(self.game.host),
                    key: 0,
                    disk: None,
                });
            };
            let kind = match name {
                "computer" | "advanced_computer" => "computer",
                "turtle" => "turtle",
                "disk_drive" => "drive",
                "printer" => "printer",
                "monitor" | "advanced_monitor" => {
                    if computer.is_on() {
                        let user = (self.place.clone(), side);
                        monitor::attach(self.game, place.1, user, computer.boots, self.tick);
                    }
                    "monitor"
                }
                "wireless_modem" => {
                    // It works only with the block it hangs on.
                    let to = self.game.native_block_property(place.1, "facing")?;
                    if computers::named(&to) != Some(self.sides[side].opposite()) {
                        return None;
                    }
                    self.hold_modem(place, computer, side);
                    "modem"
                }
                _ => return None,
            };
            let disk = (kind == "drive" && computer.is_on())
                .then(|| drive::disk(self.game, self.at(side).1))
                .flatten();
            Some(Attached {
                kind: kind.into(),
                key: 0,
                disk,
            })
        })
    }

    fn turtle(&mut self, name: &str, args: &[Data]) -> Answer {
        match &mut self.turtle {
            Some(turtle) => turtle.call(name, args, &self.room),
            None => Err("not a turtle".into()),
        }
    }

    fn hold_modem(&self, place: Place, computer: &Computer, side: usize) {
        let Ok(mut radios) = RADIOS.lock() else {
            return;
        };
        if !computer.is_on() {
            return;
        }
        let radio = radios.entry(place).or_insert_with(|| Radio {
            modem: Modem::default(),
            owner: self.place.clone(),
            side,
            boot: computer.boots,
            seen: self.tick,
        });
        if (&radio.owner, radio.side, radio.boot) != (&self.place, side, computer.boots) {
            radio.modem = Modem::default();
            (radio.owner, radio.side, radio.boot) = (self.place.clone(), side, computer.boots);
        }
        radio.seen = self.tick;
    }

    /// `transmit`: every modem in reach with the channel open tells its computer.
    fn send(&mut self, own: &mut Computer, from: &Place, message: &Message) {
        let storm = self.game.native_weather().1 > 0.0;
        let (bottom, height) = self.game.native_world_height();
        let top = f64::from(bottom + height);
        let spot = |at: [i32; 3]| at.map(|n| f64::from(n) + 0.5);
        let reach = |at: [f64; 3]| modem_range(at[1], top, storm);
        let here = spot(from.1);
        let heard: Vec<(Place, usize, f64)> = match RADIOS.lock() {
            Ok(radios) => radios
                .iter()
                .filter(|(at, r)| at.0 == from.0 && r.modem.open.contains(&message.channel))
                .filter_map(|(at, radio)| {
                    let there = spot(at.1);
                    let far = (0..3)
                        .map(|i| (there[i] - here[i]).powi(2))
                        .sum::<f64>()
                        .sqrt();
                    (far <= reach(here).max(reach(there)))
                        .then(|| (radio.owner.clone(), radio.side, far))
                })
                .collect(),
            Err(_) => return,
        };
        for (owner, side, far) in heard {
            let args = vec![
                SIDES[side].into(),
                f64::from(message.channel).into(),
                f64::from(message.reply).into(),
                message.payload.clone(),
                far.into(),
            ];
            if owner == self.place {
                own.queue("modem_message", args);
            } else {
                computers::with(&owner, |other| other.queue("modem_message", args));
            }
        }
    }
}

impl World for Around<'_, '_> {
    fn methods(&mut self, side: usize) -> Vec<String> {
        if let Some(found) = self.foreign(side) {
            return found.methods(self.game.host);
        }
        let block = match self.own(side) {
            Some(own) => own.item.to_string(),
            None => self.game.native_block(self.at(side).1),
        };
        let names: &[&str] = match block.as_str() {
            "minecraft:crafting_table" => &["craft"],
            "computercraft:disk_drive" => &peripherals::DRIVE,
            "computercraft:wireless_modem" => &peripherals::MODEM,
            "computercraft:printer" => &peripherals::PRINTER,
            "computercraft:monitor" | "computercraft:advanced_monitor" => &peripherals::MONITOR,
            "computercraft:computer"
            | "computercraft:advanced_computer"
            | "computercraft:turtle" => &peripherals::COMPUTER,
            _ => &[],
        };
        names.iter().map(|name| (*name).to_string()).collect()
    }

    fn call(&mut self, own: &mut Computer, side: usize, name: &str, args: Vec<Data>) -> Answer {
        if let Some(found) = self.foreign(side) {
            let caller = self.caller(own);
            let args = args.into_iter().map(value).collect();
            let reply = found.call(self.game.host, caller, name, args);
            return match reply.error {
                Some(words) => Err(words),
                None => Ok(reply.values.into_iter().map(data).collect()),
            };
        }
        let (place, block) = match self.own(side) {
            Some(own) if own.name == WORKBENCH => return self.turtle(name, &args),
            Some(own) => (self.place.clone(), own.item.to_string()),
            None => {
                let place = self.at(side);
                let block = self.game.native_block(place.1);
                (place, block)
            }
        };
        match block.as_str() {
            "computercraft:disk_drive" => drive::call(self.game, place.1, name, &args),
            "computercraft:printer" => printer::call(self.game, place.1, name, &args),
            "computercraft:monitor" | "computercraft:advanced_monitor" => {
                monitor::call(self.game, place.1, name, &args)
            }
            "computercraft:wireless_modem" => {
                let said = match RADIOS.lock() {
                    Ok(mut radios) => radios.get_mut(&place).map(|r| r.modem.call(name, &args)),
                    Err(_) => None,
                };
                let Some(said) = said else {
                    return Ok(Vec::new());
                };
                let (answer, message) = said?;
                if let Some(message) = message {
                    self.send(own, &place, &message);
                }
                Ok(answer)
            }
            _ => Ok(computers::with(&place, |other| match name {
                "turnOn" => {
                    other.turn_on();
                    Vec::new()
                }
                "shutdown" => {
                    other.turn_off();
                    Vec::new()
                }
                "reboot" => {
                    other.restart();
                    Vec::new()
                }
                "getID" if other.is_on() => vec![f64::from(other.id).into()],
                "isOn" => vec![other.is_on().into()],
                _ => Vec::new(),
            })
            .unwrap_or_default()),
        }
    }

    fn mounts(&mut self) -> Vec<(String, Vec<u8>)> {
        let mut files = Vec::new();
        for side in 0..SIDES.len() {
            if let Some(found) = self.foreign(side) {
                let lent = found.mounts(self.game.host);
                files.extend(lent.into_iter().map(|m| (m.path, m.text.into_bytes())));
            }
        }
        files
    }

    fn turtle(&mut self, _: &mut Computer, name: &str, args: Vec<Data>) -> Answer {
        Around::turtle(self, name, &args)
    }
}

fn value(data: Data) -> Value {
    match data {
        Data::Nil => Value::Nil,
        Data::Bool(b) => Value::Bool(b),
        Data::Num(n) => Value::Num(n),
        Data::Str(text) => Value::Str(text.to_vec()),
        Data::List(list) => Value::List(list.into_iter().map(value).collect()),
        Data::Map(entries) => Value::Map(entries.into_iter().map(|(k, d)| (k, value(d))).collect()),
    }
}

fn data(value: Value) -> Data {
    match value {
        Value::Nil => Data::Nil,
        Value::Bool(b) => Data::Bool(b),
        Value::Num(n) => Data::Num(n),
        Value::Str(text) => Data::Str(text.into()),
        Value::List(list) => Data::List(list.into_iter().map(data).collect()),
        Value::Map(entries) => Data::Map(entries.into_iter().map(|(k, v)| (k, data(v))).collect()),
    }
}

/// A turtle took its modem along.
pub fn moved(from: &Place, to: &Place) {
    if let Ok(mut radios) = RADIOS.lock()
        && let Some(mut radio) = radios.remove(from)
    {
        radio.owner = to.clone();
        radios.insert(to.clone(), radio);
    }
}

/// Forgets the modems whose computer is gone or off, and the screens no computer uses.
pub fn clean(tick: u64) {
    monitor::clean(tick);
    if let Ok(mut radios) = RADIOS.lock() {
        radios.retain(|_, radio| radio.seen + 2 > tick);
    }
}

pub fn stopped() {
    monitor::stopped();
    if let Ok(mut radios) = RADIOS.lock() {
        radios.clear();
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("modem")
        .blocks(&["wireless_modem"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Hanging) {
        log::error!("computercraft:wireless_modem: {error:?}");
    }
}

fn side(of: Direction) -> BlockFace {
    match of {
        Direction::Down => BlockFace::Down,
        Direction::Up => BlockFace::Up,
        Direction::North => BlockFace::North,
        Direction::South => BlockFace::South,
        Direction::West => BlockFace::West,
        Direction::East => BlockFace::East,
    }
}

/// The modem's block, which hangs on another.
#[derive(Clone, Copy)]
struct Hanging;

#[mod_api::horizon_part]
impl BlockPart for Hanging {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let to = event.context.face.opposite();
        let BlockPos { x, y, z } = event.context.pos;
        if level.face_sturdy(
            beside([x, y, z], to),
            side(event.context.face),
            SupportType::Full,
        ) == Some(false)
        {
            return Some(None);
        }
        let facing = match to {
            Direction::Down => "down",
            Direction::Up => "up",
            Direction::North => "north",
            Direction::South => "south",
            Direction::West => "west",
            Direction::East => "east",
        };
        Some(
            event
                .state
                .with(&level.block_states(), "facing", facing)
                .ok(),
        )
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Hanging {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    /// Falls off when its block is gone; is lit while a channel is open.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let facing = game.native_block_property(pos, "facing");
        let Some(to) = facing.and_then(|f| computers::named(&f)) else {
            return;
        };
        let level = game.level;
        let held = level.block_face_sturdy(
            &*game.host,
            beside(pos, to),
            side(to.opposite()),
            SupportType::Full,
        );
        if held == Some(false) {
            if let Err(error) = level.destroy_block(game.host, pos, true, None, false) {
                log::error!("computercraft: a modem at {pos:?} did not fall off: {error:?}");
            }
            return;
        }
        let place = (level.dimension_id().to_string(), pos);
        let lit = RADIOS
            .lock()
            .is_ok_and(|radios| radios.get(&place).is_some_and(|r| !r.modem.open.is_empty()));
        game.native_set_block_property(pos, "active", if lit { "true" } else { "false" });
    }
}
