//! The miner and the pump (`TileEntityMiner`, `TileEntityPump`): the column of pipe and the liquids.

use super::{neighbours, Fluid, Liquid, World};
use crate::energy::electric_item;
use crate::Stack;
use serde::{Deserialize, Serialize};

const AIR: &str = "minecraft:air";
const PIPE: &str = "inrustrialcraft_2:mining_pipe";
const PIPE_TIP: &str = "inrustrialcraft_2:mining_pipe_tip";
const MINER: &str = "inrustrialcraft_2:miner";
/// `amq.ax` is the chest: the miner never mines it.
const UNMINEABLE: &str = "minecraft:chest";
/// What an unloaded chunk reads as: the miner waits there instead of getting stuck.
const UNLOADED: &str = "minecraft:void_air";
const MINING_DRILL: &str = "inrustrialcraft_2:mining_drill";
const DIAMOND_DRILL: &str = "inrustrialcraft_2:diamond_drill";
const OD_SCANNER: &str = "inrustrialcraft_2:od_scanner";
const OV_SCANNER: &str = "inrustrialcraft_2:ov_scanner";
const EMPTY_CELL: &str = "inrustrialcraft_2:empty_cell";
const WATER_CELL: &str = "inrustrialcraft_2:water_cell";
const LAVA_CELL: &str = "inrustrialcraft_2:lava_cell";
const BUCKET: &str = "minecraft:bucket";
const WATER_BUCKET: &str = "minecraft:water_bucket";
const LAVA_BUCKET: &str = "minecraft:lava_bucket";
const SINGLE_USE_BATTERY: &str = "inrustrialcraft_2:single_use_battery";

/// `TileEntityElecMachine(4, 0, 1000, 32, tier)`: the miner's tier is 1 with the Lapotron
/// config off (`enableMinerLapotron`, assumed off).
pub const MINER_CAPACITY: i32 = 1000;
pub const MINER_MAX_INPUT: i32 = 32;
pub const MINER_TIER: i32 = 1;
/// `TileEntityElecMachine(2, 1, 200, 32)`: the pump has no tier (the 4-argument constructor).
pub const PUMP_CAPACITY: i32 = 200;
pub const PUMP_MAX_INPUT: i32 = 32;
pub const PUMP_TIER: i32 = 0;

/// Charge tiers the miner feeds its scanner and drill at (`ElectricItem.charge(..., 2 / 1, ...)`).
const SCANNER_TIER: i32 = 2;
const DRILL_TIER: i32 = 1;
/// `ElectricItem.use` per block: 50 for the mining drill, 80 for the diamond drill.
const DRILL_EU: i32 = 50;
const DIAMOND_EU: i32 = 80;
/// `ElectricItem.use` costs of the scanner layers: OD 50 (layer 2), OV 250 (layer 4).
const OD_EU: i32 = 50;
const OV_EU: i32 = 250;
/// EU per operating tick, and the extra per mining tick of a diamond drill.
const TICK_EU: i32 = 1;
const DIAMOND_TICK_EU: i32 = 14;
/// Mining ticks a block takes, and the extra a diamond drill adds per tick.
const MINE_TICKS: i32 = 200;
const DIAMOND_TICKS: i32 = 3;
/// EU per block of lowering (`2 * (miner y - target y)`), per placed pipe, and per pulled pipe tick.
const LOWER_EU: i32 = 2;
const PIPE_EU: i32 = 10;
const PULL_EU: i32 = 2;
/// Idle ticks between pulled pipes.
const PULL_EVERY: i32 = 20;
/// `isOperating`: more than this much energy.
const OPERATE_ABOVE: i32 = 100;
/// `isPumpReady`: the pump charge it takes to pump.
const READY_AT: i32 = 200;
/// `provideEnergy` of a single-use battery.
const SINGLE_USE_EU: i32 = 1000;
/// `deliverLavaToGeo`: the lava offered, and the amount that must be taken.
const GEO_LAVA: i32 = 3000;
const GEO_TAKEN: i32 = 20;

