//! The reactor components (IC2 ItemReactor* classes): constructor numbers from a const table
//! and each component's rules. Each function names the Java method it follows.

use serde::{Deserialize, Serialize};

use super::{neighbours, Grid, Reactor};

/// Prefix of every IC2 item id.
const PREFIX: &str = "inrustrialcraft_2:";

/// Reactor items, plus the two uranium cells a reactor turns spent cells into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    UraniumSingle,
    UraniumDual,
    UraniumQuad,
    CoolantSimple,
    CoolantTriple,
    CoolantSix,
    PlatingBasic,
    PlatingHeat,
    PlatingExplosive,
    HeatSwitch,
    HeatSwitchCore,
    HeatSwitchSpread,
    HeatSwitchDiamond,
    Vent,
    VentCore,
    VentGold,
    VentDiamond,
    VentSpread,
    IsotopeCell,
    Heatpack,
    Reflector,
    ReflectorThick,
    Condensator,
    CondensatorLap,
    /// Not a component: a re-enriched cell, which a reactor holds without rules.
    ReEnriched,
    /// Not a component: a near-depleted cell, which a reactor holds without rules.
    NearDepleted,
}

/// The numbers a component is built with (IC2.java [694-747]); fields a kind does not use stay 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbers {
    /// Uranium: numberOfCells.
    pub cells: i32,
    /// Storing cells, switches and vents: heatStorage.
    pub heat_storage: i32,
    /// Durability (ItemGradual), or maxDmg of reflectors and condensators.
    pub max_damage: i32,
    /// Plating: maxHeatAdd.
    pub max_heat_add: i32,
    /// Plating: effectModifier.
    pub effect: f32,
    /// Heat switch: switchSide, the most moved to each neighbour per cycle.
    pub switch_side: i32,
    /// Heat switch: switchReactor, the most moved to the reactor per cycle.
    pub switch_reactor: i32,
    /// Vent: selfVent, the cooling of the vent itself per cycle.
    pub vent_self: i32,
    /// Vent: reactorVent, the most drained from the reactor per cycle.
    pub vent_reactor: i32,
    /// Vent spread: sideVent, the cooling of each neighbour per cycle.
    pub side_vent: i32,
    /// Heatpack: maxPer, the heat wanted per cell.
    pub max_per: i32,
    /// Heatpack: heatPer, the heat given per cell per cycle.
    pub heat_per: i32,
}

const NONE: Numbers = Numbers {
    cells: 0,
    heat_storage: 0,
    max_damage: 10000,
    max_heat_add: 0,
    effect: 0.0,
    switch_side: 0,
    switch_reactor: 0,
    vent_self: 0,
    vent_reactor: 0,
    side_vent: 0,
    max_per: 0,
    heat_per: 0,
};

