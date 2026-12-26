//! The teleporter, its frequency transmitter, the tesla coil and the magnetizer
//! (`TileEntityTeleporter`, `ItemFrequencyTransmitter`, `TileEntityTesla`, `TileEntityMagnetizer`).

use super::{neighbours, Body, BodyKind, World};
use crate::energy::{Buffer, Injected};
use serde::{Deserialize, Serialize};

/// The iron fence of the magnetizer (`Ic2Items.ironFence`).
const IRON_FENCE: &str = "inrustrialcraft_2:iron_fence";
/// The fence state the magnetizer raises to.
const MAGNETIZED: i32 = 15;

/// `TileEntityTeleporter`: the place it sends bodies to. It has no buffer; the storage beside it pays.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Teleporter {
    pub target_set: bool,
    pub target: [i32; 3],
    /// Blue particles while it works.
    pub active: bool,
}

impl Teleporter {
    /// `setTarget`.
    pub fn set_target(&mut self, at: [i32; 3]) {
        self.target_set = true;
        self.target = at;
    }

    /// `TileEntityTeleporter.tick`: with redstone power and a target, sends the closest body in the
    /// box x-1..x+2, y..y+3, z-1..z+2 that is not riding anything. A target that is no longer a
    /// teleporter clears the link. Returns whether a body was sent.
    pub fn tick(&mut self, world: &mut dyn World, pos: [i32; 3]) -> bool {
        self.active = false;
        if !world.powered(pos) || !self.target_set {
            return false;
        }
        if world.teleporter(self.target).is_none() {
            self.target_set = false;
            return false;
        }
        self.active = true;
        let [x, y, z] = pos.map(f64::from);
        let bodies = world.bodies_in([x - 1.0, y, z - 1.0], [x + 2.0, y + 3.0, z + 2.0]);
        // Closest to the block's centre column one block up (`m + 1`), as the Java measures it.
        let centre = [x, y + 1.0, z];
        let closest = bodies
            .into_iter()
            .filter(|body| !body.has_rider)
            .min_by(|a, b| distance2(a.pos, centre).total_cmp(&distance2(b.pos, centre)));
        match closest {
            Some(user) => self.teleport(world, pos, &user),
            None => false,
        }
    }

    /// `teleport(user)`: moves the body to the target when the storage beside the teleporter holds
    /// the cost. Returns whether it moved.
    pub fn teleport(&self, world: &mut dyn World, pos: [i32; 3], user: &Body) -> bool {
        let [tx, ty, tz] = self.target;
        let [x, y, z] = pos;
        let distance =
            (f64::from(x - tx).powi(2) + f64::from(y - ty).powi(2) + f64::from(z - tz).powi(2))
                .sqrt();
        let weight = weight_of(&user.kind);
        if weight == 0 {
            return false;
        }
        // `(int)(weight * (distance + 10) ^ 0.7 * 5)`.
        let cost = (f64::from(weight) * (distance + 10.0).powf(0.7) * 5.0) as i32;
        if cost > available(&*world, pos) {
            return false;
        }
        consume(world, pos, cost);
        world.move_body(
            user.id,
            [
                f64::from(tx) + 0.5,
                f64::from(ty) + 1.5 + user.height_offset,
                f64::from(tz) + 0.5,
            ],
        );
        true
    }
}

fn distance2(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
}

/// `getWeightOf`: a player is 1000 plus its inventory and worn stacks; an item entity is 100 times
/// its fill; any other living body is its class weight plus its held and worn stacks. The rider
/// chain of the Java (a body's vehicles) is the glue's.
pub fn weight_of(kind: &BodyKind) -> i32 {
    let fills = |fills: &[f64]| fills.iter().map(|fill| (100.0 * fill) as i32).sum::<i32>();
    match kind {
        BodyKind::Player { stack_fills } => 1000 + fills(stack_fills),
        BodyKind::Item { fill } => (100.0 * fill) as i32,
        BodyKind::Living {
            class_weight,
            stack_fills,
        } => class_weight + fills(stack_fills),
    }
}

