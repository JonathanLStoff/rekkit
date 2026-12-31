use super::world::nausea;
use super::{Ctx, Ritual, Rune};
use crate::reagent::Reagent;
use crate::world::{Act, Class};

const LAYOUT: &[Rune] = runes![
    (1, 0, 0, Dusk),
    (-1, 0, 0, Dusk),
    (0, 0, 1, Dusk),
    (0, 0, -1, Dusk),
    (2, 0, 2, Air),
    (-2, 0, 2, Air),
    (-2, 0, -2, Air),
    (2, 0, -2, Air),
    (1, 0, 3, Earth),
    (0, 0, 3, Earth),
    (-1, 0, 3, Earth),
    (1, 0, -3, Earth),
    (0, 0, -3, Earth),
    (-1, 0, -3, Earth),
    (3, 0, 1, Earth),
    (3, 0, 0, Earth),
    (3, 0, -1, Earth),
    (-3, 0, 1, Earth),
    (-3, 0, 0, Earth),
    (-3, 0, -1, Earth),
    (4, 4, 4, Fire),
    (-4, 4, 4, Fire),
    (-4, 4, -4, Fire),
    (4, 4, -4, Fire),
    (4, 5, 5, Air),
    (4, 5, 3, Air),
    (5, 5, 4, Air),
    (3, 5, 4, Air),
    (-4, 5, 5, Air),
    (-4, 5, 3, Air),
    (-5, 5, 4, Air),
    (-3, 5, 4, Air),
    (4, 5, -5, Air),
    (4, 5, -3, Air),
    (5, 5, -4, Air),
    (3, 5, -4, Air),
    (-4, 5, -5, Air),
    (-4, 5, -3, Air),
    (-5, 5, -4, Air),
    (-3, 5, -4, Air),
];

pub struct FeatheredEarth;

impl Ritual for FeatheredEarth {
    fn id(&self) -> &'static str {
        "ritual_feathered_earth"
    }

    fn layout(&self) -> &'static [Rune] {
        LAYOUT
    }

    fn activation_cost(&self) -> i32 {
        100_000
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
        let [x, y, z] = ctx.pos;
        if ctx.stone.cooldown > 0 {
            for (dx, dz) in [(4, 4), (4, -4), (-4, -4), (-4, 4)] {
                let at = [x + dx, y + 5, z + dz].map(f64::from);
                ctx.world.act(Act::Lightning { at });
            }
            ctx.stone.cooldown = 0;
        }
        let held = [Reagent::Terrae, Reagent::OrbisTerrae, Reagent::Aether]
            .map(|r| (r.id(), ctx.drain_reagent(r.id(), 1, false)));
        let range = match (held[0].1, held[1].1) {
            (true, true) => 64,
            (false, true) => 45,
            (true, false) => 30,
            (false, false) => 20,
        };
        let height = if held[2].1 { 60 } else { 30 };
        let min = [x - range, y - height, z - range].map(f64::from);
        let max = [x + 1 + range, y + 1 + height, z + 1 + range].map(f64::from);
        let living: Vec<u32> = ctx
            .world
            .view
            .bodies(min, max)
            .into_iter()
            .filter(|b| matches!(b.class, Class::Player | Class::Mob))
            .map(|b| b.id)
            .collect();
        let count = i32::try_from(living.len()).unwrap_or(i32::MAX);
        let cost = self.refresh_cost().saturating_mul(count);
        if ctx.essence() < cost {
            nausea(ctx);
            return;
        }
        for &body in &living {
            ctx.world.act(Act::SetFall {
                body,
                distance: 0.0,
            });
        }
        ctx.syphon(cost);
        if !living.is_empty() && ctx.world.tick.is_multiple_of(10) {
            for (id, has) in held {
                if has {
                    ctx.drain_reagent(id, 1, true);
                }
            }
        }
    }
}
