// The computer: the processor with its backplane and Redbus, the terminal, the disk drive and
// the IO expander. The domain's `control::rig` runs one tick; this finds what stands where and
// writes back what it changed.

use super::bridge;
use super::rp2;
use super::world::{facing, offset, opposite};
use rp2::Direction;
use rp2::control::cpu::El02;
use rp2::control::rig::{self, Device, Site};
use rp2::logic::Wire;
use rp2::machine::backplane::Backplane;
use rp2::machine::disk::FloppyDisk;
use std::collections::{HashMap, HashSet};

type Game<'a> = super::super::Game<'a>;
type Entity = super::super::ModBlockEntity;
type Stack = super::super::ItemStack;
type Nbt = HashMap<String, String>;

/// The longest cable run one search walks.
const MAX_CABLES: usize = 1024;
/// The disk drive's slot.
const DISK: usize = 0;

/// The saved state of a device: its block entity's, and what is on the disk in its slot, which
/// the disk item itself carries.
fn view(e: &Entity) -> Nbt {
    let mut nbt = bridge::entity(e).nbt;
    nbt.retain(|k, _| !k.starts_with("disk"));
    if let Some(Some(stack)) = e.items.get(DISK) {
        nbt.insert("disk".into(), stack.item.to_string());
        nbt.extend(bridge::custom_data(stack));
    }
    nbt
}

/// Writes a device back: `before` is what `view` gave.
fn put(e: &mut Entity, before: &Nbt, after: &Nbt) {
    if before == after {
        return;
    }
    let (disk, own): (Nbt, Nbt) = after
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .partition(|(k, _)| k.starts_with("disk"));
    let old = bridge::entity(e);
    let mut new = old.clone();
    new.nbt.extend(own);
    bridge::store(&old, &new, e);
    let written = disk
        .iter()
        .any(|(k, v)| k != "disk" && before.get(k) != Some(v));
    if written && let Some(Some(stack)) = e.items.get_mut(DISK) {
        bridge::set_custom_data(stack, disk.iter().filter(|(k, _)| *k != "disk"));
        if let Some(label) = disk.get("disk_label") {
            bridge::set_name(stack, label);
        }
    }
}

fn is_cable(block: &str) -> bool {
    block == "rustpower_2:ribbon_cable"
}

/// The world around the computer at `pos`.
struct Around<'a, 'g> {
    game: &'a mut Game<'g>,
    pos: [i32; 3],
    /// Where the backplane runs: away from the front.
    back: Direction,
}

impl Around<'_, '_> {
    fn bank_pos(&self, bank: usize) -> [i32; 3] {
        (0..=bank).fold(self.pos, |at, _| offset(at, self.back))
    }
}

impl Site for Around<'_, '_> {
    fn backplane(&mut self, bank: usize) -> Option<Backplane> {
        let at = self.bank_pos(bank);
        match self.game.native_block(at).as_str() {
            "rustpower_2:backplane" => Some(Backplane::bare(0)),
            "rustpower_2:ram_module" => {
                let nbt = self.game.native_with_mod_block_entity(at, |e| view(e));
                Some(Backplane::from_nbt_map(true, &nbt.unwrap_or_default()))
            }
            _ => None,
        }
    }

    /// Breadth first through ribbon cable, as `RedbusLib.getAddr`: the nearest device wins.
    fn device(&mut self, address: u8) -> Option<([i32; 3], Device)> {
        let mut seen = HashSet::from([self.pos]);
        let mut reached = vec![self.pos];
        let mut next = 0;
        while next < reached.len() {
            let from = reached[next];
            next += 1;
            for d in Direction::ALL {
                let at = offset(from, d);
                if !seen.insert(at) {
                    continue;
                }
                let block = self.game.native_block(at);
                if Device::is(&block) {
                    let nbt = self.game.native_with_mod_block_entity(at, |e| view(e));
                    let device = Device::load(&block, &nbt.unwrap_or_default());
                    if let Some(device) = device.filter(|d| d.address() == address) {
                        return Some((at, device));
                    }
                } else if is_cable(&block) && reached.len() < MAX_CABLES {
                    reached.push(at);
                }
            }
        }
        None
    }
}

