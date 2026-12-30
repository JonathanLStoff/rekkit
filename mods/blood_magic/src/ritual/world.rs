use super::player::sicken_owner;
use super::{Ctx, Ritual, Rune, RuneKind};
use crate::alchemy::effects::{DROWNING, FIRE_FUSE};
use crate::reagent::Reagent;
use crate::world::{Act, Body, Cell, Class, Pos};
use rekkit_core::side::Direction;

const fn rune(x: i32, y: i32, z: i32, kind: RuneKind) -> Rune {
    Rune {
        offset: [x, y, z],
        kind,
    }
}

const BUCKET: u32 = 1000;

fn offset(pos: Pos, x: i32, y: i32, z: i32) -> Pos {
    [pos[0] + x, pos[1] + y, pos[2] + z]
}

fn holds(ctx: &mut Ctx<'_, '_>, reagent: Reagent, amount: i32) -> bool {
    ctx.drain_reagent(reagent.id(), amount, false)
}

fn drain(ctx: &mut Ctx<'_, '_>, reagent: Reagent, amount: i32) -> bool {
    ctx.drain_reagent(reagent.id(), amount, true)
}

fn is_air(cell: &Cell) -> bool {
    matches!(
        cell.id.as_str(),
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}

fn is_owner(ctx: &Ctx<'_, '_>, body: &Body) -> bool {
    body.class == Class::Player && body.owner == Some(ctx.owner)
}

fn bodies(ctx: &Ctx<'_, '_>, range: i32) -> Vec<Body> {
    let min = ctx.pos.map(|c| f64::from(c - range));
    let max = ctx.pos.map(|c| f64::from(c + 1 + range));
    ctx.world.view.bodies(min, max)
}

fn victims(ctx: &Ctx<'_, '_>, range: i32) -> Vec<Body> {
    let mut found = bodies(ctx, range);
    found.retain(|b| matches!(b.class, Class::Player | Class::Mob) && !is_owner(ctx, b));
    found
}

pub(super) fn nausea(ctx: &mut Ctx<'_, '_>) {
    if ctx.world.tick.is_multiple_of(20) {
        sicken_owner(ctx);
    }
}

fn hydrate(ctx: &mut Ctx<'_, '_>, pos: Pos) -> bool {
    let soil = ctx
        .world
        .view
        .block(pos)
        .is_some_and(|cell| match cell.id.as_str() {
            "minecraft:dirt" | "minecraft:grass_block" => true,
            "minecraft:farmland" => cell.state.get("moisture").is_some_and(|m| m == "0"),
            _ => false,
        });
    soil && ctx.may_change(pos) && ctx.world.set(pos, "minecraft:farmland[moisture=7]")
}

fn pour(ctx: &mut Ctx<'_, '_>, fluid: &str, cost: i32, sanctus: i32) -> Option<bool> {
    let above = offset(ctx.pos, 0, 1, 0);
    let cell = ctx.world.view.block(above)?;
    if !is_air(&cell) {
        if !holds(ctx, Reagent::Sanctus, sanctus) {
            return None;
        }
        let room = ctx.world.view.tank(above).is_some_and(|tank| {
            tank.fluid_id().is_none_or(|held| held == fluid)
                && tank.capacity_mb.saturating_sub(tank.amount_mb()) >= BUCKET
        });
        if room && ctx.may_change(above) && ctx.syphon(cost) {
            ctx.world.act(Act::FillTank {
                pos: above,
                fluid: fluid.to_owned(),
                amount: BUCKET,
            });
            drain(ctx, Reagent::Sanctus, sanctus);
        }
        return Some(false);
    }
    if ctx.essence() < cost {
        nausea(ctx);
        return Some(false);
    }
    let placed = ctx.may_change(above) && ctx.world.set(above, fluid);
    if placed {
        ctx.syphon(cost);
    }
    Some(placed)
}

pub struct Water;

const WATER: &[Rune] = &[
    rune(-1, 0, 1, RuneKind::Water),
    rune(-1, 0, -1, RuneKind::Water),
    rune(1, 0, -1, RuneKind::Water),
    rune(1, 0, 1, RuneKind::Water),
];

impl Water {
    fn drown(ctx: &mut Ctx<'_, '_>) {
        let drain_reductus = ctx.world.tick.is_multiple_of(100);
        for body in victims(ctx, 10) {
            if body.class == Class::Player && holds(ctx, Reagent::Reductus, 2) {
                if drain_reductus {
                    drain(ctx, Reagent::Reductus, 2);
                }
            } else if body.effect(DROWNING).is_none() {
                ctx.world.act(Act::Effect {
                    body: body.id,
                    id: "blood_magic:drowning",
                    ticks: 100,
                    amplifier: 0,
                });
                drain(ctx, Reagent::Offensa, 20);
            }
        }
    }

    fn freeze(ctx: &mut Ctx<'_, '_>, placed: bool) {
        for x in -2..=2 {
            for y in -2..=2 {
                for z in -2..=2 {
                    if !holds(ctx, Reagent::Crystallos, 10) {
                        return;
                    }
                    let at = offset(ctx.pos, x, y, z);
                    let water = (placed && [x, y, z] == [0, 1, 0])
                        || ctx
                            .world
                            .view
                            .block(at)
                            .is_some_and(|c| c.id == "minecraft:water");
                    let frozen =
                        water && ctx.may_change(at) && ctx.world.act(Act::Freeze { pos: at });
                    if frozen || (ctx.world.view.random() < 0.01 && Self::ground(ctx, at)) {
                        drain(ctx, Reagent::Crystallos, 10);
                    }
                }
            }
        }
    }

    fn ground(ctx: &Ctx<'_, '_>, at: Pos) -> bool {
        ctx.world
            .view
            .solid_face(offset(at, 0, -1, 0), Direction::Up)
    }
}

impl Ritual for Water {
    fn id(&self) -> &'static str {
        "ritual_water"
    }

    fn layout(&self) -> &'static [Rune] {
        WATER
    }

    fn activation_cost(&self) -> i32 {
        500
    }

    fn refresh_cost(&self) -> i32 {
        25
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let crystallos = holds(ctx, Reagent::Crystallos, 10);
        let offensa = holds(ctx, Reagent::Offensa, 20);
        if holds(ctx, Reagent::Aquasalus, 5) {
            for x in -4..=4 {
                for y in -3..=3 {
                    for z in -4..=4 {
                        if hydrate(ctx, offset(ctx.pos, x, y, z)) {
                            drain(ctx, Reagent::Aquasalus, 5);
                        }
                    }
                }
            }
        }
        if offensa {
            Self::drown(ctx);
        }
        let Some(placed) = pour(ctx, "minecraft:water", self.refresh_cost(), 5) else {
            return;
        };
        if crystallos {
            Self::freeze(ctx, placed);
        }
    }
}

