use super::player::{around, living, rune, sicken_owner};
use super::RuneKind::{Air, Blank, Dusk, Earth, Fire, Water};
use super::{Ctx, Ritual, Rune};
use crate::reagent::Reagent;
use crate::world::{Act, Body, Class, Pos};

const INTERDICTION: &[Rune] = &[
    rune(1, 0, 0, Air),
    rune(-1, 0, 0, Air),
    rune(0, 0, 1, Air),
    rune(0, 0, -1, Air),
    rune(-1, 0, 1, Air),
    rune(1, 0, 1, Air),
    rune(-1, 0, -1, Air),
    rune(1, 0, -1, Air),
];

pub struct Interdiction;

fn away(ctx: &Ctx<'_, '_>, body: &Body) -> [f64; 3] {
    let [x, y, z] = ctx.pos.map(f64::from);
    [
        0.1 * (body.pos[0] - x),
        0.1 * (body.pos[1] - (y + 1.0)),
        0.1 * (body.pos[2] - z),
    ]
}

impl Ritual for Interdiction {
    fn id(&self) -> &'static str {
        "ritual_interdiction"
    }

    fn layout(&self) -> &'static [Rune] {
        INTERDICTION
    }

    fn activation_cost(&self) -> i32 {
        1000
    }

    fn refresh_cost(&self) -> i32 {
        1
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        if ctx.essence() < self.refresh_cost() {
            sicken_owner(ctx);
            return;
        }
        let magicales = ctx.drain_reagent(Reagent::Magicales.id(), 1, false);
        let aether = ctx.drain_reagent(Reagent::Aether.id(), 1, false);
        let (mut acted, mut pushed_player, mut pushed_item) = (false, false, false);
        for body in around(ctx, 5) {
            let player = body.class == Class::Player;
            let motion = away(ctx, &body);
            if living(&body) {
                if player && !magicales && body.owner == Some(ctx.owner) {
                    continue;
                }

                if !player || magicales {
                    ctx.world.act(Act::SetMotion {
                        body: body.id,
                        motion,
                    });
                }
                ctx.world.act(Act::SetFall {
                    body: body.id,
                    distance: 0.0,
                });
                pushed_player |= player && magicales;
                acted = true;
            } else if aether && body.class == Class::Item {
                ctx.world.act(Act::SetMotion {
                    body: body.id,
                    motion,
                });
                pushed_item = true;
                acted = true;
            }
        }
        if pushed_player {
            ctx.drain_reagent(Reagent::Magicales.id(), 1, true);
        }
        if pushed_item && ctx.world.tick.is_multiple_of(10) {
            ctx.drain_reagent(Reagent::Aether.id(), 1, true);
        }
        if acted && ctx.world.tick.is_multiple_of(2) {
            ctx.syphon(self.refresh_cost());
        }
    }
}

const EXPULSION: &[Rune] = &[
    rune(2, 0, 2, Earth),
    rune(2, 0, 1, Earth),
    rune(1, 0, 2, Earth),
    rune(2, 0, -2, Earth),
    rune(2, 0, -1, Earth),
    rune(-1, 0, 2, Earth),
    rune(-2, 0, 2, Earth),
    rune(-2, 0, 1, Earth),
    rune(1, 0, -2, Earth),
    rune(-2, 0, -2, Earth),
    rune(-2, 0, -1, Earth),
    rune(-1, 0, -2, Earth),
    rune(4, 0, 2, Air),
    rune(5, 0, 2, Air),
    rune(4, 0, -2, Air),
    rune(5, 0, -2, Air),
    rune(-4, 0, 2, Air),
    rune(-5, 0, 2, Air),
    rune(-4, 0, -2, Air),
    rune(-5, 0, -2, Air),
    rune(2, 0, 4, Air),
    rune(2, 0, 5, Air),
    rune(-2, 0, 4, Air),
    rune(-2, 0, 5, Air),
    rune(2, 0, -4, Air),
    rune(2, 0, -5, Air),
    rune(-2, 0, -4, Air),
    rune(-2, 0, -5, Air),
    rune(0, 0, 6, Earth),
    rune(0, 0, -6, Earth),
    rune(6, 0, 0, Earth),
    rune(-6, 0, 0, Earth),
    rune(-5, 0, 0, Dusk),
    rune(-6, 0, 1, Dusk),
    rune(-6, 0, -1, Dusk),
    rune(5, 0, 0, Dusk),
    rune(6, 0, 1, Dusk),
    rune(6, 0, -1, Dusk),
    rune(0, 0, 5, Dusk),
    rune(1, 0, 6, Dusk),
    rune(-1, 0, 6, Dusk),
    rune(0, 0, -5, Dusk),
    rune(1, 0, -6, Dusk),
    rune(-1, 0, -6, Dusk),
    rune(4, 0, 4, Fire),
    rune(4, 0, -4, Fire),
    rune(-4, 0, 4, Fire),
    rune(-4, 0, -4, Fire),
];

pub struct Expulsion;

