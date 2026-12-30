use super::RuneKind::{Air, Blank, Dusk, Earth, Fire, Water};
use super::{Ctx, Ritual, Rune, RuneKind};
use crate::alchemy::effects::FEATHER_FALL;
use crate::reagent::Reagent;
use crate::world::{Act, Body, Class, Pos};
use rekkit_core::inventory::ItemStack;

pub(super) const fn rune(x: i32, y: i32, z: i32, kind: RuneKind) -> Rune {
    Rune {
        offset: [x, y, z],
        kind,
    }
}

pub(super) fn around(ctx: &Ctx<'_, '_>, range: i32) -> Vec<Body> {
    let min = ctx.pos.map(|c| f64::from(c - range));
    let max = ctx.pos.map(|c| f64::from(c + 1 + range));
    ctx.world.view.bodies(min, max)
}

pub(super) fn living(body: &Body) -> bool {
    matches!(body.class, Class::Player | Class::Mob)
}

pub(super) fn sicken_owner(ctx: &mut Ctx<'_, '_>) {
    ctx.world.act(Act::OwnerEffect {
        owner: ctx.owner,
        id: "minecraft:nausea",
        ticks: 80,
        amplifier: 0,
    });
}

fn sneaking(body: &Body) -> bool {
    body.class == Class::Player && (1.4..1.6).contains(&body.size[1])
}

fn launch(ctx: &mut Ctx<'_, '_>, body: &Body, motion: [f64; 3]) {
    ctx.world.act(Act::SetMotion {
        body: body.id,
        motion,
    });
    ctx.world.act(Act::SetFall {
        body: body.id,
        distance: 0.0,
    });
}

fn soften(ctx: &mut Ctx<'_, '_>, body: &Body, ticks: i32, reagent: Reagent) {
    if body.effect(FEATHER_FALL).is_none() {
        ctx.world.act(Act::Effect {
            body: body.id,
            id: "blood_rust:feather_fall",
            ticks,
            amplifier: 0,
        });
        ctx.drain_reagent(reagent.id(), 10, true);
    }
}

fn cost_of(refresh: i32, count: usize) -> i32 {
    refresh.saturating_mul(i32::try_from(count).unwrap_or(i32::MAX))
}

const HIGH_JUMP: &[Rune] = &[
    rune(1, -1, 1, Air),
    rune(-1, -1, 1, Air),
    rune(-1, -1, -1, Air),
    rune(1, -1, -1, Air),
    rune(1, 0, 1, Air),
    rune(-1, 0, 1, Air),
    rune(-1, 0, -1, Air),
    rune(1, 0, -1, Air),
    rune(1, 1, 1, Air),
    rune(-1, 1, 1, Air),
    rune(-1, 1, -1, Air),
    rune(1, 1, -1, Air),
];

pub struct HighJump;

impl Ritual for HighJump {
    fn id(&self) -> &'static str {
        "ritual_high_jump"
    }

    fn layout(&self) -> &'static [Rune] {
        HIGH_JUMP
    }

    fn activation_cost(&self) -> i32 {
        1000
    }

    fn refresh_cost(&self) -> i32 {
        5
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let [x, y, z] = ctx.pos.map(f64::from);
        let mut bodies = ctx
            .world
            .view
            .bodies([x - 0.5, y + 0.5, z - 0.5], [x + 1.5, y + 2.5, z + 1.5]);
        bodies.retain(living);

        if ctx.essence() < cost_of(self.refresh_cost(), bodies.len()) {
            sicken_owner(ctx);
            return;
        }
        bodies.retain(|body| !sneaking(body));
        for body in &bodies {
            let aether = ctx.drain_reagent(Reagent::Aether.id(), 10, true);
            let up = if aether { 3.0 } else { 1.5 };
            launch(ctx, body, [body.motion[0], up, body.motion[2]]);
            if ctx.drain_reagent(Reagent::Terrae.id(), 10, false) {
                soften(ctx, body, 100, Reagent::Terrae);
            }
        }
        if !bodies.is_empty() {
            ctx.syphon(cost_of(self.refresh_cost(), bodies.len()));
        }
    }
}