pub struct Lava;

const LAVA: &[Rune] = &[
    rune(1, 0, 0, RuneKind::Fire),
    rune(-1, 0, 0, RuneKind::Fire),
    rune(0, 0, 1, RuneKind::Fire),
    rune(0, 0, -1, RuneKind::Fire),
];

const FUSE_COST: i32 = 1000;

impl Lava {
    fn fuse(ctx: &mut Ctx<'_, '_>) {
        let drain_reductus = ctx.world.tick.is_multiple_of(100);
        for body in victims(ctx, 5) {
            if !holds(ctx, Reagent::Offensa, 50) || ctx.essence() < FUSE_COST {
                return;
            }
            if body.effect(FIRE_FUSE).is_some() {
                continue;
            }
            if body.class == Class::Player && holds(ctx, Reagent::Reductus, 5) {
                if drain_reductus {
                    drain(ctx, Reagent::Reductus, 5);
                }
                continue;
            }
            ctx.world.act(Act::Effect {
                body: body.id,
                id: "blood_magic:fire_fuse",
                ticks: 100,
                amplifier: 0,
            });
            drain(ctx, Reagent::Offensa, 50);
            ctx.syphon(FUSE_COST);
        }
    }
}

impl Ritual for Lava {
    fn id(&self) -> &'static str {
        "ritual_lava"
    }

    fn layout(&self) -> &'static [Rune] {
        LAVA
    }

    fn activation_cost(&self) -> i32 {
        10_000
    }

    fn refresh_cost(&self) -> i32 {
        500
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        if holds(ctx, Reagent::Offensa, 50) && ctx.essence() >= FUSE_COST {
            Self::fuse(ctx);
        }
        pour(ctx, "minecraft:lava", self.refresh_cost(), 20);
    }
}

