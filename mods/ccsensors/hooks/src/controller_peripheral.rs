//! The sensor controller as a computer's peripheral: its methods, the files it lends and the
//! computers that are attached to it.
//!
//! The answers are `sensors::calls`; a failure is a value there, never a Lua error.

use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::peripheral::{Caller, Mount, PERIPHERAL, Peripheral, Reply, Value};
use sensors::calls::{METHODS, PERIPHERAL_KIND, Value as Told};
use sensors::network::Spot;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::{controller, sensor};

/// A computer tells every tick that it is here; one silent for longer than this is gone.
const SILENT_AFTER: i64 = 5;

/// What the controller lends each computer, by the path from the computer's root. ComputerCraft
/// takes files under `rom/` only, and its shell finds the programs there as `ccSensors/<name>`.
const FILES: [(&str, &str); 14] = [
    ("rom/help/ccSensors", include_str!("../lua/ccSensors.txt")),
    ("rom/apis/sensors", include_str!("../lua/sensors.lua")),
    ("rom/apis/sensorsUI", include_str!("../lua/sensorsUI.lua")),
    (
        "rom/apis/sensorsData",
        include_str!("../lua/sensorsData.lua"),
    ),
    (
        "rom/programs/ccSensors/console",
        include_str!("../lua/console.lua"),
    ),
    (
        "rom/programs/ccSensors/console_OLD",
        include_str!("../lua/console_OLD.lua"),
    ),
    (
        "rom/programs/ccSensors/dash_bcengine",
        include_str!("../lua/dash_bcengine.lua"),
    ),
    (
        "rom/programs/ccSensors/dash_multiEngine",
        include_str!("../lua/dash_multiEngine.lua"),
    ),
    (
        "rom/programs/ccSensors/dash_reactor",
        include_str!("../lua/dash_reactor.lua"),
    ),
    (
        "rom/programs/ccSensors/getProbes",
        include_str!("../lua/getProbes.lua"),
    ),
    (
        "rom/programs/ccSensors/getReading",
        include_str!("../lua/getReading.lua"),
    ),
    (
        "rom/programs/ccSensors/getSensors",
        include_str!("../lua/getSensors.lua"),
    ),
    (
        "rom/programs/ccSensors/getTargets",
        include_str!("../lua/getTargets.lua"),
    ),
    (
        "rom/programs/ccSensors/test4",
        include_str!("../lua/test4.lua"),
    ),
];

/// A computer at a controller, and the game time it last told so.
struct Attached {
    controller: Spot,
    computer: i32,
    heard: i64,
}

static ATTACHED: Mutex<Vec<Attached>> = Mutex::new(Vec::new());

fn attached() -> MutexGuard<'static, Vec<Attached>> {
    ATTACHED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How many computers are attached to `controller` at the game time `now`; forgets the silent ones.
pub fn computers(controller: &Spot, now: i64) -> usize {
    let mut attached = attached();
    attached.retain(|one| {
        one.controller != *controller || (now - one.heard).unsigned_abs() <= SILENT_AFTER as u64
    });
    let here = attached.iter().filter(|one| one.controller == *controller);
    here.count()
}

/// The controller left the world.
pub fn forget(controller: &Spot) {
    attached().retain(|one| one.controller != *controller);
}

pub fn server_stopped() {
    attached().clear();
}

/// Every face answers alike.
pub fn register(r: &mut dyn Registrar, entity: &BlockEntityTypeKey) {
    r.block_entity_capability(&PERIPHERAL, entity, |_, at| {
        Some(Box::new(ControllerPeripheral(at)))
    });
}

struct ControllerPeripheral(BlockSide);

impl Peripheral for ControllerPeripheral {
    fn kind(&self, _: &mut dyn ServerHost) -> String {
        PERIPHERAL_KIND.into()
    }

    fn methods(&self, _: &mut dyn ServerHost) -> Vec<String> {
        METHODS.map(String::from).into()
    }

    fn call(&self, host: &mut dyn ServerHost, _: Caller, method: &str, args: Vec<Value>) -> Reply {
        let BlockSide { level, pos, .. } = self.0;
        let mut game = Game::at(&mut *host, level);
        let computers = computers(&sensor::spot(level, pos), game.game_time());
        // Looked up at every call: sensors come and go.
        let mut members = match controller::channel(&mut game, pos) {
            Some(channel) => controller::members(&game, channel),
            None => Vec::new(),
        };
        let before = members.clone();
        let args: Vec<Told> = args.into_iter().map(asked).collect();
        let given = sensor::run(host, method, &args, pos, computers, &mut members);

        for (member, before) in members.iter().zip(&before) {
            if member.sensor != before.sensor
                && let Some(level) = host.level(&member.dimension)
            {
                Game::at(&mut *host, level).native_with_mod_block_entity(member.place, |entity| {
                    sensor::save(&mut entity.nbt, &member.sensor);
                });
            }
        }
        Reply::values(given.into_iter().map(told).collect())
    }

    fn mounts(&self, _: &mut dyn ServerHost) -> Vec<Mount> {
        let lend = |(path, text): (&str, &str)| Mount {
            path: path.into(),
            text: text.into(),
        };
        FILES.map(lend).into()
    }

    fn attached(&self, host: &mut dyn ServerHost, caller: Caller) {
        let BlockSide { level, pos, .. } = self.0;
        let controller = sensor::spot(level, pos);
        let heard = Game::at(host, level).game_time();
        let mut attached = attached();
        let known = attached
            .iter_mut()
            .find(|one| one.computer == caller.id && one.controller == controller);
        match known {
            Some(one) => one.heard = heard,
            None => attached.push(Attached {
                controller,
                computer: caller.id,
                heard,
            }),
        }
    }
}

/// An argument of a program. No method takes a table.
fn asked(value: Value) -> Told {
    match value {
        Value::Nil | Value::List(_) | Value::Map(_) => Told::Nil,
        Value::Bool(flag) => Told::Bool(flag),
        Value::Num(number) => Told::Num(number),
        Value::Str(text) => Told::Text(String::from_utf8_lossy(&text).into_owned()),
    }
}

fn told(value: Told) -> Value {
    match value {
        Told::Nil => Value::Nil,
        Told::Bool(flag) => Value::Bool(flag),
        Told::Num(number) => Value::Num(number),
        Told::Text(text) => Value::Str(text.into_bytes()),
    }
}