/// A chargeable item in a slot, and the charge it holds. The glue keeps the charge with the stack.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Charged {
    pub stack: Stack,
    pub charge: i32,
}

/// The miner (`TileEntityMiner`): digs a column of pipe down to the world's lowest place, or mines
/// the valuables a scanner finds beside the column.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Miner {
    /// `miningTicker`: counts up while mining; below zero when stuck.
    pub mining_ticker: i32,
    /// `targetX/Y/Z`; none is the Java's `targetY < 0`.
    pub target: Option<[i32; 3]>,
    /// `stuckOn`: the name of the block that stopped the miner.
    pub stuck_on: Option<String>,
    pub active: bool,
    /// Slot 0: the discharge slot (`SlotDischarge`).
    pub discharge: Option<Charged>,
    /// Slot 1: an OD or OV scanner.
    pub scanner: Option<Charged>,
    /// Slot 2: mining pipes (or a block item to place when pulling).
    pub pipes: Option<Stack>,
    /// Slot 3: a mining drill or a diamond drill.
    pub drill: Option<Charged>,
}

impl Miner {
    /// `isOperating`: more than 100 EU and `canOperate`.
    fn is_operating(&self, energy: i32) -> bool {
        energy > OPERATE_ABOVE && self.can_operate()
    }

    /// `canOperate`: a pipe and a drill in their slots, and not stuck.
    fn can_operate(&self) -> bool {
        let pipe = self.pipes.as_ref().is_some_and(|p| p.item_id == PIPE);
        let drill = self
            .drill
            .as_ref()
            .is_some_and(|d| d.stack.item_id == MINING_DRILL || d.stack.item_id == DIAMOND_DRILL);
        pipe && drill && !self.is_stuck()
    }

    /// `isStuck`: the ticker is below zero.
    fn is_stuck(&self) -> bool {
        self.mining_ticker < 0
    }

    fn drill_is(&self, id: &str) -> bool {
        self.drill.as_ref().is_some_and(|d| d.stack.item_id == id)
    }

    /// `getPipeTip`: the lowest pipe under the miner, or the miner's own height when there is none.
    fn pipe_tip(world: &dyn World, pos: [i32; 3]) -> i32 {
        let mut y = pos[1];
        while matches!(
            world.block_id([pos[0], y - 1, pos[2]]).as_str(),
            PIPE | PIPE_TIP
        ) {
            y -= 1;
        }
        y
    }

    /// `isAnyPumpConnected`: a pump touches the miner.
    fn pump_connected(world: &dyn World, pos: [i32; 3]) -> bool {
        neighbours(pos).into_iter().any(|p| world.pump(p).is_some())
    }

    /// `isPumpConnected`: a pump that can harvest touches the miner.
    fn pump_ready(world: &dyn World, pos: [i32; 3]) -> bool {
        neighbours(pos)
            .into_iter()
            .any(|p| world.pump(p).is_some_and(|pump| pump.can_harvest(world, p)))
    }

    /// `canPass`: air, liquids, the miner and the pipes.
    fn can_pass(world: &dyn World, at: [i32; 3]) -> bool {
        let id = world.block_id(at);
        id == AIR || world.liquid(at).is_some() || id == MINER || id == PIPE || id == PIPE_TIP
    }

    /// `canReachTarget(x, y, z, true)`: walks from the target toward the column and checks that
    /// each block on the way (after the target) can be passed.
    fn can_reach(world: &dyn World, pos: [i32; 3], mut at: [i32; 3]) -> bool {
        let mut ignore = true;
        loop {
            if at[0] == pos[0] && at[2] == pos[2] {
                return true;
            }
            if !ignore && !Self::can_pass(world, at) {
                return false;
            }
            ignore = false;
            let (dx, dz) = (at[0] - pos[0], at[2] - pos[2]);
            if dx.abs() > dz.abs() {
                at[0] -= dx.signum();
            } else if dz > 0 {
                at[2] -= 1;
            } else {
                at[2] += 1;
            }
        }
    }

