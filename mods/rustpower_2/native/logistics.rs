// The logistics machines: sorting machine, retriever and regulator. The first two work on the
// inventory in front (the retriever also on any inventory its front tube network reaches) and
// send out of the back; the regulator stocks what is behind it.

use super::bridge;
use super::movers::{Saved, Source, due};
use super::power::{conductor, exchange, put_conductor};
use super::rp2;
use super::world::{Exit, emit, facing, flush, offset, opposite, powered};
use rp2::core::machine_lib::{PlainCatalog, SlotRange};
use rp2::machine::base::MachineFlags;
use rp2::machine::breaker::{BufferedItem, TubeBuffer};
use rp2::machines::regulator::{REGULATOR_SLOTS, TileRegulator};
use rp2::machines::retriever::{RETRIEVER_SLOTS, TileRetriever};
use rp2::machines::sorter::{SORTER_SLOTS, TileSorter};
use rp2::{BluePowerConductor, Direction, ItemStack};

type Game<'a> = super::super::Game<'a>;
type Entity = super::super::ModBlockEntity;

/// Loads this machine's power node and steps it against the network.
fn node(game: &mut Game, pos: [i32; 3], entity: &Entity) -> BluePowerConductor {
    let mut own = conductor(entity, 4.0);
    exchange(game, pos, &mut own);
    own
}

fn templates<const N: usize>(items: &[Option<ItemStack>]) -> [Option<ItemStack>; N] {
    std::array::from_fn(|i| items.get(i).cloned().flatten())
}

/// The sorting machine at an entity, facing its output `back`.
pub(super) fn load_sorter(e: &rp2::ModBlockEntity, back: Direction, volts: f64) -> TileSorter {
    let saved = Saved::load(e);
    let mut t = TileSorter::new(back);
    t.read_nbt(&e.nbt);
    t.rotation = back;
    t.voltage = volts;
    t.flags = MachineFlags::from_bits(saved.flags);
    t.scheduled_tick = saved.sched;
    t.contents = templates::<SORTER_SLOTS>(&e.items);
    t
}

pub(super) fn save_sorter(t: &TileSorter, e: &mut rp2::ModBlockEntity) {
    t.write_nbt(&mut e.nbt);
    let saved = Saved {
        flags: t.flags.to_bits(),
        sched: t.scheduled_tick,
        buffer: TubeBuffer::default(),
    };
    saved.store(e);
}

pub fn sorting_machine(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut own = node(game, pos, entity);
    let before = bridge::entity(entity);
    let mut e = before.clone();
    let front = facing(game, pos);
    let back = opposite(front);
    let on = powered(game, pos);
    let mut t = load_sorter(&e, back, own.voltage);
    let source = t.is_due(on).then(|| Source::read(game, pos, front));
    let mut inv = source.as_ref().map_or_else(Vec::new, |s| s.before.clone());
    let range = SlotRange::all(inv.len());
    let mut exit = Exit::new(pos, back);
    let mut out = |item: &BufferedItem| exit.hand(game, item);
    t.tick(on, &mut inv, range, &PlainCatalog, &mut out);
    exit.back_to(&mut t.buffer);
    if let Some(source) = source {
        source.apply(game, &inv);
    }
    if t.power_drawn > 0.0 {
        own.draw_power(t.power_drawn);
    }
    save_sorter(&t, &mut e);
    bridge::store(&before, &e, entity);
    put_conductor(entity, &own);
}

/// The retriever at an entity, facing its output `back`.
pub(super) fn load_retriever(e: &rp2::ModBlockEntity, back: Direction) -> TileRetriever {
    let saved = Saved::load(e);
    let mut t = TileRetriever::new(back);
    t.read_nbt(&e.nbt);
    t.rotation = back;
    t.flags = MachineFlags::from_bits(saved.flags);
    t.scheduled_tick = saved.sched;
    t.contents = templates::<RETRIEVER_SLOTS>(&e.items);
    t.buffer = saved.buffer;
    t
}

