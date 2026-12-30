//! Network messages: what each one holds, its form in bytes, who is near enough to get it, and the server's config
//! on the client.
//!
//! All go from the server to the client. The only two the other way in the original belong to the deferred carpet, and
//! block entities are synced by the engine.
//!
//! To add a message:
//! 1. Give it a variant in [`Message`] with a free id, an arm in `encode` and one in `decode`, and a value in the test
//!    `samples`, which then checks its round trip and that broken bytes are refused.
//! 2. Send it with `to_player` or `to_near` of `hooks/src/glue/net.rs`, and call its handler from `receive` there.
//!
//! The original's numbers are the ids (`PacketHandler`), and values are big-endian, as Java writes them.

use crate::aspects::aspect::Aspect;
use crate::aura::node::NodeType;
use crate::bellows::Facing;
use crate::config::Config;

/// How far, in blocks, sparkles, bubbles and wisp zaps are seen.
pub const EFFECT_RANGE: f64 = 64.0;
/// How far, in blocks, a bore's digging is seen.
pub const BORE_RANGE: f64 = 96.0;
/// The most bytes in a research key.
pub const MAX_KEY: usize = 64;
/// The most research keys in one message.
pub const MAX_KEYS: usize = 1024;
/// The most bytes of the aspect table in one message.
pub const MAX_TABLE_PART: usize = 60_000;
/// No message is longer than this, in bytes.
pub const MAX_BYTES: usize = 3 + MAX_KEYS * (2 + MAX_KEY);

#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// A bore at `at` begins to dig a block; `dig` is relative to it.
    BoreDig {
        at: [i32; 3],
        dig: [i8; 3],
    },
    /// It has dug the block, which the client still has. A block event in the original.
    BoreDug {
        at: [i32; 3],
        dig: [i8; 3],
    },
    AuraNode {
        key: u32,
        at: [f32; 3],
        level: i16,
        base: i16,
        /// The sum over all aspects.
        flux: i16,
        locked: bool,
        kind: NodeType,
    },
    /// Vis flows between two nodes. Drawn only with the Goggles of Revealing on.
    AuraTransfer {
        from: [f32; 3],
        to: [f32; 3],
    },
    AuraNodeGone {
        key: u32,
    },
    /// Both are entity ids. Nothing is drawn when the client does not know one of them.
    WispZap {
        source: i32,
        target: i32,
    },
    /// Colour 0 is a structure made with a wand, 3 the trade wand, -1 any for each sparkle.
    Sparkle {
        at: [i32; 3],
        colour: i8,
        count: i8,
    },
    Bubbles {
        at: [i32; 3],
        rgb: [f32; 3],
    },
    /// The infernal furnace with its heart at `at` throws a result out of its front. A block event in the original.
    FurnaceSparks {
        at: [i32; 3],
        front: Facing,
    },
    /// One research is finished: the client learns it and shows the popup.
    ResearchFinished(String),
    /// Everything the player has finished, without a popup.
    AllFinished(Vec<String>),
    ServerConfig(ServerConfig),
    /// A part of the data packs' item aspects, for [`TableParts`]. Not in the original, where every client has them.
    ItemAspects {
        part: u8,
        last: bool,
        bytes: Vec<u8>,
    },
    /// The Pickaxe of the Core found this behind the side `face` of the block at `at`: for the one who clicked.
    /// Not in the original, whose client rolls the drops itself.
    CoreAspect {
        at: [i32; 3],
        face: [i8; 3],
        aspect: Aspect,
        amount: i32,
    },
    /// A frost shard or a golem's dart, by its entity id, came to rest in a block at the game time `since`; `turn` is
    /// its yaw and pitch. Not in the original, whose client flies them by the same rules as the server.
    ThrownRests {
        entity: u32,
        since: i64,
        at: [f64; 3],
        turn: [f64; 2],
    },
    /// Its block changed: it flies again.
    ThrownLoose {
        entity: u32,
    },
}

/// The bytes are no message of ours, or the message is too long to send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused;