/// The storage beside a teleporter that gives it energy, with what each holds, in the Java's side
/// order (`getAvailableEnergy`).
fn sources(world: &dyn World, pos: [i32; 3]) -> Vec<([i32; 3], i32)> {
    neighbours(pos)
        .into_iter()
        .filter_map(|side| {
            world
                .energy_source(side, pos)
                .filter(|&stored| stored > 0)
                .map(|stored| (side, stored))
        })
        .collect()
}

/// `getAvailableEnergy`: everything the storage beside the teleporter holds.
fn available(world: &dyn World, pos: [i32; 3]) -> i32 {
    sources(world, pos).iter().map(|&(_, stored)| stored).sum()
}

/// `consumeEnergy`: the cost is drained from the storage beside the teleporter, each giving an
/// even share of what is still owed (the last ones give what is left).
fn consume(world: &mut dyn World, pos: [i32; 3], cost: i32) {
    let found = sources(&*world, pos);
    let mut left = cost;
    let mut count = found.len() as i32;
    for (side, stored) in found {
        if left <= 0 || count == 0 {
            break;
        }
        let share = ((left + count - 1) / count).min(stored);
        world.drain_source(side, pos, share);
        left -= share;
        count -= 1;
    }
}

/// The link a frequency transmitter keeps in its item data (`targetSet`, `targetX/Y/Z`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Transmitter {
    pub target_set: bool,
    pub target: [i32; 3],
}

impl Transmitter {
    /// `onItemUseFirst` on a teleporter: links the transmitter to it, or joins the teleporter to the
    /// linked one. Returns the message for the player; the use costs the item one durability.
    pub fn use_on(
        &mut self,
        world: &mut dyn World,
        at: [i32; 3],
        player: u64,
    ) -> Option<&'static str> {
        let mut here = world.teleporter(at)?;
        if self.target_set && world.teleporter(self.target).is_none() {
            self.target_set = false;
        }
        let message = if !self.target_set {
            self.target_set = true;
            self.target = at;
            "Frequency Transmitter linked to Teleporter."
        } else if at == self.target {
            "Can't link Teleporter to itself."
        } else if here.target_set && here.target == self.target {
            "Teleportation link unchanged."
        } else {
            here.set_target(self.target);
            world.set_teleporter(at, here);
            // The far end takes the link back when it has none of its own.
            if let Some(mut far) = world.teleporter(self.target) {
                if !far.target_set {
                    far.set_target(at);
                    world.set_teleporter(self.target, far);
                }
            }
            "Teleportation link established."
        };
        world.chat(player, message);
        Some(message)
    }

    /// Use in the air: breaks the link (`onItemRightClick`). None when there was none.
    pub fn unlink(&mut self, world: &mut dyn World, player: u64) -> Option<&'static str> {
        if !self.target_set {
            return None;
        }
        self.target_set = false;
        let message = "Frequency Transmitter unlinked";
        world.chat(player, message);
        Some(message)
    }
}

/// `injectEnergy` of the machines that take a packet: a packet above the input explodes the machine
/// (`Injected::Explodes`); otherwise the buffer takes what fits, up to `capacity + input - 1`.
pub fn inject(energy: &mut i32, capacity: i32, max_in: i32, packet: i32) -> Injected {
    let mut buffer = Buffer {
        energy: *energy,
        capacity,
        max_in,
        over: max_in - 1,
    };
    let result = buffer.inject(packet);
    *energy = buffer.energy;
    result
}

/// Tesla coil (`TileEntityTesla`): holds 10000 EU, takes 128 a packet, and while powered shocks the
/// living around it.
pub const TESLA_CAPACITY: i32 = 10_000;
pub const TESLA_MAX_INPUT: i32 = 128;
/// `getCost`: the energy one point of shock damage costs.
const SHOCK_COST: i32 = 400;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Tesla {
    pub ticker: i32,
}