/// Every reactor item: kind, id without the prefix, and constructor numbers.
const TABLE: [(Kind, &str, Numbers); 26] = [
    (
        Kind::UraniumSingle,
        "uranium_cell",
        Numbers { cells: 1, ..NONE },
    ),
    (
        Kind::UraniumDual,
        "dual_uranium_cell",
        Numbers { cells: 2, ..NONE },
    ),
    (
        Kind::UraniumQuad,
        "quad_uranium_cell",
        Numbers { cells: 4, ..NONE },
    ),
    (
        Kind::CoolantSimple,
        "10k_coolant_cell",
        Numbers {
            heat_storage: 10000,
            ..NONE
        },
    ),
    (
        Kind::CoolantTriple,
        "30k_coolant_cell",
        Numbers {
            heat_storage: 30000,
            ..NONE
        },
    ),
    (
        Kind::CoolantSix,
        "60k_coolant_cell",
        Numbers {
            heat_storage: 60000,
            ..NONE
        },
    ),
    (
        Kind::PlatingBasic,
        "reactor_plating",
        Numbers {
            max_heat_add: 1000,
            effect: 0.95,
            ..NONE
        },
    ),
    (
        Kind::PlatingHeat,
        "heat_capacity_reactor_plating",
        Numbers {
            max_heat_add: 2000,
            effect: 0.99,
            ..NONE
        },
    ),
    (
        Kind::PlatingExplosive,
        "containment_reactor_plating",
        Numbers {
            max_heat_add: 500,
            effect: 0.9,
            ..NONE
        },
    ),
    (
        Kind::HeatSwitch,
        "heat_exchanger",
        Numbers {
            heat_storage: 2500,
            switch_side: 12,
            switch_reactor: 4,
            ..NONE
        },
    ),
    (
        Kind::HeatSwitchCore,
        "reactor_heat_exchanger",
        Numbers {
            heat_storage: 5000,
            switch_reactor: 72,
            ..NONE
        },
    ),
    (
        Kind::HeatSwitchSpread,
        "component_heat_exchanger",
        Numbers {
            heat_storage: 5000,
            switch_side: 36,
            ..NONE
        },
    ),
    (
        Kind::HeatSwitchDiamond,
        "advanced_heat_exchanger",
        Numbers {
            heat_storage: 10000,
            switch_side: 24,
            switch_reactor: 8,
            ..NONE
        },
    ),
    (
        Kind::Vent,
        "heat_vent",
        Numbers {
            heat_storage: 1000,
            vent_self: 6,
            ..NONE
        },
    ),
    (
        Kind::VentCore,
        "reactor_heat_vent",
        Numbers {
            heat_storage: 1000,
            vent_self: 5,
            vent_reactor: 5,
            ..NONE
        },
    ),
    (
        Kind::VentGold,
        "overclocked_heat_vent",
        Numbers {
            heat_storage: 1000,
            vent_self: 20,
            vent_reactor: 36,
            ..NONE
        },
    ),
    (
        Kind::VentDiamond,
        "advanced_heat_vent",
        Numbers {
            heat_storage: 1000,
            vent_self: 12,
            ..NONE
        },
    ),
    (
        Kind::VentSpread,
        "component_heat_vent",
        Numbers {
            side_vent: 4,
            ..NONE
        },
    ),
    (Kind::IsotopeCell, "depleted_isotope_cell", NONE),
    (
        Kind::Heatpack,
        "heating_cell",
        Numbers {
            max_per: 1000,
            heat_per: 1,
            ..NONE
        },
    ),
    (
        Kind::Reflector,
        "neutron_reflector",
        Numbers {
            max_damage: 10000,
            ..NONE
        },
    ),
    (
        Kind::ReflectorThick,
        "thick_neutron_reflector",
        Numbers {
            max_damage: 40000,
            ..NONE
        },
    ),
    (
        Kind::Condensator,
        "rsh_condensator",
        Numbers {
            max_damage: 20000,
            ..NONE
        },
    ),
    (
        Kind::CondensatorLap,
        "lzh_condensator",
        Numbers {
            max_damage: 100000,
            ..NONE
        },
    ),
    (Kind::ReEnriched, "re_enriched_uranium_cell", NONE),
    (Kind::NearDepleted, "near_depleted_uranium_cell", NONE),
];

impl Kind {
    /// ItemReactor*.from_id: the component for a full item id, if the id is one.
    pub fn all() -> impl Iterator<Item = Kind> {
        TABLE.iter().map(|row| row.0)
    }

    pub fn from_id(id: &str) -> Option<Kind> {
        let short = id.strip_prefix(PREFIX)?;
        TABLE.iter().find(|row| row.1 == short).map(|row| row.0)
    }

    /// The item id without the mod prefix.
    pub fn id(self) -> &'static str {
        TABLE
            .iter()
            .find(|row| row.0 == self)
            .map_or("", |row| row.1)
    }

    /// The constructor numbers of this kind.
    pub fn numbers(self) -> Numbers {
        TABLE
            .iter()
            .find(|row| row.0 == self)
            .map_or(NONE, |row| row.2)
    }

    /// False for the two uranium cells, which are items and not IReactorComponents.
    pub fn is_component(self) -> bool {
        !matches!(self, Kind::ReEnriched | Kind::NearDepleted)
    }
}

/// One stack in a grid cell. `damage` is the used durability, or the stored heat for storing
/// cells (the NBT heat); `count` is the stack size (heatpacks and near-depleted cells use it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slot {
    pub kind: Kind,
    pub damage: i32,
    pub count: i32,
}

impl Slot {
    /// A fresh single stack of `kind`.
    pub fn new(kind: Kind) -> Slot {
        Slot {
            kind,
            damage: 0,
            count: 1,
        }
    }

    fn with_damage(self, damage: i32) -> Slot {
        Slot { damage, ..self }
    }
}

/// What a cell becomes after a rule: the stack as it now is (damaged or replaced), or nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    Set(Slot),
    Remove,
}

/// The result of acceptUraniumPulse: the output it adds and what the cell becomes.
struct Pulse {
    added_output: i32,
    next: Next,
}

fn is_uranium(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::UraniumSingle | Kind::UraniumDual | Kind::UraniumQuad
    )
}

