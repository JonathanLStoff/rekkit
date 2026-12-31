<<<<<<< HEAD
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::peripheral::{Caller, Mount, PERIPHERAL, Peripheral, Reply, Value};
use rustbm::missile::Payload;
=======
use rustbm::missile::Payload;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::peripheral::{Caller, Mount, PERIPHERAL, Peripheral, Reply, Value};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819

use super::{
    CRUISE, FREQUENCY, NAMESPACE, PANELS, TARGET, call, centre, edit, flight_of, frequency_of,
    machine, panel_of, ready, snapshot, target_of, tier_in,
};

const KIND: &str = "RustBMLauncher";
const METHODS: [&str; 7] = [
    "launch",
    "getTarget",
    "setTarget",
    "canLaunch",
    "setFrequency",
    "getFrequency",
    "getMissile",
];

pub(super) fn register(r: &mut dyn Registrar, entity: &BlockEntityTypeKey) {
    r.block_entity_capability(&PERIPHERAL, entity, |_, at| Some(Box::new(Launcher(at))));
}

struct Launcher(BlockSide);

impl Peripheral for Launcher {
    fn kind(&self, _: &mut dyn ServerHost) -> String {
        KIND.into()
    }

    fn methods(&self, _: &mut dyn ServerHost) -> Vec<String> {
        METHODS.map(String::from).into()
    }

    fn call(&self, host: &mut dyn ServerHost, _: Caller, method: &str, args: Vec<Value>) -> Reply {
        let BlockSide { level, pos, .. } = self.0;
        let mut game = Game::at(host, level);
        match method {
            "launch" => {
                if ready(&mut game, pos) {
                    call(&mut game, pos);
                }
                Reply::default()
            }
            "getTarget" => Reply::values(target(&mut game, pos).map(Value::from).into()),
            "setTarget" => match numbers::<3>(&args) {
                Ok(Some(at)) => {
                    let at = at.map(|v| v.floor() as i32);
                    edit(&mut game, pos, |n| {
                        n.insert(TARGET.into(), Tag::IntArray(at.to_vec()));
                    });
                    game.sync(pos);
                    Reply::default()
                }
                Ok(None) => Reply::default(),
                Err(()) => Reply::error("Target Parameter is Invalid."),
            },
            "canLaunch" => Reply::values(vec![ready(&mut game, pos).into()]),
            "setFrequency" => match numbers::<1>(&args) {
                Ok(Some([frequency])) => {
                    let frequency = i32::from(frequency as i16);
                    edit(&mut game, pos, |n| {
                        machine::set_int(n, FREQUENCY, frequency);
                    });
                    game.sync(pos);
                    Reply::default()
                }
                Ok(None) => Reply::default(),
                Err(()) => Reply::error("Frequency Parameter is Invalid."),
            },
            "getFrequency" => Reply::values(vec![f64::from(frequency_of(&mut game, pos)).into()]),
            "getMissile" => Reply::values(
                missile_name(&mut game, pos)
                    .map(|name| name.as_str().into())
                    .into_iter()
                    .collect(),
            ),
            _ => Reply::error("Invalid RustBM Launcher Function."),
        }
    }

    fn mounts(&self, _: &mut dyn ServerHost) -> Vec<Mount> {
        Vec::new()
    }

    fn attached(&self, _: &mut dyn ServerHost, _: Caller) {}
}

fn numbers<const N: usize>(args: &[Value]) -> Result<Option<[f64; N]>, ()> {
    let mut found = [0.0; N];
    if args.len() < N || args[..N].contains(&Value::Nil) {
        return Ok(None);
    }
    for (slot, arg) in found.iter_mut().zip(args) {
        match arg {
            Value::Num(number) if number.is_finite() => *slot = *number,
            _ => return Err(()),
        }
    }
    Ok(Some(found))
}

fn is_cruise(game: &Game, pos: [i32; 3]) -> bool {
    game.native_block(pos).strip_prefix(NAMESPACE) == Some(CRUISE)
}

fn target(game: &mut Game, pos: [i32; 3]) -> [f64; 3] {
    let default = if is_cruise(game, pos) {
        centre(pos)
    } else {
        [f64::from(pos[0]), 0.0, f64::from(pos[2])]
    };
    snapshot(game, pos).map_or(default, |nbt| target_of(&nbt, default))
}

fn missile_name(game: &mut Game, pos: [i32; 3]) -> Option<String> {
    let nbt = snapshot(game, pos)?;
    let nbt = if is_cruise(game, pos) {
        nbt
    } else {
        let tier = tier_in(&PANELS, &game.native_block(pos))?;
        let base = panel_of(game, pos, tier, &nbt).0?;
        snapshot(game, base)?
    };
    let item = Payload::from_id(flight_of(&nbt)?)?.item();
    Some(crate::glue::missile::label(item))
}