impl Tesla {
    /// `TileEntityTesla.tick`: while powered and holding 400 EU, damage is `energy / 400`, and each
    /// tick costs 1 EU; on every tick whose count is a multiple of 32 it shocks, and a hit empties it.
    /// Returns whether it hit anything.
    pub fn tick(&mut self, world: &mut dyn World, pos: [i32; 3], energy: &mut i32) -> bool {
        if !world.powered(pos) || *energy < SHOCK_COST {
            return false;
        }
        let damage = *energy / SHOCK_COST;
        *energy -= 1;
        let count = self.ticker;
        self.ticker += 1;
        if count % 32 == 0 && shock(world, pos, damage) {
            *energy = 0;
            return true;
        }
        false
    }

    /// Whether the coil is working (powered with its cost in the buffer), for the active state.
    pub fn is_working(world: &dyn World, pos: [i32; 3], energy: i32) -> bool {
        world.powered(pos) && energy >= SHOCK_COST
    }
}

/// `shock`: hurts every living body in the cube four blocks out from the coil, except those in
/// complete hazmat. Item entities are not living.
fn shock(world: &mut dyn World, pos: [i32; 3], damage: i32) -> bool {
    let [x, y, z] = pos.map(f64::from);
    let bodies = world.bodies_in([x - 4.0, y - 4.0, z - 4.0], [x + 5.0, y + 5.0, z + 5.0]);
    let mut hit = false;
    for body in bodies {
        if matches!(body.kind, BodyKind::Item { .. }) || body.hazmat {
            continue;
        }
        hit = true;
        world.damage(body.id, damage);
    }
    hit
}

/// Magnetizer (`TileEntityMagnetizer`): holds 100 EU, takes 32 a packet, and magnetizes the iron
/// fences in its column, up to 20 blocks each way.
pub const MAGNET_CAPACITY: i32 = 100;
pub const MAGNET_MAX_INPUT: i32 = 32;
/// The tick count a magnetizer waits once nothing changed.
const IDLE_TICKS: i32 = 10;
const MAGNET_REACH: i32 = 20;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Magnetizer {
    pub ticker: i32,
}

impl Magnetizer {
    /// `TileEntityMagnetizer.tick`: the ticker counts down; when it was due, each fence in the column
    /// (down to y 0, as written, then up) is raised to state 15 with the energy it costs. When no
    /// fence changed, the next check waits 10 ticks.
    pub fn tick(&mut self, world: &mut dyn World, pos: [i32; 3], energy: &mut i32) {
        let due = self.ticker <= 0;
        self.ticker -= 1;
        if !due {
            return;
        }
        let mut change = false;
        let [x, y0, z] = pos;
        let mut y = y0 - 1;
        while y > 0
            && y >= y0 - MAGNET_REACH
            && *energy > 0
            && world.block_id([x, y, z]) == IRON_FENCE
        {
            change |= magnetize(world, [x, y, z], energy);
            y -= 1;
        }
        let mut y = y0 + 1;
        while y < world.max_y()
            && y <= y0 + MAGNET_REACH
            && *energy > 0
            && world.block_id([x, y, z]) == IRON_FENCE
        {
            change |= magnetize(world, [x, y, z], energy);
            y += 1;
        }
        if !change {
            self.ticker = IDLE_TICKS;
        }
    }
}

/// One fence of the magnetizer's column: `need = 15 - meta`. When the energy is short it is set to
/// `need` first (as the Java does), then `need` is taken off.
fn magnetize(world: &mut dyn World, at: [i32; 3], energy: &mut i32) -> bool {
    let state = world.state(at);
    let need = MAGNETIZED - state;
    if need <= 0 {
        return false;
    }
    if need > *energy {
        *energy = need;
    }
    world.set_block(at, IRON_FENCE, state + need);
    *energy -= need;
    true
}