pub struct GreenGrove;

const GREEN_GROVE: &[Rune] = &[
    rune(1, 0, 0, RuneKind::Water),
    rune(-1, 0, 0, RuneKind::Water),
    rune(0, 0, 1, RuneKind::Water),
    rune(0, 0, -1, RuneKind::Water),
    rune(-1, 0, 1, RuneKind::Earth),
    rune(1, 0, 1, RuneKind::Earth),
    rune(-1, 0, -1, RuneKind::Earth),
    rune(1, 0, -1, RuneKind::Earth),
];

const PLANTS: &[&str] = &[
    "grass_block",
    "short_grass",
    "tall_grass",
    "fern",
    "large_fern",
    "dead_bush",
    "lily_pad",
    "dandelion",
    "poppy",
    "blue_orchid",
    "allium",
    "azure_bluet",
    "oxeye_daisy",
    "cornflower",
    "lily_of_the_valley",
    "wither_rose",
    "torchflower",
    "sunflower",
    "lilac",
    "rose_bush",
    "peony",
    "red_tulip",
    "orange_tulip",
    "white_tulip",
    "pink_tulip",
    "brown_mushroom",
    "red_mushroom",
    "crimson_fungus",
    "warped_fungus",
    "azalea",
    "flowering_azalea",
];

fn is_plant(cell: &Cell) -> bool {
    match cell.id.strip_prefix("minecraft:") {
        Some("fire" | "frosted_ice") => false,
        Some(name) if PLANTS.contains(&name) => true,
        _ => cell.state.contains_key("age") || cell.state.contains_key("stage"),
    }
}

fn grove_speed(terrae: bool, orbis_terrae: bool) -> u64 {
    match (orbis_terrae, terrae) {
        (true, true) => 10,
        (true, false) => 15,
        (false, true) => 20,
        (false, false) => 30,
    }
}

impl Ritual for GreenGrove {
    fn id(&self) -> &'static str {
        "ritual_green_grove"
    }

    fn layout(&self) -> &'static [Rune] {
        GREEN_GROVE
    }

    fn activation_cost(&self) -> i32 {
        1000
    }

    fn refresh_cost(&self) -> i32 {
        20
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        if ctx.essence() < self.refresh_cost() * 9 {
            nausea(ctx);
            return;
        }
        let terrae = holds(ctx, Reagent::Terrae, 20);
        let orbis_terrae = holds(ctx, Reagent::OrbisTerrae, 20);
        let virtus = holds(ctx, Reagent::Virtus, 10);
        if !ctx
            .world
            .tick
            .is_multiple_of(grove_speed(terrae, orbis_terrae))
        {
            return;
        }
        let range = if virtus { 4 } else { 1 };
        let mut grown = 0;
        for x in -range..=range {
            for z in -range..=range {
                if holds(ctx, Reagent::Aquasalus, 10) && hydrate(ctx, offset(ctx.pos, x, 1, z)) {
                    drain(ctx, Reagent::Aquasalus, 10);
                }
                let pos = offset(ctx.pos, x, 2, z);
                if ctx.world.view.block(pos).is_some_and(|c| is_plant(&c)) {
                    ctx.world.act(Act::Grow { pos });
                    grown += 1;
                }
            }
        }
        if grown == 0 {
            return;
        }
        for (held, reagent, amount) in [
            (terrae, Reagent::Terrae, 20),
            (orbis_terrae, Reagent::OrbisTerrae, 20),
            (virtus, Reagent::Virtus, 10),
        ] {
            if held {
                drain(ctx, reagent, amount);
            }
        }

        ctx.syphon(self.refresh_cost() * grown);
    }
}

pub struct Magnetism;