fn is_reflector(kind: Kind) -> bool {
    matches!(kind, Kind::Reflector | Kind::ReflectorThick)
}

fn is_condensator(kind: Kind) -> bool {
    matches!(kind, Kind::Condensator | Kind::CondensatorLap)
}

/// The kinds that extend ItemReactorHeatStorage: coolant cells, heat switches and vents.
fn is_storage(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::CoolantSimple
            | Kind::CoolantTriple
            | Kind::CoolantSix
            | Kind::HeatSwitch
            | Kind::HeatSwitchCore
            | Kind::HeatSwitchSpread
            | Kind::HeatSwitchDiamond
            | Kind::Vent
            | Kind::VentCore
            | Kind::VentGold
            | Kind::VentDiamond
    )
}

/// canStoreHeat(reactor, stack, x, y).
pub fn can_store_heat(slot: &Slot) -> bool {
    if is_storage(slot.kind) {
        true
    } else if is_condensator(slot.kind) {
        slot.damage + 1 < slot.kind.numbers().max_damage
    } else {
        false
    }
}

/// getMaxHeat(reactor, stack, x, y).
pub fn max_heat(slot: &Slot) -> i32 {
    if is_storage(slot.kind) {
        slot.kind.numbers().heat_storage
    } else if is_condensator(slot.kind) {
        slot.kind.numbers().max_damage
    } else {
        0
    }
}

/// getCurrentHeat(reactor, stack, x, y). A condensator reports 0 although it stores heat.
pub fn current_heat(slot: &Slot) -> i32 {
    if is_storage(slot.kind) {
        slot.damage
    } else {
        0
    }
}

/// influenceExplosion(reactor, stack): a value in (0, 1) multiplies the blast, others are added.
pub fn influence(slot: &Slot) -> f32 {
    let n = slot.kind.numbers();
    if is_uranium(slot.kind) {
        2.0 * n.cells as f32
    } else if matches!(
        slot.kind,
        Kind::PlatingBasic | Kind::PlatingHeat | Kind::PlatingExplosive
    ) {
        if n.effect < 1.0 {
            n.effect
        } else {
            0.0
        }
    } else if is_reflector(slot.kind) {
        -1.0
    } else if slot.kind == Kind::Heatpack {
        (slot.count / 10) as f32
    } else {
        0.0
    }
}

/// sumUp(p) [78-86]: 1 + 2 + ... + p.
fn sum_up(p: i32) -> i32 {
    p * (p + 1) / 2
}

/// alterHeat(reactor, stack, x, y, heat) on the cell at (x, y): takes `heat` and returns the
/// leftover. A storing cell that overflows is removed. Empty cells take nothing.
fn alter_heat(grid: &mut Grid, x: i32, y: i32, heat: i32) -> i32 {
    let slot = match grid.get(x, y) {
        Some(slot) => slot,
        None => return heat,
    };
    if is_storage(slot.kind) {
        let (next, left) = store(slot, heat, slot.kind.numbers().heat_storage);
        grid.set(x, y, next);
        left
    } else if is_condensator(slot.kind) {
        let (next, left) = absorb(slot, heat);
        grid.set(x, y, next);
        left
    } else if slot.kind == Kind::Heatpack {
        0
    } else {
        heat
    }
}

/// ItemReactorHeatStorage.alterHeat [41-59]. An overflowing cell is removed and returns
/// heatStorage - myHeat + 1 (kept as written).
fn store(slot: Slot, heat: i32, cap: i32) -> (Option<Slot>, i32) {
    let mine = slot.damage + heat;
    if mine > cap {
        (None, cap - mine + 1)
    } else if mine < 0 {
        (Some(slot.with_damage(0)), mine)
    } else {
        (Some(slot.with_damage(mine)), 0)
    }
}

/// ItemReactorCondensator.alterHeat [37-46]: absorbs up to maxDmg - 1 - advDmg, returns the rest.
fn absorb(slot: Slot, heat: i32) -> (Option<Slot>, i32) {
    let mut left = heat;
    let mut can = slot.kind.numbers().max_damage - (slot.damage + 1);
    if can > left {
        can = left;
    }
    left -= can;
    (Some(slot.with_damage(slot.damage + can)), left)
}

/// The heat fraction of a cell (checkHeatAcceptor [72-89]): 0 when its max is not positive.
fn ratio(slot: &Slot) -> f32 {
    let max = max_heat(slot);
    if max <= 0 {
        0.0
    } else {
        current_heat(slot) as f32 / max as f32
    }
}

