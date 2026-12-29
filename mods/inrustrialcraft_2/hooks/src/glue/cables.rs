//! Every cable (`BlockCable`, `TileEntityCable`, `TileEntityCableDetector`,
//! `TileEntityCableSplitter`): what it joins, and the two that work with redstone.

use super::{label, net};
use ic2::Direction;
use ic2::energy::cable::{Kind, join};
use ic2::energy::net::{Cable, Pos, next};
use mod_api::*;
use rekkit_core::frequency::DyeColor;
use rekkit_hooks::{Game, eu as tiles, game};
use std::collections::HashSet;
use std::sync::Mutex;

/// Cables beside which something changed: what a neighbour joins can only be asked in the cable's
/// own tick. Two dimensions share a place, which costs one needless look.
static STALE: Mutex<Option<HashSet<Pos>>> = Mutex::new(None);
/// Whether the cable has worked its joins out since it was placed.
const JOINED: &str = "joined";
pub const FOAMED: &str = "inrustrialcraft_2:foamed_cable";
/// `tickRate` of the detector and the splitter.
const SWITCH_EVERY: i64 = 20;
/// What the detector had seen go by when it last looked.
const SEEN: &str = "conducted";

fn stale(pos: Pos) {
    if let Ok(mut stale) = STALE.lock() {
        stale.get_or_insert_default().insert(pos);
    }
}

fn take_stale(pos: Pos) -> bool {
    let Ok(mut stale) = STALE.lock() else {
        return false;
    };
    stale.as_mut().is_some_and(|stale| stale.remove(&pos))
}

pub fn register(r: &mut dyn Registrar) {
    let names = Kind::ALL.map(Kind::name);
    let entity = r.block_entity_type("cable").blocks(&names).build();
    if let Err(error) = r.block_entity_part(&entity, CableBlock) {
        log::error!("inrustrialcraft_2:cable: {error:?}");
    }
    r.block_entity_capability(&tiles::EU, &entity, |_, at| Some(Box::new(Wire { at })));
}

/// The cables that are passing a packet on now. A packet that comes back to one is refused, so a loop
/// through a foreign machine cannot run on.
static PASSING: Mutex<Option<HashSet<Pos>>> = Mutex::new(None);

fn enter(pos: Pos) -> bool {
    let Ok(mut passing) = PASSING.lock() else {
        return false;
    };
    passing.get_or_insert_default().insert(pos)
}

fn leave(pos: Pos) {
    if let Ok(mut passing) = PASSING.lock()
        && let Some(passing) = passing.as_mut()
    {
        passing.remove(&pos);
    }
}

/// A cable as an EU tile, so a foreign machine (a RustyRails turbine or loader) can give it energy. It
/// passes the packet on with `net::emit`, as IC2's own generator does, and returns what the net left.
struct Wire {
    at: BlockSide,
}

impl tiles::EuTile for Wire {
    fn takes(&self, host: &mut dyn ServerHost) -> bool {
        let game = Game::at(host, self.at.level);
        matches!(cable_at(&game, self.at.pos), Some(Some(_)))
    }

    fn demand(&self, _: &mut dyn ServerHost) -> i32 {
        // The net takes what its sinks ask for and returns the rest from `inject`, as the Java net does.
        i32::MAX
    }

    fn inject(&self, host: &mut dyn ServerHost, packet: i32) -> i32 {
        let pos = self.at.pos;
        let from = Direction::ALL
            .into_iter()
            .find(|&d| Some(game::face(d)) == self.at.side);
        let Some(from) = from.filter(|_| enter(pos)) else {
            return packet;
        };
        // From the machine, as IC2's generators do: so this cable too loses, burns and shocks, and
        // nothing comes back round to the machine.
        let mut game = Game::at(host, self.at.level);
        let source = next(pos, from);
        let left = net::emit(&mut game, source, &[from.opposite()], packet);
        leave(pos);
        left
    }
}

