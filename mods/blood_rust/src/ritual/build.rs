use super::{Ctx, Ritual, Rune, RuneKind};
use crate::reagent::Reagent;
use crate::world::{Act, Cell, Class, Slot};
use RuneKind::{Air, Blank, Dusk, Earth, Fire, Water};

const fn rune(x: i32, y: i32, z: i32, kind: RuneKind) -> Rune {
    Rune {
        offset: [x, y, z],
        kind,
    }
}

const MAX_RADIUS: i32 = 32;

const ALTAR: &str = "blood_rust:blood_altar";
const LIFE: &str = "blood_rust:life_essence";

fn is_air(cell: &Cell) -> bool {
    matches!(
        cell.id.as_str(),
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}

fn count(inv: &[Slot], slot: usize) -> i32 {
    inv.get(slot)
        .and_then(|s| s.as_ref())
        .map_or(0, |s| s.count as i32)
}

pub struct SphereIsland;

const SPHERE: &[Rune] = &[
    rune(1, 0, 1, Earth),
    rune(1, 0, -1, Earth),
    rune(-1, 0, 1, Earth),
    rune(-1, 0, -1, Earth),
    rune(2, 1, 0, Earth),
    rune(0, 1, 2, Earth),
    rune(-2, 1, 0, Earth),
    rune(0, 1, -2, Earth),
    rune(2, 1, 2, Air),
    rune(2, 1, -2, Air),
    rune(-2, 1, 2, Air),
    rune(-2, 1, -2, Air),
    rune(2, 2, 0, Fire),
    rune(0, 2, 2, Fire),
    rune(-2, 2, 0, Fire),
    rune(0, 2, -2, Dusk),
];

impl Ritual for SphereIsland {
    fn id(&self) -> &'static str {
        "ritual_sphere_island"
    }

    fn layout(&self) -> &'static [Rune] {
        SPHERE
    }

    fn activation_cost(&self) -> i32 {
        10_000
    }

    fn refresh_cost(&self) -> i32 {
        0
    }

    fn crystal_level(&self) -> u8 {
        2
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let [x, y, z] = ctx.pos;
        let Some(chest) = ctx.world.view.inventory([x, y + 1, z]) else {
            return;
        };
        let size = count(&chest, 0);
        if size <= 0 {
            return;
        }
        let radius = size.min(MAX_RADIUS);
        let neg = count(&chest, 1).max(radius + 3);

        let side = 2 * radius + 1;
        let total = side * side * side;
        let start = match ctx.stone.cursor {
            Some([i, j, k]) => {
                let c = |v: i32| v.clamp(-radius, radius) + radius;
                (c(i) * side + c(j)) * side + c(k)
            }
            None => 0,
        };

        let reach = f64::from(radius) + 0.5;
        let mut swapped = false;
        for n in start..total {
            let i = n / (side * side) - radius;
            let j = (n / side) % side - radius;
            let k = n % side - radius;
            if f64::from(i * i + j * j + k * k) >= reach * reach {
                continue;
            }

            if swapped || !ctx.world.budget.spend_cell() {
                ctx.stone.cursor = Some([i, j, k]);
                return;
            }
            let bottom = [x + i, y - neg + j, z + k];
            let top = [x + i, y + neg + j, z + k];
            let solid_below = ctx.world.view.block(bottom).is_some_and(|c| !is_air(&c));
            let open_above = ctx
                .world
                .view
                .block(top)
                .is_some_and(|c| is_air(&c) || c.fluid);
            if solid_below && open_above {
                let terrae = Reagent::Terrae.id();
                let then = if ctx.drain_reagent(terrae, 1, false) {
                    vec![
                        Act::Reagent {
                            pos: ctx.pos,
                            id: terrae.into(),
                            amount: -1,
                        },
                        Act::Set {
                            pos: bottom,
                            id: "minecraft:dirt".into(),
                        },
                    ]
                } else {
                    Vec::new()
                };
                ctx.world.act(Act::SwapThen {
                    a: bottom,
                    b: top,
                    then,
                });
                swapped = true;
            }
        }
        ctx.stone.cursor = None;
        ctx.world.act(Act::Stop { pos: ctx.pos });
    }
}

pub struct Conduit;