/// Puts a rule's result into the grid cell.
fn apply(grid: &mut Grid, x: i32, y: i32, next: Next) {
    match next {
        Next::Set(slot) => grid.set(x, y, Some(slot)),
        Next::Remove => grid.set(x, y, None),
    }
}

/// acceptUraniumPulse(...) of the component in `slot`; None when it does not take pulses.
fn accept_pulse(slot: &Slot, reactor_heat: i32) -> Option<Pulse> {
    if is_uranium(slot.kind) {
        // [96-99]: one output per pulse, the cell is unchanged.
        Some(Pulse {
            added_output: 1,
            next: Next::Set(*slot),
        })
    } else if slot.kind == Kind::IsotopeCell {
        // [18-27]: myLevel = damage - 1 - heat / 3000; at 0 or below it becomes re-enriched.
        let level = slot.damage - 1 - reactor_heat / 3000;
        let next = if level <= 0 {
            Next::Set(Slot::new(Kind::ReEnriched))
        } else {
            Next::Set(slot.with_damage(level))
        };
        Some(Pulse {
            added_output: 0,
            next,
        })
    } else if is_reflector(slot.kind) {
        // [17-26]: one output per pulse and one damage; removed when advDmg + 1 >= maxDmg.
        let next = if slot.damage + 1 >= slot.kind.numbers().max_damage {
            Next::Remove
        } else {
            Next::Set(slot.with_damage(slot.damage + 1))
        };
        Some(Pulse {
            added_output: 1,
            next,
        })
    } else {
        None
    }
}

/// The pulse at (x, y) with its output, applied to the grid. None when the cell is empty or
/// does not take pulses.
fn pulse_at(grid: &mut Grid, x: i32, y: i32, reactor_heat: i32) -> Option<i32> {
    let slot = grid.get(x, y)?;
    let pulse = accept_pulse(&slot, reactor_heat)?;
    apply(grid, x, y, pulse.next);
    Some(pulse.added_output)
}

/// The uranium cell's wear after the cycle [341]: at 9999 damage it turns near-depleted with
/// chance 1/3 (rng(3) == 0) and is removed otherwise; before that it takes one damage.
fn wear(slot: &Slot, cells: i32, rng: &mut dyn FnMut(u32) -> u32) -> Next {
    if slot.damage >= slot.kind.numbers().max_damage - 1 {
        if rng(3) == 0 {
            Next::Set(Slot {
                kind: Kind::NearDepleted,
                damage: 0,
                count: cells,
            })
        } else {
            Next::Remove
        }
    } else {
        Next::Set(slot.with_damage(slot.damage + 1))
    }
}

/// processChamber(reactor, stack, x, y) of the component in cell (x, y), if there is one.
/// `running` (`produceEnergy`, the redstone) gates the uranium alone: the rest cools without it.
pub fn process_chamber(
    grid: &mut Grid,
    reactor: &mut Reactor,
    x: i32,
    y: i32,
    running: bool,
    rng: &mut dyn FnMut(u32) -> u32,
) {
    let slot = match grid.get(x, y) {
        Some(slot) => slot,
        None => return,
    };
    let n = slot.kind.numbers();
    if is_uranium(slot.kind) {
        if running {
            process_uranium(grid, reactor, x, y, slot, rng);
        }
    } else if matches!(
        slot.kind,
        Kind::HeatSwitch | Kind::HeatSwitchCore | Kind::HeatSwitchSpread | Kind::HeatSwitchDiamond
    ) {
        heat_switch(grid, reactor, x, y, slot);
    } else if matches!(
        slot.kind,
        Kind::Vent | Kind::VentCore | Kind::VentGold | Kind::VentDiamond
    ) {
        vent(grid, reactor, x, y, slot);
    } else if slot.kind == Kind::VentSpread {
        vent_spread(grid, x, y, n.side_vent);
    } else if matches!(
        slot.kind,
        Kind::PlatingBasic | Kind::PlatingHeat | Kind::PlatingExplosive
    ) {
        // [18-21]
        reactor.max_heat += n.max_heat_add;
        reactor.heat_effect_modifier *= n.effect;
    } else if slot.kind == Kind::Heatpack {
        heatpack(grid, reactor, x, y, slot);
    }
}

