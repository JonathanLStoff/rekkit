use std::sync::{Arc, Mutex};

use mod_api::{
    BlockEntityTypeKey, BlockSide, ClientHost, Compound, EntityJoinLevelEvent,
    ExplosionInteraction, ExplosionSettings, LevelRef, ModContainer, Registrar, ServerHost, Tag,
};
use rekkit_hooks::Game;
use rekkit_hooks::eu::{EU, EuTile};

pub use rekkit_core::energy::JOULES_PER_EU;

pub const DRAIN_TICKS: i32 = 400;

const WRENCHES: [&str; 2] = [
    "inrustrialcraft_2:wrench",
    "inrustrialcraft_2:electric_wrench",
];
const JOULES: &str = "joules";

const DISABLED: &str = "disabled";

pub fn is_wrench(id: &str) -> bool {
    WRENCHES.contains(&id)
}

pub fn joules(nbt: &Compound) -> f64 {
    match nbt.get(&JOULES.into()) {
        Some(Tag::Double(bits)) => f64::from_bits(*bits),
        Some(Tag::Int(value)) => f64::from(*value),
        _ => 0.0,
    }
}

pub fn set_joules(nbt: &mut Compound, value: f64) {
    nbt.insert(JOULES.into(), Tag::Double(value.to_bits()));
}

pub fn eu_for(joules: f64) -> i32 {
    (joules / JOULES_PER_EU).ceil() as i32
}

pub fn int(nbt: &Compound, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        Some(Tag::Short(value)) => i32::from(*value),
        Some(Tag::Byte(value)) => i32::from(*value),
        _ => 0,
    }
}

pub fn set_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

pub fn flag(nbt: &Compound, key: &str) -> bool {
    int(nbt, key) != 0
}

pub fn set_flag(nbt: &mut Compound, key: &str, value: bool) {
    nbt.insert(key.into(), Tag::Byte(i8::from(value)));
}

pub fn ivec3(nbt: &Compound, key: &str, default: i32) -> [i32; 3] {
    match nbt.get(&key.into()) {
        Some(Tag::IntArray(values)) if values.len() == 3 => [values[0], values[1], values[2]],
        _ => [default; 3],
    }
}

pub fn behind(host: &dyn ClientHost, pos: Option<[i32; 3]>) -> Option<Compound> {
    let level = host.client_session().client_level()?;
    host.block_entity(level, pos?)?.data(host)
}

pub const JOULE: (&str, &str) = ("Joule", "J");
pub const WATT: (&str, &str) = ("Watt", "W");
pub const VOLT: (&str, &str) = ("Volt", "V");

pub const VOLTAGE: f64 = 120.0;

pub fn display(value: f64, unit: (&str, &str), short: bool) -> String {
    let (name, symbol) = unit;
    let unit_name = match (short, value > 1.0) {
        (true, _) => symbol.to_string(),
        (false, true) => format!("{name}s"),
        (false, false) => name.to_string(),
    };
    let (scaled, prefix) = if value == 0.0 {
        (0.0, "")
    } else if value <= 1e-3 {
        (value * 1e6, if short { "µ" } else { "micro" })
    } else if value < 1.0 {
        (value * 1e3, if short { "m" } else { "milli" })
    } else if value > 1e6 {
        (value / 1e6, if short { "M" } else { "mega" })
    } else if value > 1e3 {
        (value / 1e3, if short { "k" } else { "kilo" })
    } else {
        (value, "")
    };
    let truncated = (scaled * 100.0) as i64 as f64 / 100.0;
    format!("{truncated:?} {prefix}{unit_name}")
}

pub fn disabled(nbt: &Compound) -> bool {
    int(nbt, DISABLED) > 0
}

pub fn count_down(nbt: &mut Compound) {
    let left = int(nbt, DISABLED);
    if left > 0 {
        set_int(nbt, DISABLED, left - 1);
    }
}