pub(super) fn save_retriever(t: TileRetriever, e: &mut rp2::ModBlockEntity) {
    t.write_nbt(&mut e.nbt);
    let saved = Saved {
        flags: t.flags.to_bits(),
        sched: t.scheduled_tick,
        buffer: t.buffer,
    };
    saved.store(e);
}

pub fn retriever(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut own = node(game, pos, entity);
    let before = bridge::entity(entity);
    let mut e = before.clone();
    let front = facing(game, pos);
    let back = opposite(front);
    let mut t = load_retriever(&e, back);
    t.voltage = own.voltage;
    let was = t.flags.powered;
    t.on_pulse(powered(game, pos));
    if t.flags.powered && !was {
        let ahead = offset(pos, front);
        let tubes = super::tubes::weight(&game.native_block(ahead)).is_some();
        let sources: Vec<([i32; 3], Direction)> = if tubes {
            super::tubes::ends(game, pos, ahead)
        } else {
            vec![(ahead, back)]
        };
        for (at, side) in sources {
            // The source container as if it stood in front of a machine facing it.
            let source = Source::read(game, offset(at, side), opposite(side));
            let mut inv = source.before.clone();
            let range = SlotRange::all(inv.len());
            let got = if tubes {
                let item = t.retrieve(&mut inv, range, &PlainCatalog);
                item.is_some_and(|i| {
                    super::tubes::retrieve(game, offset(at, side), opposite(side), i)
                })
            } else {
                t.handle_extract(&mut inv, range, &PlainCatalog)
            };
            if got {
                source.apply(game, &inv);
                break;
            }
        }
    }
    if due(&mut t.scheduled_tick) {
        t.flags.active = false;
    }
    if t.power_drawn > 0.0 {
        own.draw_power(t.power_drawn);
    }
    // A blocked one tries again twice a second.
    if !t.buffer.plugged || game.world.game_time % 10 == 0 {
        flush(game, pos, back, &mut t.buffer);
    }
    save_retriever(t, &mut e);
    bridge::store(&before, &e, entity);
    put_conductor(entity, &own);
}

/// What tubes bring in at its front waits in its middle slots until it has all its first nine
/// ask for; then it goes out of the back, keeping what is there stocked as the last nine say.
pub fn regulator(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    if entity.items.len() < REGULATOR_SLOTS {
        return;
    }
    let before = bridge::entity(entity);
    let mut e = before.clone();
    let back = opposite(facing(game, pos));
    let mut t = load_regulator(&e, back);
    let behind = (t.scheduled_tick == Some(1)).then(|| Source::read(game, pos, back));
    let behind = behind.filter(|s| s.found).map(|s| s.before);
    let mut exit = Exit::new(pos, back);
    let mut out = |item: &BufferedItem| exit.hand(game, item);
    t.tick(behind.as_deref(), &PlainCatalog, &mut out);
    exit.back_to(&mut t.buffer);
    emit(game, pos, t.flags.powered);
    save_regulator(t, &mut e);
    bridge::store(&before, &e, entity);
}

pub(super) fn load_regulator(e: &rp2::ModBlockEntity, back: Direction) -> TileRegulator {
    let saved = Saved::load(e);
    let number = |key: &str| e.nbt.get(key).and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut t = TileRegulator::new(back);
    t.mode = number("mode");
    t.color = number("color");
    t.flags = MachineFlags::from_bits(saved.flags);
    // At least one tick, so that `Some(1)` is always the due one.
    t.scheduled_tick = saved.sched.map(|n| n.max(1));
    t.buffer = saved.buffer;
    t.contents = templates::<REGULATOR_SLOTS>(&e.items);
    t
}

pub(super) fn save_regulator(t: TileRegulator, e: &mut rp2::ModBlockEntity) {
    e.items[..REGULATOR_SLOTS].clone_from_slice(&t.contents);
    let saved = Saved {
        flags: t.flags.to_bits(),
        sched: t.scheduled_tick,
        buffer: t.buffer,
    };
    saved.store(e);
}