/// ItemReactorUranium.processChamber [19-69]: pulses for each cell, heat to the storing
/// neighbours and the rest to the reactor; then the wear once per cycle.
fn process_uranium(
    grid: &mut Grid,
    reactor: &mut Reactor,
    x: i32,
    y: i32,
    slot: Slot,
    rng: &mut dyn FnMut(u32) -> u32,
) {
    let cells = slot.kind.numbers().cells;
    for _ in 0..cells {
        let mut pulses = 1 + cells / 2;
        // Self pulses: acceptUraniumPulse on this cell, one output each.
        reactor.output += pulses;
        for (nx, ny) in neighbours(x, y) {
            if let Some(added) = pulse_at(grid, nx, ny, reactor.heat) {
                reactor.output += added;
                pulses += 1;
            }
        }
        let mut heat = sum_up(pulses) * 4;
        let mut acceptors: Vec<(i32, i32)> = neighbours(x, y)
            .into_iter()
            .filter(|&(nx, ny)| grid.get(nx, ny).is_some_and(|s| can_store_heat(&s)))
            .collect();
        while !acceptors.is_empty() && heat > 0 {
            let share = heat / acceptors.len() as i32;
            heat -= share;
            let (ax, ay) = acceptors.remove(0);
            heat += alter_heat(grid, ax, ay, share);
        }
        if heat > 0 {
            reactor.heat += heat;
        }
    }
    let next = wear(&slot, cells, rng);
    apply(grid, x, y, next);
}

/// ItemReactorVent.processChamber [16-33]. A drain that overflows its vent skips the self
/// cooling and the reactor is still lowered (the overflow check cannot pass, as written).
fn vent(grid: &mut Grid, reactor: &mut Reactor, x: i32, y: i32, slot: Slot) {
    let n = slot.kind.numbers();
    if n.vent_reactor > 0 {
        let mut rheat = reactor.heat;
        let drain = rheat.min(n.vent_reactor);
        rheat -= drain;
        if alter_heat(grid, x, y, drain) > 0 {
            return;
        }
        reactor.heat = rheat;
    }
    alter_heat(grid, x, y, -n.vent_self);
}

/// ItemReactorVentSpread.processChamber [17-22] and cool() [24-32].
fn vent_spread(grid: &mut Grid, x: i32, y: i32, side: i32) {
    for (nx, ny) in neighbours(x, y) {
        if grid.get(nx, ny).is_some_and(|s| can_store_heat(&s)) {
            alter_heat(grid, nx, ny, -side);
        }
    }
}

/// ItemReactorHeatSwitch.processChamber [18-70]: levels the heat between this switch, its
/// storing neighbours and the reactor toward their average fill.
fn heat_switch(grid: &mut Grid, reactor: &mut Reactor, x: i32, y: i32, slot: Slot) {
    let n = slot.kind.numbers();
    let mut med = ratio(&slot);
    let mut divisor = 1usize;
    if n.switch_reactor > 0 {
        divisor = 2;
        med += reactor.heat as f32 / reactor.max_heat as f32;
    }
    let mut listed = Vec::new();
    if n.switch_side > 0 {
        for (nx, ny) in neighbours(x, y) {
            if let Some(s) = grid.get(nx, ny).filter(can_store_heat) {
                med += ratio(&s);
                listed.push((nx, ny));
            }
        }
    }
    med /= (divisor + listed.len()) as f32;
    // myHeat is the heat this switch gives away (negative when it takes some).
    let mut moved = 0;
    for (nx, ny) in listed {
        let s = match grid.get(nx, ny) {
            Some(s) => s,
            None => continue,
        };
        let add = ((med * max_heat(&s) as f32) as i32 - current_heat(&s))
            .clamp(-n.switch_side, n.switch_side);
        moved -= add;
        moved += alter_heat(grid, nx, ny, add);
    }
    if n.switch_reactor > 0 {
        let add = ((med * reactor.max_heat as f32) as i32 - reactor.heat)
            .clamp(-n.switch_reactor, n.switch_reactor);
        moved -= add;
        reactor.heat += add;
    }
    alter_heat(grid, x, y, moved);
}

/// ItemReactorHeatpack.processChamber [18-23] and heat() [25-44]: gives heat to the storing
/// neighbours, up to maxPer per cell in the stack, while the reactor is below that.
fn heatpack(grid: &mut Grid, reactor: &Reactor, x: i32, y: i32, slot: Slot) {
    let n = slot.kind.numbers();
    let want = n.max_per * slot.count;
    for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
        if reactor.heat >= want {
            continue;
        }
        let s = match grid.get(nx, ny) {
            Some(s) if can_store_heat(&s) => s,
            _ => continue,
        };
        let room = want - current_heat(&s);
        let add = (n.heat_per * slot.count).min(room);
        if add > 0 {
            alter_heat(grid, nx, ny, add);
        }
    }
}