impl Ritual for Expulsion {
    fn id(&self) -> &'static str {
        "ritual_expulsion"
    }

    fn layout(&self) -> &'static [Rune] {
        EXPULSION
    }

    fn activation_cost(&self) -> i32 {
        1_000_000
    }

    fn refresh_cost(&self) -> i32 {
        1000
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        if ctx.essence() < self.refresh_cost() {
            sicken_owner(ctx);
        } else {
            let above = [ctx.pos[0], ctx.pos[1] + 1, ctx.pos[2]];
            let chest = ctx.world.view.inventory(above).unwrap_or_default();
            let spared: Vec<_> = chest
                .iter()
                .flatten()
                .filter_map(|stack| ctx.world.view.bound_owner(stack))
                .collect();
            let thrown = throw(ctx, |ctx, body| {
                body.class == Class::Player
                    && !ctx.world.view.creative(body.id)
                    && body.owner != Some(ctx.owner)
                    && body.owner.is_none_or(|o| !spared.contains(&o))
            });
            if let Some(held) = thrown {
                pay_throw(ctx, held);
                ctx.syphon(self.refresh_cost());
            }
        }
        if ctx.drain_reagent(Reagent::Tenebrae.id(), 5, false) && ctx.essence() >= MOB_THROW_COST {
            if let Some(held) = throw(ctx, |_, body| body.class == Class::Mob) {
                pay_throw(ctx, held);
                ctx.drain_reagent(Reagent::Tenebrae.id(), 5, true);
                ctx.syphon(MOB_THROW_COST);
            }
        }
    }
}

const MOB_THROW_COST: i32 = 1000;

fn throw(ctx: &mut Ctx<'_, '_>, picked: impl Fn(&Ctx<'_, '_>, &Body) -> bool) -> Option<[bool; 2]> {
    let virtus = ctx.drain_reagent(Reagent::Virtus.id(), 10, false);
    let potentia = ctx.drain_reagent(Reagent::Potentia.id(), 10, false);
    let range = if potentia { 50.0 } else { 25.0 };
    let [x, y, z] = ctx.pos.map(|c| f64::from(c) + 0.5);
    let bodies = ctx.world.view.bodies(
        [x - range, y - range, z - range],
        [x + range, y + range, z + range],
    );
    let mut thrown = false;
    for body in bodies {
        if !picked(ctx, &body) {
            continue;
        }
        if let Some(to) = landing(ctx, body.pos, if virtus { 300 } else { 100 }) {
            ctx.world.act(Act::Teleport { body: body.id, to });
            ctx.world.act(Act::Sound {
                name: "minecraft:entity.enderman.teleport",
                at: to,
                volume: 1.0,
                pitch: 1.0,
            });
            thrown = true;
        }
    }
    thrown.then_some([virtus, potentia])
}

fn pay_throw(ctx: &mut Ctx<'_, '_>, held: [bool; 2]) {
    for (reagent, held) in [Reagent::Virtus, Reagent::Potentia].into_iter().zip(held) {
        if held {
            ctx.drain_reagent(reagent.id(), 10, true);
        }
    }
}

fn landing(ctx: &mut Ctx<'_, '_>, from: [f64; 3], distance: i32) -> Option<[f64; 3]> {
    let floor = ctx.world.view.height().0;
    for _ in 0..100 {
        let mut side = || (ctx.world.view.random() - 0.5) * f64::from(distance);
        let (dx, dz) = (side(), side());
        let dy = (ctx.world.view.random() * f64::from(distance)) as i32 - distance / 2;
        let (x, z) = (from[0] + dx, from[2] + dz);
        let mut at: Pos = [
            x.floor() as i32,
            from[1].floor() as i32 + dy,
            z.floor() as i32,
        ];
        while at[1] > floor {
            if !ctx.world.budget.spend_cell() {
                return None;
            }
            let Some(under) = ctx.world.view.block([at[0], at[1] - 1, at[2]]) else {
                break;
            };
            if under.replaceable || under.fluid {
                at[1] -= 1;
                continue;
            }
            let free = [at, [at[0], at[1] + 1, at[2]]].into_iter().all(|cell| {
                ctx.world
                    .view
                    .block(cell)
                    .is_some_and(|c| c.replaceable && !c.fluid)
            });
            if free {
                return Some([x, f64::from(at[1]), z]);
            }
            break;
        }
    }
    None
}

const SPAWN_WARD: &[Rune] = &[
    rune(0, 0, 2, Air),
    rune(0, 0, -2, Air),
    rune(2, 0, 0, Air),
    rune(-2, 0, 0, Air),
    rune(2, 0, 2, Fire),
    rune(2, 0, -2, Fire),
    rune(-2, 0, -2, Fire),
    rune(-2, 0, 2, Fire),
    rune(0, 0, 3, Air),
    rune(0, 0, -3, Air),
    rune(3, 0, 0, Air),
    rune(-3, 0, 0, Air),
    rune(3, 0, 3, Fire),
    rune(3, 0, -3, Fire),
    rune(-3, 0, -3, Fire),
    rune(-3, 0, 3, Fire),
    rune(4, 0, 4, Fire),
    rune(4, 0, -4, Fire),
    rune(-4, 0, -4, Fire),
    rune(-4, 0, 4, Fire),
    rune(0, 0, 5, Dusk),
    rune(0, 0, -5, Dusk),
    rune(5, 0, 0, Dusk),
    rune(-5, 0, 0, Dusk),
    rune(6, 0, 5, Water),
    rune(5, 0, 6, Water),
    rune(6, 0, -5, Water),
    rune(-5, 0, 6, Water),
    rune(-6, 0, 5, Water),
    rune(5, 0, -6, Water),
    rune(-6, 0, -5, Water),
    rune(-5, 0, -6, Water),
];