    /// `canMine`: air is free; a liquid is taken by a pump that can harvest beside the miner;
    /// otherwise the block must be unbreakable-free and the drill must harvest it.
    fn can_mine(&self, world: &dyn World, pos: [i32; 3], at: [i32; 3]) -> bool {
        let id = world.block_id(at);
        if id == AIR {
            return true;
        }
        if id == PIPE || id == PIPE_TIP || id == UNMINEABLE {
            return false;
        }
        if world.liquid(at).is_some() && Self::pump_ready(world, pos) {
            return true;
        }
        if world.hardness(at) < 0.0 {
            return false;
        }
        match &self.drill {
            Some(drill) => world.can_drill(at, &drill.stack.item_id),
            None => false,
        }
    }

    /// `aquireTarget`: with a scanner layer in reach at the tip, a valuable, or a pumped lava
    /// source, in the square of the layer; otherwise the block under the pipe. Below the world's
    /// lowest place there is no target.
    fn aquire_target(&mut self, world: &mut dyn World, pos: [i32; 3]) {
        let tip = Self::pipe_tip(&*world, pos);
        if tip < pos[1] {
            let layer = scan_layer(&mut self.scanner);
            if layer > 0 {
                let pumped = Self::pump_connected(&*world, pos);
                for x in pos[0] - layer..=pos[0] + layer {
                    for z in pos[2] - layer..=pos[2] + layer {
                        let at = [x, tip, z];
                        let lava = matches!(
                            world.liquid(at),
                            Some(Fluid {
                                kind: Liquid::Lava,
                                source: true
                            })
                        );
                        let valuable = world.is_valuable(at) && self.can_mine(&*world, pos, at);
                        if valuable || (pumped && lava) {
                            self.target = Some(at);
                            return;
                        }
                    }
                }
            }
        }
        let below = [pos[0], tip - 1, pos[2]];
        self.target = (below[1] >= world.min_y()).then_some(below);
    }

    /// `mine`: no target, look for one; a target out of reach moves one block toward the column;
    /// a minable one is mined; anything else sticks the miner.
    fn mine(&mut self, world: &mut dyn World, pos: [i32; 3], energy: &mut i32) {
        let Some(mut at) = self.target else {
            self.aquire_target(world, pos);
            return;
        };
        if !Self::can_reach(&*world, pos, at) {
            let (dx, dz) = (at[0] - pos[0], at[2] - pos[2]);
            if dx.abs() > dz.abs() {
                at[0] -= dx.signum();
            } else if dz > 0 {
                at[2] -= 1;
            } else {
                at[2] += 1;
            }
            self.target = Some(at);
            return;
        }
        if self.can_mine(&*world, pos, at) {
            self.stuck_on = None;
            self.mining_ticker += 1;
            *energy -= TICK_EU;
            if self.drill_is(DIAMOND_DRILL) {
                self.mining_ticker += DIAMOND_TICKS;
                *energy -= DIAMOND_TICK_EU;
            }
            if self.mining_ticker >= MINE_TICKS {
                self.mining_ticker = 0;
                self.mine_block(world, pos, energy, at);
            }
        } else {
            let liquid_and_pump = world.liquid(at).is_some() && Self::pump_connected(&*world, pos);
            if world.block_id(at) == UNLOADED {
                return;
            }
            if !liquid_and_pump {
                self.mining_ticker = -1;
                self.stuck_on = Some(world.block_id(at).to_string());
            }
        }
    }

