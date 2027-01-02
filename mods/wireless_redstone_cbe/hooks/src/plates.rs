use crate::{Game, world};
use mod_api::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Transmitter,
    Receiver,
    Jammer,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Transmitter, Kind::Receiver, Kind::Jammer];

    pub fn id(self) -> &'static str {
        match self {
            Kind::Transmitter => "wireless_transmitter",
            Kind::Receiver => "wireless_receiver",
            Kind::Jammer => "wireless_jammer",
        }
    }

    pub fn has_dish(self) -> bool {
        self != Kind::Jammer
    }

    pub fn pearl_radius(self) -> f64 {
        if self == Kind::Receiver { 0.04 } else { 0.06 }
    }

    pub fn from_id(id: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.id() == id)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for kind in Kind::ALL {
        let block_kind = r.block_entity_type(kind.id()).blocks(&[kind.id()]).build();
        if let Err(error) = r.block_entity_part(&block_kind, Plate(kind)) {
            log::error!("{}: {error:?}", kind.id());
        }
    }
}

pub fn parse_side(text: &str) -> Option<Direction> {
    Some(match text {
        "down" => Direction::Down,
        "up" => Direction::Up,
        "north" => Direction::North,
        "south" => Direction::South,
        "west" => Direction::West,
        "east" => Direction::East,
        _ => return None,
    })
}

fn flip(d: Direction) -> Direction {
    match d {
        Direction::Down => Direction::Up,
        Direction::Up => Direction::Down,
        Direction::North => Direction::South,
        Direction::South => Direction::North,
        Direction::West => Direction::East,
        Direction::East => Direction::West,
    }
}

fn ring(attached: Direction) -> [Direction; 4] {
    match attached {
        Direction::Down | Direction::Up => [Direction::North, Direction::East, Direction::South, Direction::West],
        Direction::North | Direction::South => [Direction::Up, Direction::East, Direction::Down, Direction::West],
        Direction::East | Direction::West => [Direction::Up, Direction::South, Direction::Down, Direction::North],
    }
}

pub fn front(attached: Direction, rotation: i32) -> Direction {
    ring(attached)[rotation.rem_euclid(4) as usize]
}

pub fn rear(attached: Direction, rotation: i32) -> Direction {
    flip(front(attached, rotation))
}

pub fn rotation_towards(attached: Direction, away: Direction) -> i32 {
    ring(attached).iter().position(|d| *d == away).unwrap_or(0) as i32
}

fn offset(pos: [i32; 3], d: Direction) -> [i32; 3] {
    let [x, y, z] = pos;
    match d {
        Direction::Down => [x, y - 1, z],
        Direction::Up => [x, y + 1, z],
        Direction::North => [x, y, z - 1],
        Direction::South => [x, y, z + 1],
        Direction::West => [x - 1, y, z],
        Direction::East => [x + 1, y, z],
    }
}

pub fn focal(kind: Kind, attached: Direction, rotation: i32, pos: [f64; 3]) -> [f64; 3] {
    let front = front(attached, rotation);
    let _ = kind;
    let lift = 0.0625;
    let [x, y, z] = pos;
    let (dx, dy, dz) = match flip(front) {
        Direction::North => (0.0, 0.0, -0.3125),
        Direction::South => (0.0, 0.0, 0.3125),
        Direction::West => (-0.3125, 0.0, 0.0),
        Direction::East => (0.3125, 0.0, 0.0),
        Direction::Up => (0.0, 0.3125, 0.0),
        Direction::Down => (0.0, -0.3125, 0.0),
    };
    let (ax, ay, az) = match attached {
        Direction::Down => (0.0, lift, 0.0),
        Direction::Up => (0.0, -lift, 0.0),
        Direction::North => (0.0, 0.0, lift),
        Direction::South => (0.0, 0.0, -lift),
        Direction::West => (lift, 0.0, 0.0),
        Direction::East => (-lift, 0.0, 0.0),
    };
    [x + 0.5 + dx + ax, y + 0.5 + dy + ay, z + 0.5 + dz + az]
}