pub fn drain(game: &mut Game, pos: [i32; 3]) {
    game.native_with_mod_block_entity(pos, |entity| {
        set_joules(&mut entity.nbt, 0.0);
        set_int(&mut entity.nbt, DISABLED, DRAIN_TICKS);
    });
}

type Capacity = dyn Fn(&mut dyn ServerHost, &BlockSide) -> f64 + Send + Sync;

type MaxPacket = dyn Fn(&mut dyn ServerHost, &BlockSide) -> Option<i32> + Send + Sync;

struct Intake {
    at: BlockSide,
    capacity: Arc<Capacity>,
    max_packet: Arc<MaxPacket>,
}

impl EuTile for Intake {
    fn takes(&self, _: &mut dyn ServerHost) -> bool {
        true
    }

    fn demand(&self, host: &mut dyn ServerHost) -> i32 {
        let capacity = (*self.capacity)(&mut *host, &self.at);
        let mut game = Game::at(host, self.at.level);
        game.native_with_mod_block_entity(self.at.pos, |entity| {
            eu_for((capacity - joules(&entity.nbt)).max(0.0))
        })
        .unwrap_or(0)
    }

    fn inject(&self, host: &mut dyn ServerHost, packet: i32) -> i32 {
        let max = (*self.max_packet)(&mut *host, &self.at);
        let capacity = (*self.capacity)(&mut *host, &self.at);
        let mut game = Game::at(host, self.at.level);
        if max.is_some_and(|max| packet > max) {
            let [x, y, z] = self.at.pos;
            game.set_block(self.at.pos, "minecraft:air");
            let centre = [f64::from(x) + 0.5, f64::from(y) + 0.5, f64::from(z) + 0.5];
            let _ = game.level.explode(
                game.host,
                None,
                centre,
                1.5,
                false,
                ExplosionInteraction::Block,
                ExplosionSettings::default(),
            );
            return 0;
        }
        let time = game.game_time();
        let (mut changed, mut full) = (false, false);
        let left = game
            .native_with_mod_block_entity(self.at.pos, |entity| {
                let room = (capacity - joules(&entity.nbt)).max(0.0);
                let took = room.min(f64::from(packet) * JOULES_PER_EU);
                let kept = joules(&entity.nbt) + took;
                set_joules(&mut entity.nbt, kept);
                changed = took > 0.0;
                full = kept >= capacity;

                packet - eu_for(took)
            })
            .unwrap_or(packet);

        if changed && (full || time % 10 == 0) {
            game.sync(self.at.pos);
        }
        left
    }
}

pub fn joins(r: &mut dyn Registrar, kind: &BlockEntityTypeKey, capacity: f64) {
    joins_sized(r, kind, move |_, _| capacity, |_, _| None);
}

pub fn joins_sized(
    r: &mut dyn Registrar,
    kind: &BlockEntityTypeKey,
    capacity: impl Fn(&mut dyn ServerHost, &BlockSide) -> f64 + Send + Sync + 'static,
    max_packet: impl Fn(&mut dyn ServerHost, &BlockSide) -> Option<i32> + Send + Sync + 'static,
) {
    let capacity: Arc<Capacity> = Arc::new(capacity);
    let max_packet: Arc<MaxPacket> = Arc::new(max_packet);
    r.block_entity_capability(&EU, kind, move |_, at| {
        Some(Box::new(Intake {
            at,
            capacity: capacity.clone(),
            max_packet: max_packet.clone(),
        }))
    });
}

pub const FILLER: &str = "rustbm:multiblock_filler";

static CLEAR: Mutex<Vec<(String, [i32; 3])>> = Mutex::new(Vec::new());

const HOME: &str = "home";

pub(super) fn set_home(nbt: &mut Compound, dimension: &str) {
    nbt.insert(HOME.into(), Tag::String(dimension.into()));
}

pub(super) fn home(nbt: &Compound) -> Option<String> {
    match nbt.get(&HOME.into()) {
        Some(Tag::String(home)) => home.to_string().ok(),
        _ => None,
    }
}