pub fn cpu(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = view(entity);
    let mut cpu = El02::load(&before);
    if cpu.running() {
        let back = opposite(facing(game, pos));
        let mut site = Around { game, pos, back };
        let changes = rig::tick(&mut cpu, &mut site);
        for (bank, backplane) in changes.banks {
            let at = site.bank_pos(bank);
            site.game.native_with_mod_block_entity(at, |e| {
                let before = view(e);
                let mut after = before.clone();
                after.extend(backplane.to_nbt_map());
                put(e, &before, &after);
            });
        }
        for (at, device) in changes.devices {
            site.game.native_with_mod_block_entity(at, |e| {
                let before = view(e);
                let mut after = before.clone();
                device.save(&mut after);
                put(e, &before, &after);
            });
        }
        if std::mem::take(&mut cpu.on_fire) {
            let above = offset(pos, Direction::Up);
            if super::world::is_air(&game.native_block(above)) {
                super::world::set(game, above, "minecraft:fire");
            }
        }
        let mut after = before.clone();
        cpu.save(&mut after);
        put(entity, &before, &after);
    }
    let data = rp2::control::panel::cpu_data(&cpu);
    if entity.data != data {
        entity.data = data;
    }
}

/// The terminal, the drive and the expander: their own tick, then what their screen shows.
pub fn device(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = view(entity);
    let Some(mut device) = Device::load(&entity.id, &before) else {
        return;
    };
    match &mut device {
        Device::Display(d) => {
            d.tick();
        }
        Device::Disk(d) => {
            d.tick_self();
        }
        Device::Io(io) => {
            io.tick_step();
            let lines = bundled(game, pos);
            io.sample_inputs(|n| lines >> n & 1 != 0);
        }
        Device::Computer(_) | Device::Sortron(_) => {}
    }
    let mut after = before.clone();
    device.save(&mut after);
    put(entity, &before, &after);
    let bus_view = before.get("view").is_some_and(|v| v == "bus");
    let data = rp2::control::panel::device_data(&device, bus_view);
    if entity.data != data {
        entity.data = data;
    }
}

/// Whether `block` puts lines on the bundled cables beside it.
pub fn drives(block: &str) -> bool {
    matches!(
        block,
        "rustpower_2:io_expander" | "rustpower_2:bus_transceiver"
    )
}

/// What the expander or transceiver at `pos` puts on the 16 lines of the cable at its side `d`.
pub fn output(game: &mut Game, pos: [i32; 3], d: Direction) -> u16 {
    if game.native_block(pos) == "rustpower_2:bus_transceiver" {
        return super::gates::transceiver(game, pos, d);
    }
    let nbt = game.native_with_mod_block_entity(pos, |e| view(e));
    nbt.and_then(|n| n.get("wb")?.parse().ok()).unwrap_or(0)
}

/// What the 16 lines of the bundled cables beside `pos` carry: what other blocks put on them, and
/// the insulated wires that are on.
pub fn bundled(game: &mut Game, pos: [i32; 3]) -> u16 {
    bundled_at(game, pos, &Direction::ALL)
}

/// The same, for the cables at the sides `sides` alone.
pub fn bundled_at(game: &mut Game, pos: [i32; 3], sides: &[Direction]) -> u16 {
    let mut seen = HashSet::from([pos]);
    let mut reached = vec![(pos, Wire::Cable(None))];
    let mut next = 0;
    let mut lines = 0;
    while next < reached.len() {
        let (from, cable) = reached[next];
        next += 1;
        let around = if from == pos { sides } else { &Direction::ALL };
        for &d in around {
            let at = offset(from, d);
            let block = game.native_block(at);
            if drives(&block) && from != pos && at != pos {
                lines |= output(game, at, opposite(d));
            }
            match Wire::of(&block, || game.native_block_property(at, "color")) {
                Some(Wire::Insulated(color)) => {
                    let on = game.native_block_property(at, "powered");
                    lines |= u16::from(on.as_deref() == Some("true")) << color;
                }
                // Another colour's cable may still be reached through a plain one.
                Some(to @ Wire::Cable(_)) if cable.joins(to) && reached.len() < MAX_CABLES => {
                    if seen.insert(at) {
                        reached.push((at, to));
                    }
                }
                _ => {}
            }
        }
    }
    lines
}