impl Message {
    pub fn encode(&self) -> Result<Vec<u8>, Refused> {
        let mut out = Out(Vec::new());
        match self {
            Self::BoreDig { at, dig } => {
                out.id(13);
                out.ints(*at);
                dig.iter().for_each(|part| out.byte(*part));
            }
            Self::AuraNode {
                key,
                at,
                level,
                base,
                flux,
                locked,
                kind,
            } => {
                out.id(20);
                out.put(key.to_be_bytes());
                out.floats(*at);
                for value in [level, base, flux] {
                    out.put(value.to_be_bytes());
                }
                out.flag(*locked);
                out.id(kind.id());
            }
            Self::AuraTransfer { from, to } => {
                out.id(21);
                out.floats(*from);
                out.floats(*to);
            }
            Self::AuraNodeGone { key } => {
                out.id(22);
                out.put(key.to_be_bytes());
            }
            Self::WispZap { source, target } => {
                out.id(41);
                out.put(source.to_be_bytes());
                out.put(target.to_be_bytes());
            }
            Self::Sparkle { at, colour, count } => {
                out.id(60);
                out.ints(*at);
                out.byte(*colour);
                out.byte(*count);
            }
            Self::Bubbles { at, rgb } => {
                out.id(61);
                out.ints(*at);
                out.floats(*rgb);
            }
            Self::FurnaceSparks { at, front } => {
                out.id(62);
                out.ints(*at);
                out.id(*front as u8);
            }
            Self::BoreDug { at, dig } => {
                out.id(63);
                out.ints(*at);
                dig.iter().for_each(|part| out.byte(*part));
            }
            Self::ResearchFinished(key) => {
                out.id(100);
                out.key(key)?;
            }
            Self::AllFinished(keys) => {
                if keys.len() > MAX_KEYS {
                    return Err(Refused);
                }
                out.id(101);
                out.length(keys.len())?;
                keys.iter().try_for_each(|key| out.key(key))?;
            }
            Self::ServerConfig(config) => {
                out.id(110);
                out.flag(config.allow_cheat_sheet);
                out.flag(config.allow_warded_stone);
                out.byte(config.base_safe_chance);
                out.byte(config.base_safe_loss);
                out.byte(config.base_thorough_chance);
                out.byte(config.base_thorough_loss);
                out.byte(config.base_exp_chance);
            }
            Self::ItemAspects { part, last, bytes } => {
                if bytes.len() > MAX_TABLE_PART {
                    return Err(Refused);
                }
                out.id(111);
                out.id(*part);
                out.flag(*last);
                out.length(bytes.len())?;
                out.0.extend(bytes);
            }
            Self::CoreAspect {
                at,
                face,
                aspect,
                amount,
            } => {
                out.id(112);
                out.ints(*at);
                face.iter().for_each(|part| out.byte(*part));
                out.id(aspect.id());
                out.put(amount.to_be_bytes());
            }
            Self::ThrownRests {
                entity,
                since,
                at,
                turn,
            } => {
                out.id(113);
                out.put(entity.to_be_bytes());
                out.put(since.to_be_bytes());
                for value in at.iter().chain(turn) {
                    out.put(value.to_be_bytes());
                }
            }
            Self::ThrownLoose { entity } => {
                out.id(114);
                out.put(entity.to_be_bytes());
            }
        }
        Ok(out.0)
    }