pub(super) fn container(
    r: &mut dyn Registrar,
    name: &str,
    slots: usize,
    open: usize,
    menu: Option<&str>,
) {
    let block = r.block_key(&format!("rustbm:{name}"));
    let reached: Vec<usize> = (0..open).collect();
    r.block_container(
        &block,
        ModContainer {
            slots,
            menu: menu.map(|menu| format!("rustbm:{menu}")),
            inputs: reached.clone(),
            outputs: reached.clone(),
            faces: std::array::from_fn(|_| reached.clone()),
        },
    );
}

pub(super) fn screen_only(r: &mut dyn Registrar, name: &str) {
    container(r, name, 1, 0, Some(name));
}

pub(super) const HIDDEN: Option<[f32; 2]> = Some([-9999.0, -9999.0]);

pub(super) fn clear_built(nbt: &Compound, cells: Vec<[i32; 3]>) {
    if let Some(home) = home(nbt) {
        clear_later(&home, cells);
    }
}

pub(super) fn clear_later(dimension: &str, cells: Vec<[i32; 3]>) {
    if let Ok(mut list) = CLEAR.lock() {
        list.extend(cells.into_iter().map(|pos| (dimension.to_string(), pos)));
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let dimension = level.dimension_id();
    let due: Vec<[i32; 3]> = {
        let Ok(mut list) = CLEAR.lock() else {
            return;
        };
        let (mine, rest) = std::mem::take(&mut *list)
            .into_iter()
            .partition::<Vec<_>, _>(|(at, _)| at.as_str() == dimension);
        *list = rest;
        mine.into_iter().map(|(_, pos)| pos).collect()
    };
    if due.is_empty() {
        return;
    }
    let mut game = Game::at(host, level);
    for pos in due {
        if game.native_block(pos) == FILLER {
            game.set_block(pos, "minecraft:air");
        }
    }
}

pub const SEAT: &str = "icbm_seat";

const RAILGUN: &str = "rustbm:railgun";

static SEATS: Mutex<Vec<(String, [i32; 3], u32)>> = Mutex::new(Vec::new());

pub fn seat_made(dimension: &str, pos: [i32; 3], seat: u32) {
    if let Ok(mut seats) = SEATS.lock() {
        seats.push((dimension.to_string(), pos, seat));
    }
}

pub fn seat_joined(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    if !event.loaded_from_disk || event.kind != "minecraft:armor_stand" {
        return;
    }
    let Some(seat) = host.entity(event.entity) else {
        return;
    };
    if !seat
        .tags(&*host)
        .is_some_and(|tags| tags.iter().any(|tag| tag == SEAT))
    {
        return;
    }
    let pos = event.pos.map(|c| c.floor() as i32);
    if let Ok(mut seats) = SEATS.lock() {
        seats.push((event.dimension.to_string(), pos, event.entity));
    }
}

pub fn free_seats(host: &mut dyn ServerHost, level: LevelRef) {
    let dimension = level.dimension_id();
    let due: Vec<([i32; 3], u32)> = {
        let Ok(mut seats) = SEATS.lock() else {
            return;
        };
        let (mine, rest) = std::mem::take(&mut *seats)
            .into_iter()
            .partition::<Vec<_>, _>(|(at, _, _)| at.as_str() == dimension);
        *seats = rest;
        mine.into_iter().map(|(_, pos, seat)| (pos, seat)).collect()
    };
    if due.is_empty() {
        return;
    }
    let game = Game::at(host, level);
    let mut kept = Vec::new();
    for (pos, id) in due {
        let Some(seat) = game.host.entity(id) else {
            continue;
        };
        if !seat
            .tags(&*game.host)
            .is_some_and(|tags| tags.iter().any(|tag| tag == SEAT))
        {
            continue;
        }
        if game.native_block(pos) == RAILGUN {
            kept.push((pos, id));
        } else {
            seat.discard(game.host);
        }
    }
    if let Ok(mut seats) = SEATS.lock() {
        seats.extend(
            kept.into_iter()
                .map(|(pos, id)| (dimension.to_string(), pos, id)),
        );
    }
}