const CONDUIT: &[Rune] = &[
    rune(-1, 0, -1, Fire),
    rune(-1, 0, 1, Fire),
    rune(1, 0, 1, Fire),
    rune(1, 0, -1, Fire),
    rune(-2, 0, -2, Air),
    rune(-2, 0, 2, Air),
    rune(2, 0, 2, Air),
    rune(2, 0, -2, Air),
    rune(-2, 1, -2, Air),
    rune(-2, 1, 2, Air),
    rune(2, 1, 2, Air),
    rune(2, 1, -2, Air),
    rune(-2, 2, -2, Air),
    rune(-2, 2, 2, Air),
    rune(2, 2, 2, Air),
    rune(2, 2, -2, Air),
    rune(-2, 3, -2, Air),
    rune(-2, 3, 2, Air),
    rune(2, 3, 2, Air),
    rune(2, 3, -2, Air),
    rune(4, 1, 4, Earth),
    rune(4, 1, -4, Earth),
    rune(-4, 1, -4, Earth),
    rune(-4, 1, 4, Earth),
    rune(3, 1, 4, Earth),
    rune(4, 1, 3, Earth),
    rune(-3, 1, 4, Earth),
    rune(-4, 1, 3, Earth),
    rune(3, 1, -4, Earth),
    rune(4, 1, -3, Earth),
    rune(-3, 1, -4, Earth),
    rune(-4, 1, -3, Earth),
    rune(4, 2, 4, Water),
    rune(4, 2, -4, Water),
    rune(-4, 2, -4, Water),
    rune(-4, 2, 4, Water),
    rune(4, 3, 4, Water),
    rune(4, 3, -4, Water),
    rune(-4, 3, -4, Water),
    rune(-4, 3, 4, Water),
    rune(4, 4, 4, Dusk),
    rune(4, 4, -4, Dusk),
    rune(-4, 4, -4, Dusk),
    rune(-4, 4, 4, Dusk),
    rune(6, 0, 5, Fire),
    rune(5, 0, 6, Fire),
    rune(-6, 0, 5, Fire),
    rune(-5, 0, 6, Fire),
    rune(6, 0, -5, Fire),
    rune(5, 0, -6, Fire),
    rune(-6, 0, -5, Fire),
    rune(-5, 0, -6, Fire),
    rune(6, 0, 6, Fire),
    rune(6, 0, -6, Fire),
    rune(-6, 0, 6, Fire),
    rune(-6, 0, -6, Fire),
    rune(6, 1, 6, Fire),
    rune(6, 1, -6, Fire),
    rune(-6, 1, 6, Fire),
    rune(-6, 1, -6, Fire),
    rune(6, 2, 6, Blank),
    rune(6, 2, -6, Blank),
    rune(-6, 2, 6, Blank),
    rune(-6, 2, -6, Blank),
    rune(6, 3, 6, Blank),
    rune(6, 3, -6, Blank),
    rune(-6, 3, 6, Blank),
    rune(-6, 3, -6, Blank),
    rune(6, 4, 6, Blank),
    rune(6, 4, -6, Blank),
    rune(-6, 4, 6, Blank),
    rune(-6, 4, -6, Blank),
    rune(6, 5, 6, Dusk),
    rune(6, 5, -6, Dusk),
    rune(-6, 5, 6, Dusk),
    rune(-6, 5, -6, Dusk),
];

const CONDUIT_FILL: u32 = 10_000;

impl Ritual for Conduit {
    fn id(&self) -> &'static str {
        "ritual_conduit"
    }

    fn layout(&self) -> &'static [Rune] {
        CONDUIT
    }

    fn activation_cost(&self) -> i32 {
        2_000_000
    }

    fn refresh_cost(&self) -> i32 {
        0
    }

    fn crystal_level(&self) -> u8 {
        2
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let [x, y, z] = ctx.pos;

        let mut altar = None;
        for dx in -5..=5 {
            for dz in -5..=5 {
                for dy in -10..=10 {
                    if !ctx.world.budget.spend_cell() {
                        return;
                    }
                    let at = [x + dx, y + dy, z + dz];
                    if ctx.world.view.block(at).is_some_and(|c| c.id == ALTAR) {
                        altar = Some(at);
                    }
                }
            }
        }
        let Some(altar) = altar else {
            return;
        };
        let Some(tank) = ctx.world.view.tank(altar) else {
            return;
        };
        let room: u32 = match &tank.contents {
            None => tank.capacity_mb,
            Some(fluid) if fluid.fluid_id.as_str() == LIFE => {
                tank.capacity_mb.saturating_sub(fluid.amount_mb)
            }
            Some(_) => 0,
        };

        let min = [x - 15, y - 20, z - 15].map(f64::from);
        let max = [x + 16, y + 21, z + 16].map(f64::from);
        let Some(player) = ctx
            .world
            .view
            .bodies(min, max)
            .into_iter()
            .find(|b| b.class == Class::Player && b.owner == Some(ctx.owner))
        else {
            return;
        };

        let fill = (ctx.essence() / 2)
            .min(room.min(CONDUIT_FILL) as i32)
            .max(0);
        if fill == 0 {
            return;
        }
        ctx.world.act(Act::Fluid {
            pos: altar,
            amount: fill,
        });
        if player.health > 2.0 {
            ctx.world.act(Act::SetHealth {
                body: player.id,
                health: 2.0,
            });
        }
        ctx.syphon(fill * 2);
    }
}