/// A press on the computer's or a device's screen.
pub fn button(entity: &mut Entity, id: i32) {
    let before = view(entity);
    let Some(mut device) = Device::load(&entity.id, &before) else {
        return;
    };
    if rp2::control::panel::press(&mut device, id) {
        let mut after = before.clone();
        device.save(&mut after);
        put(entity, &before, &after);
    }
}

/// A click on a block with a screen, or on the drive. True when it was taken.
pub fn click(game: &mut Game, pos: [i32; 3], sneaking: bool) -> bool {
    let block = game.native_block(pos);
    if !block.starts_with("rustpower_2:") {
        return false;
    }
    let held = game.held().cloned();
    let item = held.as_ref().map(|s| s.item.to_string());
    let screwdriver = item
        .as_deref()
        .is_some_and(|i| i.starts_with("rustpower_2:") && i.ends_with("screwdriver"));
    if sneaking {
        // The bus id panel, as the original: sneak and use a screwdriver on the device.
        if !screwdriver || !Device::is(&block) || block == "rustpower_2:cpu" {
            return false;
        }
        game.native_with_mod_block_entity(pos, |e| {
            e.nbt.insert("view".into(), bridge::string("bus"));
        });
        return open(game, pos);
    }
    if block == "rustpower_2:disk_drive" {
        return drive(game, pos, held);
    }
    if matches!(
        block.as_str(),
        "rustpower_2:sortron" | "rustpower_2:transposer"
    ) {
        // Neither has a screen; an empty hand must not open their template's.
        return held.is_none();
    }
    let tool = screwdriver || item.as_deref() == Some("rustpower_2:voltmeter");
    if tool || block == "rustpower_2:io_expander" {
        return false;
    }
    if Device::is(&block) {
        game.native_with_mod_block_entity(pos, |e| {
            if e.nbt.get(&"view".into()).is_some() {
                e.nbt.remove(&"view".into());
            }
        });
    }
    open(game, pos)
}

/// Opens the block's menu as a use of it does. False for a block without one.
fn open(game: &mut Game, pos: [i32; 3]) -> bool {
    let state = game.world.block(pos[0], pos[1], pos[2]).0;
    let container = game.world.block_entities.mod_container(state);
    if container.is_none_or(|c| c.menu.is_none()) {
        return false;
    }
    game.open_menu(pos);
    game.container == Some((pos[0], pos[1], pos[2]))
}

/// A disk goes into an empty drive; any other click takes the disk out, unless the drive runs.
fn drive(game: &mut Game, pos: [i32; 3], held: Option<Stack>) -> bool {
    let disk = held.filter(|s| FloppyDisk::from_item_id(&s.item).is_some());
    let has_disk = |e: &Entity| e.items.get(DISK).is_some_and(Option::is_some);
    let full = game.native_with_mod_block_entity(pos, |e| has_disk(e));
    match (full, disk) {
        (Some(false), Some(mut disk)) => {
            disk.count = 1;
            let put_in = game.native_with_mod_block_entity(pos, |e| {
                if e.items.is_empty() {
                    e.items.resize(9, None);
                }
                e.items[DISK] = Some(disk);
            });
            if put_in.is_some() {
                game.consume_held();
            }
            put_in.is_some()
        }
        (Some(true), _) => {
            let out = game.native_with_mod_block_entity(pos, |e| {
                let busy = view(e).get("act").is_some_and(|v| v == "1");
                if busy { None } else { e.items[DISK].take() }
            });
            let Some(Some(out)) = out else {
                return false;
            };
            let front = offset(pos, facing(game, pos));
            game.pop_resource(front, out);
            true
        }
        _ => false,
    }
}