    /// Reads one message, which must fill `bytes` exactly.
    pub fn decode(bytes: &[u8]) -> Result<Self, Refused> {
        let mut input = In(bytes);
        let message = match input.id()? {
            13 => Self::BoreDig {
                at: input.ints()?,
                dig: [input.byte()?, input.byte()?, input.byte()?],
            },
            20 => Self::AuraNode {
                key: u32::from_be_bytes(input.take()?),
                at: input.floats()?,
                level: i16::from_be_bytes(input.take()?),
                base: i16::from_be_bytes(input.take()?),
                flux: i16::from_be_bytes(input.take()?),
                locked: input.flag()?,
                kind: *NodeType::ALL.get(usize::from(input.id()?)).ok_or(Refused)?,
            },
            21 => Self::AuraTransfer {
                from: input.floats()?,
                to: input.floats()?,
            },
            22 => Self::AuraNodeGone {
                key: u32::from_be_bytes(input.take()?),
            },
            41 => Self::WispZap {
                source: input.int()?,
                target: input.int()?,
            },
            60 => Self::Sparkle {
                at: input.ints()?,
                colour: input.byte()?,
                count: input.byte()?,
            },
            61 => Self::Bubbles {
                at: input.ints()?,
                rgb: input.floats()?,
            },
            62 => Self::FurnaceSparks {
                at: input.ints()?,
                front: *Facing::ALL.get(usize::from(input.id()?)).ok_or(Refused)?,
            },
            63 => Self::BoreDug {
                at: input.ints()?,
                dig: [input.byte()?, input.byte()?, input.byte()?],
            },
            100 => Self::ResearchFinished(input.key()?),
            101 => {
                let count = input.length()?;
                if count > MAX_KEYS {
                    return Err(Refused);
                }
                Self::AllFinished((0..count).map(|_| input.key()).collect::<Result<_, _>>()?)
            }
            110 => Self::ServerConfig(ServerConfig {
                allow_cheat_sheet: input.flag()?,
                allow_warded_stone: input.flag()?,
                base_safe_chance: input.byte()?,
                base_safe_loss: input.byte()?,
                base_thorough_chance: input.byte()?,
                base_thorough_loss: input.byte()?,
                base_exp_chance: input.byte()?,
            }),
            111 => Self::ItemAspects {
                part: input.id()?,
                last: input.flag()?,
                bytes: input.bytes(MAX_TABLE_PART)?,
            },
            112 => Self::CoreAspect {
                at: input.ints()?,
                face: [input.byte()?, input.byte()?, input.byte()?],
                aspect: Aspect::from_id(input.id()?),
                amount: input.int()?,
            },
            113 => Self::ThrownRests {
                entity: u32::from_be_bytes(input.take()?),
                since: i64::from_be_bytes(input.take()?),
                at: [input.double()?, input.double()?, input.double()?],
                turn: [input.double()?, input.double()?],
            },
            114 => Self::ThrownLoose {
                entity: u32::from_be_bytes(input.take()?),
            },
            _ => return Err(Refused),
        };
        if input.0.is_empty() {
            Ok(message)
        } else {
            Err(Refused)
        }
    }
}

/// The bytes written so far.
struct Out(Vec<u8>);

impl Out {
    fn put<const N: usize>(&mut self, bytes: [u8; N]) {
        self.0.extend(bytes);
    }

    fn id(&mut self, id: u8) {
        self.0.push(id);
    }

    fn byte(&mut self, value: i8) {
        self.put(value.to_be_bytes());
    }

    fn flag(&mut self, value: bool) {
        self.0.push(value.into());
    }

    fn ints(&mut self, values: [i32; 3]) {
        for value in values {
            self.put(value.to_be_bytes());
        }
    }

    fn floats(&mut self, values: [f32; 3]) {
        for value in values {
            self.put(value.to_be_bytes());
        }
    }

    fn length(&mut self, length: usize) -> Result<(), Refused> {
        self.put(u16::try_from(length).map_err(|_| Refused)?.to_be_bytes());
        Ok(())
    }

    fn key(&mut self, key: &str) -> Result<(), Refused> {
        if key.len() > MAX_KEY {
            return Err(Refused);
        }
        self.length(key.len())?;
        self.0.extend(key.as_bytes());
        Ok(())
    }
}

/// The bytes not read yet.
struct In<'a>(&'a [u8]);

impl In<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], Refused> {
        let (taken, rest) = self.0.split_first_chunk().ok_or(Refused)?;
        self.0 = rest;
        Ok(*taken)
    }

    fn id(&mut self) -> Result<u8, Refused> {
        self.take::<1>().map(|[id]| id)
    }

    fn byte(&mut self) -> Result<i8, Refused> {
        self.take().map(i8::from_be_bytes)
    }

    fn flag(&mut self) -> Result<bool, Refused> {
        match self.id()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(Refused),
        }
    }

    fn int(&mut self) -> Result<i32, Refused> {
        self.take().map(i32::from_be_bytes)
    }

    fn ints(&mut self) -> Result<[i32; 3], Refused> {
        Ok([self.int()?, self.int()?, self.int()?])
    }

    /// Infinity and NaN are refused: no position or colour is one.
    fn float(&mut self) -> Result<f32, Refused> {
        let value = f32::from_be_bytes(self.take()?);
        if value.is_finite() {
            Ok(value)
        } else {
            Err(Refused)
        }
    }

    fn floats(&mut self) -> Result<[f32; 3], Refused> {
        Ok([self.float()?, self.float()?, self.float()?])
    }

    /// As [`Self::float`].
    fn double(&mut self) -> Result<f64, Refused> {
        let value = f64::from_be_bytes(self.take()?);
        value.is_finite().then_some(value).ok_or(Refused)
    }

    fn length(&mut self) -> Result<usize, Refused> {
        self.take().map(|bytes| u16::from_be_bytes(bytes).into())
    }

    fn bytes(&mut self, most: usize) -> Result<Vec<u8>, Refused> {
        let length = self.length()?;
        if length > most {
            return Err(Refused);
        }
        let (bytes, rest) = self.0.split_at_checked(length).ok_or(Refused)?;
        self.0 = rest;
        Ok(bytes.to_vec())
    }

    fn key(&mut self) -> Result<String, Refused> {
        String::from_utf8(self.bytes(MAX_KEY)?).map_err(|_| Refused)
    }
}