fn ward(ctx: &mut Ctx<'_, '_>, cost: i32, veil: bool) {
    if ctx.essence() < cost {
        sicken_owner(ctx);
        return;
    }
    ctx.world.act(Act::Ward { pos: ctx.pos, veil });
    ctx.syphon(cost);
}

pub fn in_ward(ward: Pos, at: [f64; 3]) -> bool {
    (0..3).all(|a| (at[a] - f64::from(ward[a])).abs() < 32.0)
}

pub fn is_warded(kind: &str, monster: bool) -> bool {
    monster
        && !matches!(
            kind,
            "minecraft:slime" | "minecraft:magma_cube" | "minecraft:ghast"
        )
}

pub fn spawn_answer(before: Option<bool>, warded: bool, veiled: bool, kind: &str) -> Option<bool> {
    let mut answer = before;
    if warded {
        answer = if answer == Some(true) {
            None
        } else {
            Some(false)
        };
    }
    if veiled && kind != "minecraft:creeper" {
        answer = if answer == Some(false) {
            None
        } else {
            Some(true)
        };
    }
    answer
}

pub struct SpawnWard;

impl Ritual for SpawnWard {
    fn id(&self) -> &'static str {
        "ritual_spawn_ward"
    }

    fn layout(&self) -> &'static [Rune] {
        SPAWN_WARD
    }

    fn activation_cost(&self) -> i32 {
        150_000
    }

    fn refresh_cost(&self) -> i32 {
        15
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        ward(ctx, self.refresh_cost(), false);
    }
}

const VEIL: &[Rune] = &[
    rune(1, 0, 2, Dusk),
    rune(2, 0, 1, Dusk),
    rune(1, 0, -2, Dusk),
    rune(-2, 0, 1, Dusk),
    rune(-1, 0, 2, Dusk),
    rune(2, 0, -1, Dusk),
    rune(-1, 0, -2, Dusk),
    rune(-2, 0, -1, Dusk),
    rune(3, 0, 3, Fire),
    rune(-3, 0, 3, Fire),
    rune(3, 0, -3, Fire),
    rune(-3, 0, -3, Fire),
    rune(4, 0, 0, Dusk),
    rune(4, 0, -1, Blank),
    rune(4, 0, 1, Blank),
    rune(-4, 0, 0, Dusk),
    rune(-4, 0, -1, Blank),
    rune(-4, 0, 1, Blank),
    rune(0, 0, 4, Dusk),
    rune(1, 0, 4, Blank),
    rune(-1, 0, 4, Blank),
    rune(0, 0, -4, Dusk),
    rune(1, 0, -4, Blank),
    rune(-1, 0, -4, Blank),
    rune(4, 0, 5, Earth),
    rune(5, 0, 4, Earth),
    rune(4, 0, -5, Earth),
    rune(-5, 0, 4, Earth),
    rune(-4, 0, 5, Earth),
    rune(5, 0, -4, Earth),
    rune(-4, 0, -5, Earth),
    rune(-5, 0, -4, Earth),
    rune(5, 1, 0, Dusk),
    rune(5, 1, -1, Blank),
    rune(5, 1, 1, Blank),
    rune(-5, 1, 0, Dusk),
    rune(-5, 1, -1, Blank),
    rune(-5, 1, 1, Blank),
    rune(0, 1, 5, Dusk),
    rune(1, 1, 5, Blank),
    rune(-1, 1, 5, Blank),
    rune(0, 1, -5, Dusk),
    rune(1, 1, -5, Blank),
    rune(-1, 1, -5, Blank),
    rune(4, 1, 5, Earth),
    rune(5, 1, 4, Earth),
    rune(4, 1, -5, Earth),
    rune(-5, 1, 4, Earth),
    rune(-4, 1, 5, Earth),
    rune(5, 1, -4, Earth),
    rune(-4, 1, -5, Earth),
    rune(-5, 1, -4, Earth),
    rune(5, 1, 5, Blank),
    rune(-5, 1, 5, Blank),
    rune(5, 1, -5, Blank),
    rune(-5, 1, -5, Blank),
];

pub struct VeilOfEvil;

impl Ritual for VeilOfEvil {
    fn id(&self) -> &'static str {
        "ritual_veil_of_evil"
    }

    fn layout(&self) -> &'static [Rune] {
        VEIL
    }

    fn activation_cost(&self) -> i32 {
        150_000
    }

    fn refresh_cost(&self) -> i32 {
        20
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        ward(ctx, self.refresh_cost(), true);
    }
}