const SPEED: &[Rune] = &[
    rune(0, 0, -2, Dusk),
    rune(1, 0, -1, Air),
    rune(-1, 0, -1, Air),
    rune(2, 0, 0, Air),
    rune(-2, 0, 0, Air),
    rune(2, 0, 1, Air),
    rune(-2, 0, 1, Air),
    rune(2, 0, 2, Air),
    rune(-2, 0, 2, Air),
];

pub struct Speed;

impl Ritual for Speed {
    fn id(&self) -> &'static str {
        "ritual_speed"
    }

    fn layout(&self) -> &'static [Rune] {
        SPEED
    }

    fn activation_cost(&self) -> i32 {
        1000
    }

    fn refresh_cost(&self) -> i32 {
        5
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let mut bodies = around(ctx, 2);
        bodies.retain(living);
        if ctx.essence() < cost_of(self.refresh_cost(), bodies.len()) {
            sicken_owner(ctx);
            return;
        }
        let mut thrown = 0;
        for body in &bodies {
            if sneaking(body) {
                continue;
            }

            let tenebrae = ctx.drain_reagent(Reagent::Tenebrae.id(), 10, false);
            let sanctus = ctx.drain_reagent(Reagent::Sanctus.id(), 10, false);
            if body.class != Class::Player && (tenebrae || sanctus) {
                let young = ctx.world.view.young(body.id);
                if (sanctus && !young) || (tenebrae && young) {
                    continue;
                }
                let used = if tenebrae {
                    Reagent::Tenebrae
                } else {
                    Reagent::Sanctus
                };
                ctx.drain_reagent(used.id(), 10, true);
            }
            thrown += 1;
            let aether = ctx.drain_reagent(Reagent::Aether.id(), 10, true);
            let terrae = ctx.drain_reagent(Reagent::Terrae.id(), 10, true);
            let speed = if aether { 6.0 } else { 3.0 };
            let up = if terrae { 0.6 } else { 1.2 };
            let motion = match ctx.stone.facing {
                2 => [speed, up, 0.0],

                3 if body.class == Class::Player => [0.0, up, speed],
                4 => [-speed, up, 0.0],
                _ => [0.0, up, -speed],
            };
            launch(ctx, body, motion);
            if ctx.drain_reagent(Reagent::Reductus.id(), 10, false) {
                soften(ctx, body, 60, Reagent::Reductus);
            }
        }
        if thrown > 0 {
            ctx.syphon(cost_of(self.refresh_cost(), thrown));
        }
    }
}