    /// `mineBlock`: charges the drill, takes the block (drops, or a liquid to a pump), costs
    /// `2 * lowering` EU, and at the head of the column puts a pipe where the block was and
    /// moves the tip (`updateMineTip`).
    fn mine_block(&mut self, world: &mut dyn World, pos: [i32; 3], energy: &mut i32, at: [i32; 3]) {
        let eu = if self.drill_is(DIAMOND_DRILL) {
            DIAMOND_EU
        } else {
            DRILL_EU
        };
        if self.drill_is(MINING_DRILL) || self.drill_is(DIAMOND_DRILL) {
            use_charge(self.drill.as_mut(), eu);
        }
        let mined = match world.liquid(at) {
            Some(fluid) => fluid.source,
            None => world.block_id(at) != AIR,
        };
        if mined {
            match world.liquid(at) {
                Some(fluid) => use_pump(world, pos, fluid.kind),
                None => {
                    let fortune = self.drill.as_ref().map_or(0, |d| world.fortune(&d.stack));
                    let drops = world.drops(at, fortune);
                    world.drop_items(pos, drops);
                }
            }
            world.set_block(at, AIR, 0);
            *energy -= LOWER_EU * (pos[1] - at[1]);
        }
        if at[0] == pos[0] && at[2] == pos[2] {
            world.set_block(at, PIPE, 0);
            *energy -= PIPE_EU;
        }
        self.update_mine_tip(world, pos, at[1]);
        self.target = None;
    }

    /// `updateMineTip(low)`: the pipes between the miner and `low` are filled from slot 2, and the
    /// block at `low` becomes the tip.
    fn update_mine_tip(&mut self, world: &mut dyn World, pos: [i32; 3], low: i32) {
        if low == pos[1] {
            return;
        }
        for y in (low + 1..pos[1]).rev() {
            let at = [pos[0], y, pos[2]];
            if world.block_id(at) != PIPE && self.pipes.is_some() {
                world.set_block(at, PIPE, 0);
                take_one(&mut self.pipes);
            }
        }
        world.set_block([pos[0], low, pos[2]], PIPE_TIP, 0);
    }

    /// `canWithdraw`: a pipe or tip lies right under the miner.
    fn can_withdraw(world: &dyn World, pos: [i32; 3]) -> bool {
        matches!(
            world.block_id([pos[0], pos[1] - 1, pos[2]]).as_str(),
            PIPE | PIPE_TIP
        )
    }

    /// `withdrawPipe`: the tip is taken out (its drops go out), a block item from slot 2 is placed
    /// at its place if there is one, and the tip moves up.
    fn withdraw_pipe(&mut self, world: &mut dyn World, pos: [i32; 3]) -> bool {
        let y = Self::pipe_tip(&*world, pos);
        let at = [pos[0], y, pos[2]];
        if world.block_id(at) != AIR {
            let drops = world.drops(at, 0);
            world.drop_items(pos, drops);
            world.set_block(at, AIR, 0);
        }
        let placed = self
            .pipes
            .as_ref()
            .filter(|s| s.item_id != PIPE)
            .and_then(|s| world.placeable_block(&s.item_id).map(|id| (id, s.damage)));
        let done = match placed {
            Some((id, damage)) => {
                world.set_block(at, &id, i32::from(damage));
                take_one(&mut self.pipes);
                true
            }
            None => false,
        };
        self.update_mine_tip(world, pos, y + 1);
        done
    }

    /// `TileEntityMiner.tick`: runs the drill and the scanner charge, mines or pulls pipe, and
    /// reports whether the miner is operating.
    pub fn tick(&mut self, world: &mut dyn World, pos: [i32; 3], energy: &mut i32) -> bool {
        let was = self.is_operating(*energy);
        if was {
            *energy -= TICK_EU;
            feed(self.scanner.as_mut(), energy, SCANNER_TIER);
            feed(self.drill.as_mut(), energy, DRILL_TIER);
        }
        if *energy <= MINER_CAPACITY {
            provide(&mut self.discharge, energy, MINER_CAPACITY, MINER_TIER);
        }
        if was {
            self.mine(world, pos, energy);
        } else if self.drill.is_none() {
            if *energy >= PULL_EU && Self::can_withdraw(&*world, pos) {
                self.target = None;
                self.mining_ticker += 1;
                *energy -= PULL_EU;
                if self.mining_ticker >= PULL_EVERY {
                    self.mining_ticker = 0;
                    self.withdraw_pipe(world, pos);
                }
            } else if self.is_stuck() {
                self.mining_ticker = 0;
            }
        }
        self.active = self.is_operating(*energy);
        self.active
    }
}

