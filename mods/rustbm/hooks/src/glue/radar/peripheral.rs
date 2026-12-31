<<<<<<< HEAD
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::peripheral::{Caller, Mount, PERIPHERAL, Peripheral, Reply, Value};
use rustbm::radar::Contact;
=======
use rustbm::radar::Contact;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::peripheral::{Caller, Mount, PERIPHERAL, Peripheral, Reply, Value};
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819

use super::{EMP_TOWER, STATIONS, TYPE, missiles};

const KIND: &str = "RustBMRadar";
const METHODS: [&str; 2] = ["getEntities", "getBlocks"];

pub(super) fn register(r: &mut dyn Registrar, entity: &BlockEntityTypeKey) {
    r.block_entity_capability(&PERIPHERAL, entity, |_, at| Some(Box::new(Scanner(at))));
}

struct Scanner(BlockSide);

impl Peripheral for Scanner {
    fn kind(&self, _: &mut dyn ServerHost) -> String {
        KIND.into()
    }

    fn methods(&self, _: &mut dyn ServerHost) -> Vec<String> {
        METHODS.map(String::from).into()
    }

    fn call(&self, host: &mut dyn ServerHost, _: Caller, method: &str, _: Vec<Value>) -> Reply {
        let BlockSide { level, pos, .. } = self.0;
        let game = Game::at(host, level);
        let dimension = level.dimension_id();
        let Some((alarm, others)) = scanned(dimension, pos) else {
            return Reply::error("Radar has insufficient electricity!");
        };
        let found = match method {
            "getEntities" => missiles(dimension)
                .into_iter()
                .filter_map(|contact| match contact {
                    Contact::Missile { at, .. } => Some(at),
                    _ => None,
                })
                .filter(|at| (at[0] - f64::from(pos[0])).hypot(at[2] - f64::from(pos[2])) <= alarm)
                .collect(),
            "getBlocks" => others
                .into_iter()
                .filter_map(|contact| match contact {
                    Contact::Tower { at } | Contact::Radar { at, .. } => Some(at),
                    _ => None,
                })
                .filter(|at| {
                    let id = game.native_block(at.map(|v| v as i32));
                    id == TYPE || id == EMP_TOWER
                })
                .collect(),
            _ => return Reply::error("Invalid RustBM Radar Function."),
        };
        Reply::values(vec![table(found)])
    }

    fn mounts(&self, _: &mut dyn ServerHost) -> Vec<Mount> {
        Vec::new()
    }

    fn attached(&self, _: &mut dyn ServerHost, _: Caller) {}
}

fn scanned(dimension: &str, pos: [i32; 3]) -> Option<(f64, Vec<Contact>)> {
    let all = STATIONS.lock().ok()?;
    let station = all
        .iter()
        .find(|s| s.pos == pos && s.dimension == dimension)?;
    Some((station.radar.settings.alarm, station.others.clone()?))
}

fn table(found: Vec<[f64; 3]>) -> Value {
    let rows = found.into_iter().enumerate().flat_map(|(n, at)| {
        ["x", "y", "z"]
            .into_iter()
            .zip(at)
            .map(move |(axis, v)| (format!("{axis}_{n}"), v.into()))
    });
    Value::Map(rows.collect())
}