const CONDOR: &[Rune] = &[
    rune(1, 0, 0, Dusk),
    rune(-1, 0, 0, Dusk),
    rune(0, 0, 1, Dusk),
    rune(0, 0, -1, Dusk),
    rune(2, 0, 2, Air),
    rune(-2, 0, 2, Air),
    rune(-2, 0, -2, Air),
    rune(2, 0, -2, Air),
    rune(1, 0, 3, Earth),
    rune(0, 0, 3, Earth),
    rune(-1, 0, 3, Earth),
    rune(1, 0, -3, Earth),
    rune(0, 0, -3, Earth),
    rune(-1, 0, -3, Earth),
    rune(3, 0, 1, Earth),
    rune(3, 0, 0, Earth),
    rune(3, 0, -1, Earth),
    rune(-3, 0, 1, Earth),
    rune(-3, 0, 0, Earth),
    rune(-3, 0, -1, Earth),
    rune(-3, 0, -4, Water),
    rune(-4, 0, -3, Water),
    rune(-3, 0, 4, Water),
    rune(4, 0, -3, Water),
    rune(3, 0, -4, Water),
    rune(-4, 0, 3, Water),
    rune(3, 0, 4, Water),
    rune(4, 0, 3, Water),
    rune(-1, 1, 0, Fire),
    rune(1, 1, 0, Fire),
    rune(0, 1, -1, Fire),
    rune(0, 1, 1, Fire),
    rune(-2, 1, 0, Blank),
    rune(2, 1, 0, Blank),
    rune(0, 1, -2, Blank),
    rune(0, 1, 2, Blank),
    rune(-4, 1, 0, Blank),
    rune(4, 1, 0, Blank),
    rune(0, 1, -4, Blank),
    rune(0, 1, 4, Blank),
    rune(-5, 1, 0, Air),
    rune(5, 1, 0, Air),
    rune(0, 1, -5, Air),
    rune(0, 1, 5, Air),
    rune(5, 0, 0, Dusk),
    rune(-5, 0, 0, Dusk),
    rune(0, 0, 5, Dusk),
    rune(0, 0, -5, Dusk),
    rune(-2, 2, 0, Earth),
    rune(2, 2, 0, Earth),
    rune(0, 2, -2, Earth),
    rune(0, 2, 2, Earth),
    rune(-3, 2, 0, Earth),
    rune(3, 2, 0, Earth),
    rune(0, 2, -3, Earth),
    rune(0, 2, 3, Earth),
    rune(-4, 2, 0, Earth),
    rune(4, 2, 0, Earth),
    rune(0, 2, -4, Earth),
    rune(0, 2, 4, Earth),
    rune(2, 4, 1, Fire),
    rune(1, 4, 2, Fire),
    rune(-2, 4, 1, Fire),
    rune(1, 4, -2, Fire),
    rune(2, 4, -1, Fire),
    rune(-1, 4, 2, Fire),
    rune(-2, 4, -1, Fire),
    rune(-1, 4, -2, Fire),
    rune(2, 4, 2, Air),
    rune(-2, 4, 2, Air),
    rune(2, 4, -2, Air),
    rune(-2, 4, -2, Air),
    rune(-4, 2, -4, Fire),
    rune(4, 2, 4, Fire),
    rune(4, 2, -4, Fire),
    rune(-4, 2, 4, Fire),
    rune(3, 4, -1, Earth),
    rune(-3, 4, -1, Earth),
    rune(-1, 4, 3, Earth),
    rune(-1, 4, -3, Earth),
    rune(3, 4, 0, Earth),
    rune(-3, 4, 0, Earth),
    rune(0, 4, 3, Earth),
    rune(0, 4, -3, Earth),
    rune(3, 4, 1, Earth),
    rune(-3, 4, 1, Earth),
    rune(1, 4, 3, Earth),
    rune(1, 4, -3, Earth),
];

pub struct Condor;

impl Ritual for Condor {
    fn id(&self) -> &'static str {
        "ritual_condor"
    }

    fn layout(&self) -> &'static [Rune] {
        CONDOR
    }

    fn activation_cost(&self) -> i32 {
        1_000_000
    }

    fn refresh_cost(&self) -> i32 {
        0
    }

    fn crystal_level(&self) -> u8 {
        2
    }

    fn initial_cooldown(&self) -> i32 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let [x, _, z] = ctx.pos.map(f64::from);
        let (low, high) = ctx.world.view.height();
        let mut players = ctx.world.view.bodies(
            [x - 20.0, f64::from(low), z - 20.0],
            [x + 21.0, f64::from(high) + 1.0, z + 21.0],
        );
        let aether = ctx.drain_reagent(Reagent::Aether.id(), 10, false);
        let reductus = ctx.drain_reagent(Reagent::Reductus.id(), 5, false);
        players.retain(|body| {
            body.class == Class::Player && (!reductus || body.owner == Some(ctx.owner))
        });
        for body in &players {
            ctx.world.act(Act::Effect {
                body: body.id,
                id: "blood_rust:flight",
                ticks: if aether { 600 } else { 20 },
                amplifier: 0,
            });
        }
        if !players.is_empty() && ctx.world.tick.is_multiple_of(50) {
            if aether {
                ctx.drain_reagent(Reagent::Aether.id(), 10, true);
            }
            if reductus {
                ctx.drain_reagent(Reagent::Reductus.id(), 5, true);
            }
        }
    }
}

const BOUND: [(&str, &str); 6] = [
    ("minecraft:diamond_pickaxe", "blood_rust:bound_pickaxe"),
    ("minecraft:diamond_axe", "blood_rust:bound_axe"),
    ("minecraft:diamond_shovel", "blood_rust:bound_shovel"),
    ("minecraft:diamond_sword", "blood_rust:bound_blade"),
    (
        "blood_rust:apprentice_blood_orb",
        "blood_rust:energy_blaster",
    ),
    ("minecraft:potato", "minecraft:baked_potato"),
];