/// `startLayerScan`: an OD scanner takes 50 charge for layer 2, an OV one 250 for layer 4; no
/// charge, no scan.
fn scan_layer(scanner: &mut Option<Charged>) -> i32 {
    let Some(item) = scanner.as_mut() else {
        return 0;
    };
    let is_od = item.stack.item_id == OD_SCANNER;
    let is_ov = item.stack.item_id == OV_SCANNER;
    let (cost, layer) = if is_od {
        (OD_EU, 2)
    } else if is_ov {
        (OV_EU, 4)
    } else {
        return 0;
    };
    if item.charge >= cost {
        item.charge -= cost;
        layer
    } else {
        0
    }
}

/// `usePump`: the first pump beside the miner that can harvest takes the liquid.
fn use_pump(world: &mut dyn World, pos: [i32; 3], kind: Liquid) {
    for side in neighbours(pos) {
        let Some(mut pump) = world.pump(side) else {
            continue;
        };
        if pump.can_harvest(&*world, side) {
            pump.pump_this(world, side, kind);
            world.set_pump(side, pump);
            return;
        }
    }
}

/// The pump (`TileEntityPump`): charges up, then takes the source liquid below it into a cell or
/// bucket, or into a bucket in a chest beside it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Pump {
    /// `pumpCharge`: counts up to `READY_AT`.
    pub charge: i32,
    pub active: bool,
    /// Slot 0: an empty cell or bucket (`ContainerPump`).
    pub cell: Option<Stack>,
    /// Slot 1: the discharge slot.
    pub discharge: Option<Charged>,
}

impl Pump {
    /// `TileEntityPump.tick`: charges up while it has energy, takes energy from its discharge slot,
    /// pumps when ready, and reports whether it is active (ready with energy).
    pub fn tick(&mut self, world: &mut dyn World, pos: [i32; 3], energy: &mut i32) -> bool {
        if *energy > 0 && !self.is_ready() {
            *energy -= TICK_EU;
            self.charge += 1;
        }
        if *energy <= PUMP_CAPACITY {
            provide(&mut self.discharge, energy, PUMP_CAPACITY, PUMP_TIER);
        }
        if self.is_ready() {
            self.pump(world, pos);
        }
        self.active = self.is_ready() && *energy > 0;
        self.active
    }

    pub fn is_ready(&self) -> bool {
        self.charge >= READY_AT
    }

    /// `canHarvest`: ready, and an empty cell or bucket in slot 0, or a bucket in a chest beside it.
    pub fn can_harvest(&self, world: &dyn World, pos: [i32; 3]) -> bool {
        if !self.is_ready() {
            return false;
        }
        let slot = self
            .cell
            .as_ref()
            .is_some_and(|c| c.item_id == EMPTY_CELL || c.item_id == BUCKET);
        slot || neighbours(pos)
            .into_iter()
            .any(|p| world.chest_has_bucket(p))
    }

    /// `pump`: with a source below, it is taken out of the world and `pumpThis` takes it. With no
    /// source below the Java's bucket fill finds nothing to fill (a dry block), so it is not ported.
    fn pump(&mut self, world: &mut dyn World, pos: [i32; 3]) {
        if !self.can_harvest(&*world, pos) {
            return;
        }
        let below = [pos[0], pos[1] - 1, pos[2]];
        let source = world.liquid(below).filter(|f| f.source);
        if let Some(fluid) = source {
            world.set_block(below, AIR, 0);
            self.pump_this(world, pos, fluid.kind);
        }
    }