/// The messages that carry `table` to a client, in the order to send them.
pub fn table_messages(table: &[u8]) -> Result<Vec<Message>, Refused> {
    let count = table.len().div_ceil(MAX_TABLE_PART).max(1);
    let last = u8::try_from(count - 1).map_err(|_| Refused)?;
    let messages = (0..=last).map(|part| {
        let from = usize::from(part) * MAX_TABLE_PART;
        let to = table.len().min(from + MAX_TABLE_PART);
        Message::ItemAspects {
            part,
            last: part == last,
            bytes: table[from..to].to_vec(),
        }
    });
    Ok(messages.collect())
}

/// Puts the parts of [`table_messages`] together again.
#[derive(Debug, Default)]
pub struct TableParts {
    next: usize,
    bytes: Vec<u8>,
}

impl TableParts {
    pub const fn new() -> Self {
        Self {
            next: 0,
            bytes: Vec::new(),
        }
    }

    /// The whole table with its last part. The first part starts anew; one out of turn is ignored.
    pub fn add(&mut self, part: u8, last: bool, bytes: &[u8]) -> Option<Vec<u8>> {
        if part == 0 {
            *self = Self::new();
        }
        if usize::from(part) != self.next {
            return None;
        }
        self.next += 1;
        self.bytes.extend(bytes);
        last.then(|| std::mem::take(self).bytes)
    }
}

/// Whether a player at `player` gets a message sent to those within `range` blocks of `from`, in the same dimension.
pub fn receives(from: [f64; 3], player: [f64; 3], range: f64) -> bool {
    let squares = from.iter().zip(player).map(|(a, b)| (a - b).powi(2));
    squares.sum::<f64>() <= range * range
}

/// The options that the server decides for its clients. Chances are in percent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ServerConfig {
    pub allow_cheat_sheet: bool,
    pub allow_warded_stone: bool,
    pub base_safe_chance: i8,
    pub base_safe_loss: i8,
    pub base_thorough_chance: i8,
    pub base_thorough_loss: i8,
    pub base_exp_chance: i8,
}

impl From<&Config> for ServerConfig {
    /// A chance that does not fit its byte becomes the nearest that does. The original cut it off, so that 200 % was
    /// sent as -56 %.
    fn from(config: &Config) -> Self {
        let byte = |value: i32| value.clamp(i8::MIN.into(), i8::MAX.into()) as i8;
        Self {
            allow_cheat_sheet: config.allow_cheat_sheet,
            allow_warded_stone: config.allow_warded_stone,
            base_safe_chance: byte(config.base_safe_chance),
            base_safe_loss: byte(config.base_safe_loss),
            base_thorough_chance: byte(config.base_thorough_chance),
            base_thorough_loss: byte(config.base_thorough_loss),
            base_exp_chance: byte(config.base_exp_chance),
        }
    }
}

/// A client's own values of these options, and the server's while it is connected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientConfig {
    own: ServerConfig,
    server: Option<ServerConfig>,
}

impl ClientConfig {
    pub fn new(own: ServerConfig) -> Self {
        Self { own, server: None }
    }

    /// The server sent its values.
    pub fn connect(&mut self, server: ServerConfig) {
        self.server = Some(server);
    }

    pub fn disconnect(&mut self) {
        self.server = None;
    }