const MAGNETISM: &[Rune] = &[
    rune(1, 0, 1, RuneKind::Earth),
    rune(1, 0, -1, RuneKind::Earth),
    rune(-1, 0, 1, RuneKind::Earth),
    rune(-1, 0, -1, RuneKind::Earth),
    rune(2, 1, 0, RuneKind::Earth),
    rune(0, 1, 2, RuneKind::Earth),
    rune(-2, 1, 0, RuneKind::Earth),
    rune(0, 1, -2, RuneKind::Earth),
    rune(2, 1, 2, RuneKind::Air),
    rune(2, 1, -2, RuneKind::Air),
    rune(-2, 1, 2, RuneKind::Air),
    rune(-2, 1, -2, RuneKind::Air),
    rune(2, 2, 0, RuneKind::Fire),
    rune(0, 2, 2, RuneKind::Fire),
    rune(-2, 2, 0, RuneKind::Fire),
    rune(0, 2, -2, RuneKind::Fire),
];

fn is_ore(cell: &Cell) -> bool {
    let name = cell.id.split(':').next_back().unwrap_or_default();
    !cell.block_entity && (name == "ancient_debris" || name.split('_').any(|word| word == "ore"))
}

fn magnet_radius(terrae: bool, orbis_terrae: bool) -> i32 {
    match (terrae, orbis_terrae) {
        (true, true) => 31,
        (true, false) => 7,
        (false, true) => 12,
        (false, false) => 3,
    }
}

impl Magnetism {
    fn space(ctx: &Ctx<'_, '_>) -> Option<Pos> {
        (1..=3)
            .flat_map(|y| (-1..=1).flat_map(move |x| (-1..=1).map(move |z| [x, y, z])))
            .map(|[x, y, z]| offset(ctx.pos, x, y, z))
            .find(|&at| ctx.world.view.block(at).is_some_and(|c| is_air(&c)))
    }
}

impl Ritual for Magnetism {
    fn id(&self) -> &'static str {
        "ritual_magnetism"
    }

    fn layout(&self) -> &'static [Rune] {
        MAGNETISM
    }

    fn activation_cost(&self) -> i32 {
        5000
    }

    fn refresh_cost(&self) -> i32 {
        50
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let potentia = holds(ctx, Reagent::Potentia, 10);
        if !ctx
            .world
            .tick
            .is_multiple_of(if potentia { 10 } else { 40 })
        {
            return;
        }
        let terrae = holds(ctx, Reagent::Terrae, 10);
        let orbis_terrae = holds(ctx, Reagent::OrbisTerrae, 10);
        let radius = magnet_radius(terrae, orbis_terrae);
        if ctx.essence() < self.refresh_cost() {
            nausea(ctx);
            return;
        }
        let Some(space) = Self::space(ctx) else {
            return;
        };
        let top = ctx.pos[1] - 1;
        let [x, y, z] = ctx.stone.cursor.unwrap_or([-radius, top, -radius]);
        let (mut x, mut z) = (x.clamp(-radius, radius), z.clamp(-radius, radius));

        if y < ctx.world.view.height().0 {
            ctx.stone.cursor = Some([x, top, z]);
            return;
        }
        while x <= radius {
            while z <= radius {
                let ore = [ctx.pos[0] + x, y, ctx.pos[2] + z];
                if !ctx.world.budget.spend_cell() {
                    ctx.stone.cursor = Some([x, y, z]);
                    return;
                }
                let found = ctx.world.view.block(ore).is_some_and(|c| is_ore(&c))
                    && ctx.may_change(ore)
                    && ctx.may_change(space);
                if found {
                    ctx.stone.cursor = Some([x, y, z]);
                    if ctx.world.act(Act::Swap { a: ore, b: space }) {
                        self.pay(ctx, ore, space, [potentia, terrae, orbis_terrae]);
                    }
                    return;
                }
                z += 1;
            }
            z = -radius;
            x += 1;
        }
        ctx.stone.cursor = Some([-radius, y - 1, -radius]);
    }
}