    /// `pumpThis`: lava goes to geothermal generators first; then an empty bucket or cell in slot 0
    /// is filled and put out; else a bucket in a chest beside the pump is filled.
    pub fn pump_this(&mut self, world: &mut dyn World, pos: [i32; 3], kind: Liquid) -> bool {
        if kind == Liquid::Lava && deliver_lava_to_geo(world, pos) {
            self.charge = 0;
            return true;
        }
        let slot = self.cell.as_ref().map(|c| c.item_id.clone());
        let filled = match (slot.as_deref(), kind) {
            (Some(BUCKET), Liquid::Water) => Some(WATER_BUCKET),
            (Some(BUCKET), Liquid::Lava) => Some(LAVA_BUCKET),
            (Some(EMPTY_CELL), Liquid::Water) => Some(WATER_CELL),
            (Some(EMPTY_CELL), Liquid::Lava) => Some(LAVA_CELL),
            _ => None,
        };
        self.charge = 0;
        if let Some(item) = filled {
            take_one(&mut self.cell);
            world.drop_items(pos, vec![one(item)]);
            return true;
        }
        let bucket = if kind == Liquid::Water {
            WATER_BUCKET
        } else {
            LAVA_BUCKET
        };
        neighbours(pos)
            .into_iter()
            .any(|p| world.chest_fill_bucket(p, bucket))
    }
}

/// `deliverLavaToGeo`: 3000 lava is offered to the geothermal generators beside the pump in turn;
/// it counts when at least 20 is taken.
fn deliver_lava_to_geo(world: &mut dyn World, pos: [i32; 3]) -> bool {
    let mut lava = GEO_LAVA;
    for side in neighbours(pos) {
        if lava > 0 {
            if let Some(left) = world.geo_takes_lava(side, lava) {
                lava = left;
            }
        }
    }
    lava < GEO_LAVA - GEO_TAKEN
}

/// `ElectricItem.charge`: moves energy from the machine into the item, within the machine's tier.
fn feed(item: Option<&mut Charged>, energy: &mut i32, tier: i32) {
    let Some(item) = item else {
        return;
    };
    let Some(spec) = electric_item::spec(&item.stack.item_id) else {
        return;
    };
    let moved = electric_item::charge(spec, item.charge, *energy, tier, false);
    item.charge += moved;
    *energy -= moved;
}

/// `ElectricItem.use`: takes `amount` out of the item when it has it.
fn use_charge(item: Option<&mut Charged>, amount: i32) -> bool {
    match item {
        Some(item) if item.charge >= amount => {
            item.charge -= amount;
            true
        }
        _ => false,
    }
}

/// `provideEnergy`: an electric item gives what the machine has room for (if it can provide); a
/// single-use battery gives 1000 and is used up.
fn provide(slot: &mut Option<Charged>, energy: &mut i32, capacity: i32, tier: i32) {
    let Some(item) = slot.as_mut() else {
        return;
    };
    if let Some(spec) = electric_item::spec(&item.stack.item_id) {
        if !spec.provides {
            return;
        }
        let taken = electric_item::discharge(spec, item.charge, capacity - *energy, tier, false);
        item.charge -= taken;
        *energy += taken;
    } else if item.stack.item_id == SINGLE_USE_BATTERY {
        *energy += SINGLE_USE_EU;
        item.stack.count = item.stack.count.saturating_sub(1);
        if item.stack.count == 0 {
            *slot = None;
        }
    }
}

/// Empties one of a stack (a bucket, a cell, a pipe) out of its slot.
fn take_one(slot: &mut Option<Stack>) {
    if let Some(stack) = slot.as_mut() {
        stack.count = stack.count.saturating_sub(1);
        if stack.count == 0 {
            *slot = None;
        }
    }
}

fn one(item_id: &str) -> Stack {
    Stack {
        item_id: item_id.to_string(),
        count: 1,
        damage: 0,
        max_stack_size: 64,
        extra: None,
    }
}