    /// The values that count now.
    pub fn current(&self) -> ServerConfig {
        self.server.unwrap_or(self.own)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOW: ServerConfig = ServerConfig {
        allow_cheat_sheet: false,
        allow_warded_stone: true,
        base_safe_chance: i8::MIN,
        base_safe_loss: 1,
        base_thorough_chance: 2,
        base_thorough_loss: 3,
        base_exp_chance: 4,
    };
    const HIGH: ServerConfig = ServerConfig {
        allow_cheat_sheet: true,
        allow_warded_stone: false,
        base_safe_chance: i8::MAX,
        base_safe_loss: 5,
        base_thorough_chance: 6,
        base_thorough_loss: 7,
        base_exp_chance: 8,
    };

    /// Each message with its smallest and its largest values.
    fn samples() -> Vec<Message> {
        let mut all = Vec::new();
        for (int, float, short, byte) in [
            (i32::MIN, f32::MIN, i16::MIN, i8::MIN),
            (i32::MAX, f32::MAX, i16::MAX, i8::MAX),
        ] {
            let high = int > 0;
            let key = if high { u32::MAX } else { 0 };
            let at = [int, 1, 2];
            let spot = [float, 0.5, -0.25];
            let name = "K".repeat(if high { MAX_KEY } else { 0 });
            all.extend([
                Message::BoreDig {
                    at,
                    dig: [byte, 1, -1],
                },
                Message::AuraNode {
                    key,
                    at: spot,
                    level: short,
                    base: 7,
                    flux: 8,
                    locked: high,
                    kind: NodeType::ALL[if high { 3 } else { 0 }],
                },
                Message::AuraTransfer {
                    from: spot,
                    to: [1.0, 2.0, float],
                },
                Message::AuraNodeGone { key },
                Message::WispZap {
                    source: int,
                    target: 9,
                },
                Message::Sparkle {
                    at,
                    colour: byte,
                    count: byte,
                },
                Message::Bubbles { at, rgb: spot },
                Message::FurnaceSparks {
                    at,
                    front: Facing::ALL[if high { 3 } else { 0 }],
                },
                Message::BoreDug {
                    at,
                    dig: [byte, 1, -1],
                },
                Message::ResearchFinished(name.clone()),
                Message::AllFinished(vec![name; if high { MAX_KEYS } else { 0 }]),
                Message::ServerConfig(if high { HIGH } else { LOW }),
                Message::ItemAspects {
                    part: if high { u8::MAX } else { 0 },
                    last: high,
                    bytes: vec![7; if high { MAX_TABLE_PART } else { 0 }],
                },
                Message::CoreAspect {
                    at,
                    face: [0, byte, 1],
                    aspect: if high { Aspect::Eldritch } else { Aspect::Fire },
                    amount: int,
                },
                Message::ThrownRests {
                    entity: key,
                    since: if high { i64::MAX } else { i64::MIN },
                    at: [f64::from(float), 0.5, -0.25],
                    turn: [-180.0, 90.0],
                },
                Message::ThrownLoose { entity: key },
            ]);
        }
        all
    }

    #[test]
    fn every_message_survives_the_round_trip() {
        for message in samples() {
            let bytes = message.encode().unwrap();
            assert!(bytes.len() <= MAX_BYTES);
            assert_eq!(Message::decode(&bytes), Ok(message));
        }
    }

    #[test]
    fn a_byte_too_few_or_too_many_is_refused() {
        for message in samples() {
            let mut bytes = message.encode().unwrap();
            assert_eq!(Message::decode(&bytes[..bytes.len() - 1]), Err(Refused));
            bytes.push(0);
            assert_eq!(Message::decode(&bytes), Err(Refused));
        }
        assert_eq!(Message::decode(&[]), Err(Refused));
    }

    #[test]
    fn a_table_is_sent_in_parts() {
        for (length, count) in [
            (0, 1),
            (MAX_TABLE_PART, 1),
            (MAX_TABLE_PART + 1, 2),
            (MAX_TABLE_PART * 3, 3),
        ] {
            let table: Vec<u8> = (0..length).map(|n| (n % 251) as u8).collect();
            let messages = table_messages(&table).unwrap();
            assert_eq!(messages.len(), count);
            let mut parts = TableParts::new();
            // One that broke off before is forgotten.
            parts.add(0, false, &[1, 2, 3]);
            let mut whole = None;
            for message in &messages {
                assert_eq!(whole, None);
                let Message::ItemAspects { part, last, bytes } = message else {
                    panic!("{message:?}");
                };
                whole = parts.add(*part, *last, bytes);
            }
            assert_eq!(whole, Some(table));
        }
        assert_eq!(TableParts::new().add(1, true, &[1]), None);
        let long = vec![0; MAX_TABLE_PART * 256 + 1];
        assert_eq!(table_messages(&long), Err(Refused));
    }

    #[test]
    fn unknown_ids_are_refused() {
        let known = [
            13, 20, 21, 22, 41, 60, 61, 62, 63, 100, 101, 110, 111, 112, 113, 114,
        ];
        for id in (0..=u8::MAX).filter(|id| !known.contains(id)) {
            for length in 0..40 {
                let mut bytes = vec![0; length + 1];
                bytes[0] = id;
                assert_eq!(Message::decode(&bytes), Err(Refused), "{id}");
            }
        }
    }

    #[test]
    fn long_or_broken_text_is_refused() {
        let long = "K".repeat(MAX_KEY + 1);
        assert_eq!(
            Message::ResearchFinished(long.clone()).encode(),
            Err(Refused)
        );
        let many = vec![String::new(); MAX_KEYS + 1];
        assert_eq!(Message::AllFinished(many).encode(), Err(Refused));

        let mut bytes = vec![100, 0, long.len() as u8];
        bytes.extend(long.as_bytes());
        assert_eq!(Message::decode(&bytes), Err(Refused));
        assert_eq!(Message::decode(&[100, 0, 1, 0xff]), Err(Refused));

        let count = MAX_KEYS + 1;
        let mut bytes = vec![101];
        bytes.extend((count as u16).to_be_bytes());
        bytes.extend(vec![0; count * 2]);
        assert_eq!(Message::decode(&bytes), Err(Refused));
    }

    #[test]
    fn values_out_of_range_are_refused() {
        let mut flag = Message::ServerConfig(LOW).encode().unwrap();
        flag[1] = 2;
        assert_eq!(Message::decode(&flag), Err(Refused));

        for float in [f32::NAN, f32::INFINITY] {
            let bubbles = Message::Bubbles {
                at: [0; 3],
                rgb: [0.0, float, 0.0],
            };
            assert_eq!(Message::decode(&bubbles.encode().unwrap()), Err(Refused));
        }

        let rests = Message::ThrownRests {
            entity: 1,
            since: 2,
            at: [0.0, f64::NAN, 0.0],
            turn: [0.0; 2],
        };
        assert_eq!(Message::decode(&rests.encode().unwrap()), Err(Refused));

        let node = samples().swap_remove(1);
        let mut bytes = node.encode().unwrap();
        *bytes.last_mut().unwrap() = 4;
        assert_eq!(Message::decode(&bytes), Err(Refused));
    }

    #[test]
    fn a_sparkle_reaches_64_blocks_and_not_65() {
        let from = [10.0, 70.0, -5.0];
        for axis in 0..3 {
            for sign in [1.0, -1.0] {
                let mut player = from;
                player[axis] += 64.0 * sign;
                assert!(receives(from, player, EFFECT_RANGE));
                player[axis] += sign;
                assert!(!receives(from, player, EFFECT_RANGE));
            }
        }
        // A ball, not a cube.
        assert!(!receives([0.0; 3], [40.0; 3], EFFECT_RANGE));
    }

    #[test]
    fn the_servers_config_counts_only_while_connected() {
        let mut config = ClientConfig::new(LOW);
        assert_eq!(config.current(), LOW);
        config.connect(HIGH);
        assert_eq!(config.current(), HIGH);
        config.disconnect();
        assert_eq!(config.current(), LOW);
    }

    #[test]
    fn the_server_config_is_taken_from_the_file() {
        let config = Config {
            base_safe_loss: 200,
            base_exp_chance: -200,
            ..Config::default()
        };
        let expected = ServerConfig {
            allow_cheat_sheet: false,
            allow_warded_stone: true,
            base_safe_chance: 15,
            base_safe_loss: 127,
            base_thorough_chance: 55,
            base_thorough_loss: 75,
            base_exp_chance: -128,
        };
        assert_eq!(ServerConfig::from(&config), expected);
    }
}