pub fn set_tile_freq(game: &mut Game, pos: [i32; 3], freq: u16) {
    let colour = world::colour_of(freq).map_or(-1, i32::from);
    game.native_with_mod_block_entity(pos, |other| {
        other.nbt.insert("freq".into(), Tag::Int(i32::from(freq)));
        other.nbt.insert("colour".into(), Tag::Int(colour));
    });
}

pub fn tile_freq(game: &mut Game, pos: [i32; 3]) -> Option<u16> {
    game.native_with_mod_block_entity(pos, |other| match other.nbt.get(&"freq".into()) {
        Some(Tag::Int(value)) => u16::try_from(*value).ok(),
        _ => None,
    })
    .flatten()
}

#[mod_api::horizon_part]
impl BlockPart for Plate {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let view = game.look().unwrap_or([0.0, 0.0]);
        let away = match (((view[0] / 90.0).round() as i32).rem_euclid(4)) {
            0 => Direction::South,
            1 => Direction::West,
            2 => Direction::North,
            _ => Direction::East,
        };
        let attached = game
            .native_block_property(event.pos, "attached")
            .and_then(|text| parse_side(&text))
            .unwrap_or(Direction::Down);
        let rotation = rotation_towards(attached, away);
        game.native_set_block_property(event.pos, "rotation", &rotation.to_string());
        let owner = game.player().map(|player| player.to_string());
        game.native_with_mod_block_entity(event.pos, |other| {
            other.nbt.insert("rotation".into(), Tag::Int(rotation));
            other.nbt.insert("attached".into(), Tag::String(attached_name(attached).into()));
            if let Some(owner) = owner {
                other.nbt.insert("owner".into(), Tag::String(owner.into()));
            }
        });
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let (Some(attached), Some(rotation)) = (
            level
                .state_property(event.state, "attached")
                .and_then(parse_side),
            level
                .state_property(event.state, "rotation")
                .and_then(|text| text.parse::<i32>().ok()),
        ) else {
            return;
        };
        let lit = level.state_property(event.state, "lit") == Some("true");
        if self.0 == Kind::Receiver && lit && event.face == rear(attached, rotation) {
            event.signal = 15;
        }
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = self.0 == Kind::Receiver;
    }
}

fn attached_name(d: Direction) -> &'static str {
    match d {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

#[derive(Clone, Copy)]
pub struct Plate(pub Kind);

#[mod_api::horizon_part]
impl BlockEntityPart for Plate {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let attached = match event.entity.nbt.get(&"attached".into()) {
            Some(Tag::String(text)) => parse_side(&String::from_utf16_lossy(&text.0)),
            _ => None,
        }
        .unwrap_or(Direction::Down);
        let rotation = match event.entity.nbt.get(&"rotation".into()) {
            Some(Tag::Int(value)) => *value,
            _ => 0,
        };
        if event.entity.nbt.get(&"joined".into()).is_none() {
            event.entity.nbt.insert("joined".into(), Tag::Int(1));
            world::join(&mut game, event.pos, self.0);
        }
        let rear_pos = offset(event.pos, rear(attached, rotation));
        let powered = game.signal(rear_pos, rear(attached, rotation));
        let lit = match self.0 {
            Kind::Transmitter => powered,
            Kind::Jammer => !powered,
            Kind::Receiver => event.entity.nbt.get(&"lit".into()) == Some(&Tag::String("true".into())),
        };
        if self.0 != Kind::Receiver {
            let was = event.entity.nbt.get(&"lit".into()) == Some(&Tag::String("true".into()));
            if was != lit {
                event.entity.nbt.insert("lit".into(), Tag::String(lit.to_string().into()));
                world::set_on(&mut game, event.pos, lit);
            }
        }
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        crate::plate_look::draw(self.0, host, &event.entity.nbt, event.draw);
    }

    fn on_chunk_unloaded(&self, host: HostSide, event: &mut OnChunkUnloadedEvent<'_>) {
        if let HostSide::Server(host) = host
            && let Some(mut game) = Game::new(host)
            && event.entity.nbt.get(&"joined".into()).is_some()
        {
            event.entity.nbt.remove(&"joined".into());
            world::leave(&mut game, event.pos);
        }
    }

}