/// What cable is at `pos`, in foam or not.
pub fn kind_at(game: &Game, pos: Pos) -> Option<Kind> {
    let id = game.native_block(pos);
    if id != FOAMED {
        return Kind::from_id(&id);
    }
    let cable = game.native_block_property(pos, "cable")?;
    Kind::from_id(&format!("inrustrialcraft_2:{cable}"))
}

/// The cable at `pos`; `Some(None)` is one that is out of the net, a splitter with power.
pub fn cable_at(game: &Game, pos: Pos) -> Option<Option<Cable>> {
    let kind = kind_at(game, pos)?;
    let property = |key: &str| game.native_block_property(pos, key);
    if kind == Kind::Splitter && property("active").as_deref() == Some("true") {
        return Some(None);
    }
    // The colour of foam is not the cable's.
    let color = property("color")
        .filter(|_| property("cable").is_none())
        .and_then(|name| paint(&name));
    Some(Some(Cable { kind, color }))
}

/// Black is the cable as it is made.
fn paint(name: &str) -> Option<DyeColor> {
    let dyes = (0..16).map(DyeColor::from_u8);
    let mut dyes = dyes.filter(|&dye| dye != DyeColor::Black);
    dyes.find(|dye| dye.id() == name)
}

/// Works out the sides the cable at `pos` is joined on.
fn look(game: &mut Game, pos: Pos) {
    if Kind::from_id(&game.native_block(pos)).is_none() {
        return;
    }
    let color = |game: &Game, at: Pos| {
        if game.native_block(at) == FOAMED {
            return None;
        }
        let name = game.native_block_property(at, "color");
        name.and_then(|name| paint(&name))
    };
    let mut turned = false;
    let own = color(game, pos);
    for side in Direction::ALL {
        let at = next(pos, side);
        let joined = if kind_at(game, at).is_some() {
            join(own, color(game, at))
        } else {
            tiles::tile(game, at, side.opposite()).is_some()
        };
        let joined = if joined { "true" } else { "false" };
        if game.native_block_property(pos, label(side)).as_deref() != Some(joined) {
            turned |= game.native_set_block_property(pos, label(side), joined);
        }
    }
    if turned {
        net::changed();
    }
}

/// The detector lights when energy went by since it last looked; the splitter parts the net while
/// it has power.
fn switch(game: &mut Game, pos: Pos, kind: Kind, nbt: &mut Compound) {
    let on = match kind {
        Kind::Detector => {
            let now = net::conducted(game, pos);
            let before = nbt.insert(SEEN.into(), Tag::Long(now));
            matches!(before, Some(Tag::Long(before)) if now > before)
        }
        Kind::Splitter => game.native_neighbor_signal(pos) > 0,
        _ => return,
    };
    let on = if on { "true" } else { "false" };
    if game.native_block_property(pos, "active").as_deref() != Some(on) {
        game.native_set_block_property(pos, "active", on);
        if kind == Kind::Splitter {
            net::changed();
        } else {
            game.native_update_signal_neighbors(pos);
        }
    }
}

struct CableBlock;

#[mod_api::horizon_part]
impl BlockPart for CableBlock {
    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        stale([x, y, z]);
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let states = level.block_states();
        let detector = BlockMetadata::name(&states, event.state.block())
            .is_ok_and(|name| Kind::from_id(name) == Some(Kind::Detector));
        if detector && level.state_property(event.state, "active") == Some("true") {
            event.signal = 15;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CableBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let fresh = !event.entity.nbt.contains_key(&JOINED.into());
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if take_stale(pos) || fresh {
            event.entity.nbt.insert(JOINED.into(), Tag::Byte(1));
            look(&mut game, pos);
        }
        if (game.game_time() + i64::from(pos[0] ^ pos[2])).rem_euclid(SWITCH_EVERY) == 0
            && let Some(kind @ (Kind::Detector | Kind::Splitter)) =
                Kind::from_id(&game.native_block(pos))
        {
            switch(&mut game, pos, kind, &mut event.entity.nbt);
        }
    }
}