const ARMOUR: [(&str, u32); 4] = [
    ("blood_rust:bound_helmet", 5),
    ("blood_rust:bound_plate", 8),
    ("blood_rust:bound_leggings", 7),
    ("blood_rust:bound_boots", 4),
];

const ARMOUR_SLOTS: usize = 9;

pub(super) fn items_above(ctx: &Ctx<'_, '_>) -> Vec<(u32, ItemStack)> {
    let [x, y, z] = ctx.pos.map(f64::from);
    let view = &*ctx.world.view;
    view.bodies([x, y + 1.0, z], [x + 1.0, y + 2.0, z + 1.0])
        .into_iter()
        .filter(|body| body.class == Class::Item)
        .filter_map(|body| Some((body.id, view.item(body.id)?)))
        .collect()
}

fn lightning(ctx: &mut Ctx<'_, '_>, offsets: &[Pos]) {
    for offset in offsets {
        let at = std::array::from_fn(|a| f64::from(ctx.pos[a] + offset[a]));
        ctx.world.act(Act::Lightning { at });
    }
}

fn drop_above(ctx: &mut Ctx<'_, '_>, stack: ItemStack) {
    let [x, y, z] = ctx.pos.map(f64::from);
    ctx.world.act(Act::SpawnItem {
        stack,
        at: [x + 0.5, y + 1.0, z + 0.5],
    });
}

const UNBINDING_BOLTS: [Pos; 4] = [[0, 1, -5], [0, 1, 5], [-5, 1, 0], [5, 1, 0]];

const BOLT_LIFE: i32 = 40;
const AIR: &str = "minecraft:air";
const FIRE: &str = "minecraft:fire";

const BINDING_BOLTS: [Pos; 8] = [
    [4, 3, 0],
    [-4, 3, 0],
    [0, 3, 4],
    [0, 3, -4],
    [3, 3, 3],
    [-3, 3, 3],
    [3, 3, -3],
    [-3, 3, -3],
];

const UNBINDING: &[Rune] = &[
    rune(-2, 0, 0, Air),
    rune(2, 0, 0, Air),
    rune(0, 0, 2, Air),
    rune(0, 0, -2, Air),
    rune(-2, 0, -2, Earth),
    rune(-2, 0, -3, Earth),
    rune(-3, 0, -2, Earth),
    rune(2, 0, -2, Earth),
    rune(2, 0, -3, Earth),
    rune(3, 0, -2, Earth),
    rune(-2, 0, 2, Earth),
    rune(-2, 0, 3, Earth),
    rune(-3, 0, 2, Earth),
    rune(2, 0, 2, Earth),
    rune(2, 0, 3, Earth),
    rune(3, 0, 2, Earth),
    rune(3, 1, 3, Blank),
    rune(3, 1, -3, Blank),
    rune(-3, 1, -3, Blank),
    rune(-3, 1, 3, Blank),
    rune(3, 2, 3, Blank),
    rune(3, 2, -3, Blank),
    rune(-3, 2, -3, Blank),
    rune(-3, 2, 3, Blank),
    rune(3, 3, 3, Fire),
    rune(3, 3, -3, Fire),
    rune(-3, 3, -3, Fire),
    rune(-3, 3, 3, Fire),
    rune(-5, 0, 0, Fire),
    rune(5, 0, 0, Fire),
    rune(0, 0, 5, Fire),
    rune(0, 0, -5, Fire),
];

pub struct Unbinding;