impl Magnetism {
    fn pay(&self, ctx: &mut Ctx<'_, '_>, ore: Pos, space: Pos, held: [bool; 3]) {
        for at in [ore, space] {
            ctx.world.act(Act::Sound {
                name: "minecraft:entity.enderman.teleport",
                at: at.map(f64::from),
                volume: 1.0,
                pitch: 1.0,
            });
        }
        ctx.syphon(self.refresh_cost());
        let reagents = [Reagent::Potentia, Reagent::Terrae, Reagent::OrbisTerrae];
        for (reagent, held) in reagents.into_iter().zip(held) {
            if held {
                drain(ctx, reagent, 10);
            }
        }
    }
}

pub struct Crusher;

const CRUSHER: &[Rune] = &[
    rune(0, 0, 1, RuneKind::Earth),
    rune(1, 0, 0, RuneKind::Earth),
    rune(0, 0, -1, RuneKind::Earth),
    rune(-1, 0, 0, RuneKind::Earth),
    rune(2, 0, 0, RuneKind::Fire),
    rune(0, 0, 2, RuneKind::Fire),
    rune(-2, 0, 0, RuneKind::Fire),
    rune(0, 0, -2, RuneKind::Fire),
    rune(2, 0, 2, RuneKind::Dusk),
    rune(2, 0, -2, RuneKind::Dusk),
    rune(-2, 0, 2, RuneKind::Dusk),
    rune(-2, 0, -2, RuneKind::Dusk),
    rune(2, 1, 0, RuneKind::Air),
    rune(-2, 1, 0, RuneKind::Air),
    rune(0, 1, 2, RuneKind::Air),
    rune(0, 1, -2, RuneKind::Air),
];

fn crushable(cell: &Cell) -> bool {
    cell.hardness >= 0.0
        && !cell.fluid
        && !is_air(cell)
        && cell.id != "blood_magic:ritual_stone"
        && cell.id != "blood_magic:master_ritual_stone"
}

impl Ritual for Crusher {
    fn id(&self) -> &'static str {
        "ritual_crusher"
    }

    fn layout(&self) -> &'static [Rune] {
        CRUSHER
    }

    fn activation_cost(&self) -> i32 {
        2500
    }

    fn refresh_cost(&self) -> i32 {
        7
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        if ctx.world.tick % 10 != 5 {
            return;
        }
        let into = offset(ctx.pos, 0, 1, 0);
        let room = ctx.world.view.inventory(into);
        if !room.is_some_and(|slots| slots.iter().any(Option::is_none)) {
            return;
        }
        if ctx.essence() < self.refresh_cost() {
            sicken_owner(ctx);
            return;
        }
        let silk = holds(ctx, Reagent::Crystallos, 10);
        let lucky: Vec<Reagent> = [Reagent::OrbisTerrae, Reagent::Potentia, Reagent::Virtus]
            .into_iter()
            .filter(|&r| holds(ctx, r, 10))
            .collect();
        for y in -3..0 {
            for x in -1..=1 {
                for z in -1..=1 {
                    let from = offset(ctx.pos, x, y, z);
                    let Some(cell) = ctx.world.view.block(from).filter(crushable) else {
                        continue;
                    };
                    if !ctx.may_change(from) {
                        continue;
                    }

                    let netherrack = !silk
                        && matches!(
                            cell.id.as_str(),
                            "minecraft:stone" | "minecraft:cobblestone"
                        )
                        && holds(ctx, Reagent::Incendium, 10);
                    let used = if silk {
                        vec![Reagent::Crystallos]
                    } else {
                        let mut used = lucky.clone();
                        used.extend(netherrack.then_some(Reagent::Incendium));
                        used
                    };

                    let mut then = vec![
                        Act::Sound {
                            name: "minecraft:entity.enderman.teleport",
                            at: from.map(f64::from),
                            volume: 1.0,
                            pitch: 1.0,
                        },
                        Act::Lp {
                            owner: ctx.owner,
                            delta: -i64::from(self.refresh_cost()),
                        },
                    ];
                    then.extend(used.into_iter().map(|reagent| Act::Reagent {
                        pos: ctx.pos,
                        id: reagent.id().into(),
                        amount: -10,
                    }));
                    ctx.world.act(Act::Crush {
                        from,
                        into,
                        fortune: lucky.len() as u8,
                        silk,
                        netherrack,
                        then,
                    });
                    return;
                }
            }
        }
    }
}