impl Ritual for Unbinding {
    fn id(&self) -> &'static str {
        "ritual_unbinding"
    }

    fn layout(&self) -> &'static [Rune] {
        UNBINDING
    }

    fn activation_cost(&self) -> i32 {
        30_000
    }

    fn refresh_cost(&self) -> i32 {
        0
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        if ctx.essence() < self.refresh_cost() {
            sicken_owner(ctx);
            return;
        }
        for (body, stack) in items_above(ctx) {
            let bound = stack.item_id.starts_with("blood_rust:")
                && ctx.world.view.bound_owner(&stack).is_some();
            if bound && ctx.drain_reagent(Reagent::Sanctus.id(), 1000, true) {
                lightning(ctx, &UNBINDING_BOLTS);
                ctx.world.act(Act::Unbind { body });
            } else if let Some((_, sockets)) = ARMOUR.iter().find(|(id, _)| *id == stack.item_id) {
                ctx.world.act(Act::SetStack { body, stack: None });
                lightning(ctx, &UNBINDING_BOLTS);
                for slot in 0..ARMOUR_SLOTS {
                    let upgrade = ctx
                        .world
                        .view
                        .custom_data(&stack, &format!("upgrade{slot}"));
                    if let Some(id) = upgrade {
                        lightning(ctx, &UNBINDING_BOLTS);
                        drop_above(ctx, ItemStack::new(id, 1));
                    }
                }
                drop_above(ctx, ItemStack::new("blood_rust:filled_socket", *sockets));
            } else if let Some((item, _)) = BOUND
                .iter()
                .find(|(_, bound)| *bound == stack.item_id && stack.damage == 0)
            {
                ctx.world.act(Act::SetStack { body, stack: None });
                lightning(ctx, &UNBINDING_BOLTS);
                drop_above(ctx, ItemStack::new(*item, 1));
            } else {
                continue;
            }
            ctx.stone.active = false;
            ctx.syphon(self.refresh_cost());
            return;
        }
    }
}

const BINDING: &[Rune] = &[
    rune(3, 0, 0, Fire),
    rune(-3, 0, 0, Fire),
    rune(0, 0, 3, Fire),
    rune(0, 0, -3, Fire),
    rune(2, 0, 2, Air),
    rune(-2, 0, 2, Air),
    rune(2, 0, -2, Air),
    rune(-2, 0, -2, Air),
    rune(4, 2, 0, Water),
    rune(-4, 2, 0, Water),
    rune(0, 2, 4, Water),
    rune(0, 2, -4, Water),
    rune(3, 2, 3, Earth),
    rune(3, 2, -3, Earth),
    rune(-3, 2, 3, Earth),
    rune(-3, 2, -3, Earth),
    rune(4, 1, 0, Blank),
    rune(-4, 1, 0, Blank),
    rune(0, 1, 4, Blank),
    rune(0, 1, -4, Blank),
    rune(3, 1, 3, Blank),
    rune(3, 1, -3, Blank),
    rune(-3, 1, 3, Blank),
    rune(-3, 1, -3, Blank),
];

pub struct Binding;

impl Ritual for Binding {
    fn id(&self) -> &'static str {
        "ritual_binding"
    }

    fn layout(&self) -> &'static [Rune] {
        BINDING
    }

    fn activation_cost(&self) -> i32 {
        5000
    }

    fn refresh_cost(&self) -> i32 {
        0
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn initial_cooldown(&self) -> i32 {
        200
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        if ctx.essence() < self.refresh_cost() {
            sicken_owner(ctx);
            return;
        }
        let Some((_, bound)) = usize::try_from(ctx.stone.var1 - 1)
            .ok()
            .and_then(|i| BOUND.get(i))
        else {
            for (body, mut stack) in items_above(ctx) {
                let found = BOUND
                    .iter()
                    .position(|(item, _)| *item == stack.item_id && stack.damage == 0);
                if let Some(i) = found {
                    ctx.stone.var1 = i as i32 + 1;
                    ctx.stone.cooldown -= 1;
                    stack.count = stack.count.saturating_sub(1);
                    ctx.world.act(Act::SetStack {
                        body,
                        stack: (stack.count > 0).then_some(stack),
                    });
                    lightning(ctx, &[[0, 1, 0]]);
                    break;
                }
            }
            ctx.syphon(self.refresh_cost());
            return;
        };
        ctx.stone.cooldown -= 1;
        if ctx.stone.cooldown > BOLT_LIFE && ctx.world.view.random() < 0.05 {
            let i = (ctx.world.view.random() * BINDING_BOLTS.len() as f64) as usize;
            lightning(ctx, &[BINDING_BOLTS[i.min(BINDING_BOLTS.len() - 1)]]);
        }
        if ctx.stone.cooldown <= 0 {
            let [x, y, z] = ctx.pos;
            let cell = [x, y + 1, z];
            if ctx.world.view.block(cell).is_some_and(|c| c.id == FIRE) {
                ctx.world.set(cell, AIR);
            }
            drop_above(ctx, ItemStack::new(*bound, 1));
            ctx.stone.active = false;
        }
    }
}
