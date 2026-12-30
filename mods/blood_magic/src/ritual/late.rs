use super::player::{items_above, rune, sicken_owner};
use super::RuneKind::{Air, Blank, Dawn, Dusk, Earth, Fire, Water};
use super::{Ctx, Reagent as Held, Ritual, Rune, RuneKind};
use crate::meteor::{paradigms, Reagents};
use crate::omega::elements::{duration_ticks, JAR_REAGENT_NEEDED};
use crate::omega::{glyph, paradigm};
use crate::reagent::Reagent;
use crate::world::{Act, Class, Owner, Pos};
use std::sync::LazyLock;

const FALLING_TOWER: &[Rune] = &[
    rune(2, 0, 0, Fire),
    rune(-2, 0, 0, Fire),
    rune(0, 0, 2, Fire),
    rune(0, 0, -2, Fire),
    rune(3, 0, 1, Air),
    rune(3, 0, -1, Air),
    rune(-3, 0, 1, Air),
    rune(-3, 0, -1, Air),
    rune(1, 0, 3, Air),
    rune(-1, 0, 3, Air),
    rune(1, 0, -3, Air),
    rune(-1, 0, -3, Air),
    rune(4, 0, 2, Air),
    rune(4, 0, -2, Air),
    rune(-4, 0, 2, Air),
    rune(-4, 0, -2, Air),
    rune(2, 0, 4, Air),
    rune(-2, 0, 4, Air),
    rune(2, 0, -4, Air),
    rune(-2, 0, -4, Air),
    rune(5, 0, 3, Dusk),
    rune(5, 0, -3, Dusk),
    rune(-5, 0, 3, Dusk),
    rune(-5, 0, -3, Dusk),
    rune(3, 0, 5, Dusk),
    rune(-3, 0, 5, Dusk),
    rune(3, 0, -5, Dusk),
    rune(-3, 0, -5, Dusk),
    rune(-4, 0, -4, Dusk),
    rune(-4, 0, 4, Dusk),
    rune(4, 0, 4, Dusk),
    rune(4, 0, -4, Dusk),
    rune(4, 0, 0, Earth),
    rune(-4, 0, 0, Earth),
    rune(0, 0, 4, Earth),
    rune(0, 0, -4, Earth),
    rune(5, 0, 0, Earth),
    rune(-5, 0, 0, Earth),
    rune(0, 0, 5, Earth),
    rune(0, 0, -5, Earth),
    rune(6, 0, 0, Earth),
    rune(-6, 0, 0, Earth),
    rune(0, 0, 6, Earth),
    rune(0, 0, -6, Earth),
    rune(8, 0, 0, Earth),
    rune(-8, 0, 0, Earth),
    rune(0, 0, 8, Earth),
    rune(0, 0, -8, Earth),
    rune(8, 1, 0, Earth),
    rune(-8, 1, 0, Earth),
    rune(0, 1, 8, Earth),
    rune(0, 1, -8, Earth),
    rune(7, 1, 0, Earth),
    rune(-7, 1, 0, Earth),
    rune(0, 1, 7, Earth),
    rune(0, 1, -7, Earth),
    rune(7, 2, 0, Fire),
    rune(-7, 2, 0, Fire),
    rune(0, 2, 7, Fire),
    rune(0, 2, -7, Fire),
    rune(6, 2, 0, Fire),
    rune(-6, 2, 0, Fire),
    rune(0, 2, 6, Fire),
    rune(0, 2, -6, Fire),
    rune(6, 3, 0, Water),
    rune(-6, 3, 0, Water),
    rune(0, 3, 6, Water),
    rune(0, 3, -6, Water),
    rune(5, 3, 0, Water),
    rune(-5, 3, 0, Water),
    rune(0, 3, 5, Water),
    rune(0, 3, -5, Water),
    rune(5, 4, 0, Air),
    rune(-5, 4, 0, Air),
    rune(0, 4, 5, Air),
    rune(0, 4, -5, Air),
    rune(-1, 4, 4, Air),
    rune(-1, 4, -4, Air),
    rune(4, 4, -1, Air),
    rune(-4, 4, -1, Air),
    rune(0, 4, 4, Air),
    rune(0, 4, -4, Air),
    rune(4, 4, 0, Air),
    rune(-4, 4, 0, Air),
    rune(1, 4, 4, Air),
    rune(1, 4, -4, Air),
    rune(4, 4, 1, Air),
    rune(-4, 4, 1, Air),
    rune(2, 4, 4, Water),
    rune(4, 4, 2, Water),
    rune(2, 4, -4, Water),
    rune(-4, 4, 2, Water),
    rune(-2, 4, 4, Water),
    rune(4, 4, -2, Water),
    rune(-2, 4, -4, Water),
    rune(-4, 4, -2, Water),
    rune(2, 4, 3, Fire),
    rune(3, 4, 2, Fire),
    rune(3, 4, 3, Fire),
    rune(-2, 4, 3, Fire),
    rune(3, 4, -2, Fire),
    rune(3, 4, -3, Fire),
    rune(2, 4, -3, Fire),
    rune(-3, 4, 2, Fire),
    rune(-3, 4, 3, Fire),
    rune(-2, 4, -3, Fire),
    rune(-3, 4, -2, Fire),
    rune(-3, 4, -3, Fire),
];

const METEOR_REAGENT: i32 = 1000;

pub struct FallingTower;

impl Ritual for FallingTower {
    fn id(&self) -> &'static str {
        "ritual_falling_tower"
    }

    fn layout(&self) -> &'static [Rune] {
        FALLING_TOWER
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

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        if ctx.essence() < self.refresh_cost() {
            sicken_owner(ctx);
            return;
        }
        let items = items_above(ctx);
        if items.is_empty() {
            return;
        }
        let foci = paradigms(ctx.config);
        let focus = items
            .into_iter()
            .find(|(_, stack)| foci.iter().any(|p| p.focus == stack.item_id));
        if let Some((item, stack)) = focus {
            let mut then = vec![Act::Stop { pos: ctx.pos }];
            let mut take = |reagent: Reagent| {
                let held = ctx.drain_reagent(reagent.id(), METEOR_REAGENT, false);
                if held {
                    then.push(Act::Reagent {
                        pos: ctx.pos,
                        id: reagent.id().into(),
                        amount: -METEOR_REAGENT,
                    });
                }
                held
            };
            let reagents = Reagents {
                terrae: take(Reagent::Terrae),
                orbis_terrae: take(Reagent::OrbisTerrae),
                crystallos: take(Reagent::Crystallos),
                incendium: take(Reagent::Incendium),
                tenebrae: take(Reagent::Tenebrae),
            };
            ctx.world.act(Act::Meteor {
                at: ctx.pos,
                item,
                focus: stack.item_id,
                reagents,
                owner: ctx.owner,
                then,
            });
        }
        ctx.syphon(self.refresh_cost());
    }
}

const SYMMETRY: &[Rune] = &[
    rune(1, 0, 1, Dusk),
    rune(1, 0, -1, Dusk),
    rune(-1, 0, -1, Dusk),
    rune(-1, 0, 1, Dusk),
    rune(2, 0, 2, Dusk),
    rune(2, 0, -2, Dusk),
    rune(-2, 0, -2, Dusk),
    rune(-2, 0, 2, Dusk),
    rune(3, 0, 3, Blank),
    rune(3, 0, -3, Blank),
    rune(-3, 0, -3, Blank),
    rune(-3, 0, 3, Blank),
    rune(4, 0, 4, Dusk),
    rune(4, 0, -4, Dusk),
    rune(-4, 0, -4, Dusk),
    rune(-4, 0, 4, Dusk),
    rune(5, 0, 5, Blank),
    rune(5, 0, -5, Blank),
    rune(-5, 0, -5, Blank),
    rune(-5, 0, 5, Blank),
    rune(1, 0, 0, Dawn),
    rune(-1, 0, 0, Dawn),
    rune(0, 0, -1, Dawn),
    rune(0, 0, 1, Dawn),
    rune(2, 0, 0, Blank),
    rune(-2, 0, 0, Blank),
    rune(0, 0, -2, Blank),
    rune(0, 0, 2, Blank),
    rune(4, 0, 0, Blank),
    rune(-4, 0, 0, Blank),
    rune(0, 0, -4, Blank),
    rune(0, 0, 4, Blank),
    rune(5, 0, 0, Dawn),
    rune(-5, 0, 0, Dawn),
    rune(0, 0, -5, Dawn),
    rune(0, 0, 5, Dawn),
    rune(1, 0, 3, Dusk),
    rune(3, 0, 1, Dusk),
    rune(1, 0, -3, Dusk),
    rune(-3, 0, 1, Dusk),
    rune(-1, 0, 3, Dusk),
    rune(3, 0, -1, Dusk),
    rune(-1, 0, -3, Dusk),
    rune(-3, 0, -1, Dusk),
    rune(1, 0, 5, Dusk),
    rune(5, 0, 1, Dusk),
    rune(1, 0, -5, Dusk),
    rune(-5, 0, 1, Dusk),
    rune(-1, 0, 5, Dusk),
    rune(5, 0, -1, Dusk),
    rune(-1, 0, -5, Dusk),
    rune(-5, 0, -1, Dusk),
    rune(-5, 0, 2, Water),
    rune(-5, 0, -2, Water),
    rune(5, 0, 2, Fire),
    rune(5, 0, -2, Fire),
    rune(2, 0, -5, Earth),
    rune(-2, 0, -5, Earth),
    rune(2, 0, 5, Air),
    rune(-2, 0, 5, Air),
    rune(-5, 0, 3, Water),
    rune(-5, 0, -3, Water),
    rune(5, 0, 3, Fire),
    rune(5, 0, -3, Fire),
    rune(3, 0, -5, Earth),
    rune(-3, 0, -5, Earth),
    rune(3, 0, 5, Air),
    rune(-3, 0, 5, Air),
    rune(-5, 0, 4, Water),
    rune(-5, 0, -4, Water),
    rune(5, 0, 4, Fire),
    rune(5, 0, -4, Fire),
    rune(4, 0, -5, Earth),
    rune(-4, 0, -5, Earth),
    rune(4, 0, 5, Air),
    rune(-4, 0, 5, Air),
    rune(4, 0, 2, Water),
    rune(4, 0, -2, Water),
    rune(-4, 0, 2, Fire),
    rune(-4, 0, -2, Fire),
    rune(2, 0, 4, Earth),
    rune(-2, 0, 4, Earth),
    rune(2, 0, -4, Air),
    rune(-2, 0, -4, Air),
    rune(4, 0, 3, Water),
    rune(4, 0, -3, Water),
    rune(-4, 0, 3, Fire),
    rune(-4, 0, -3, Fire),
    rune(3, 0, 4, Earth),
    rune(-3, 0, 4, Earth),
    rune(3, 0, -4, Air),
    rune(-3, 0, -4, Air),
    rune(-2, 0, 1, Air),
    rune(-2, 0, -1, Air),
    rune(-4, 0, 1, Air),
    rune(-4, 0, -1, Air),
    rune(2, 0, 1, Earth),
    rune(2, 0, -1, Earth),
    rune(4, 0, 1, Earth),
    rune(4, 0, -1, Earth),
    rune(1, 0, 2, Fire),
    rune(-1, 0, 2, Fire),
    rune(1, 0, 4, Fire),
    rune(-1, 0, 4, Fire),
    rune(1, 0, -2, Water),
    rune(-1, 0, -2, Water),
    rune(1, 0, -4, Water),
    rune(-1, 0, -4, Water),
    rune(-3, 0, 2, Fire),
    rune(-3, 0, -2, Fire),
    rune(3, 0, 2, Water),
    rune(3, 0, -2, Water),
    rune(-2, 0, -3, Air),
    rune(2, 0, -3, Air),
    rune(-2, 0, 3, Earth),
    rune(2, 0, 3, Earth),
];

const JARS: [Pos; 4] = [[-3, 0, 0], [3, 0, 0], [0, 0, -3], [0, 0, 3]];

pub struct Symmetry;

impl Ritual for Symmetry {
    fn id(&self) -> &'static str {
        "ritual_symmetry"
    }

    fn layout(&self) -> &'static [Rune] {
        SYMMETRY
    }

    fn activation_cost(&self) -> i32 {
        15_000_000
    }

    fn refresh_cost(&self) -> i32 {
        0
    }

    fn period(&self) -> u64 {
        200
    }

    fn crystal_level(&self) -> u8 {
        2
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let [x, y, z] = ctx.pos.map(f64::from);
        let players: Vec<Owner> = ctx
            .world
            .view
            .bodies([x, y + 1.0, z], [x + 1.0, y + 2.0, z + 1.0])
            .into_iter()
            .filter(|body| body.class == Class::Player)
            .filter_map(|body| body.owner)
            .collect();
        if players.is_empty() {
            return;
        }
        let shape = glyph::check(&*ctx.world.view, ctx.pos, glyph::RANGE, [0, 1, 0]);
        if shape.stability <= 0 {
            return;
        }
        let mut jars: Vec<(Pos, Reagent, u32)> = Vec::new();
        for jar in JARS {
            let at: Pos = std::array::from_fn(|a| ctx.pos[a] + jar[a]);
            let held = ctx.world.view.reagents(at);
            jars.extend(
                held.into_iter()
                    .map(|(reagent, amount)| (at, reagent, amount)),
            );
        }
        let ready = jars.iter().find_map(|&(_, reagent, _)| {
            let held = jars.iter().filter(|jar| jar.1 == reagent).map(|jar| jar.2);
            let element = paradigm::element_of(reagent)?;
            (held.sum::<u32>() >= JAR_REAGENT_NEEDED).then_some((reagent, element))
        });
        let Some((reagent, element)) = ready else {
            return;
        };
        let mut then = Vec::new();
        let mut left = JAR_REAGENT_NEEDED;
        for (pos, _, amount) in jars.into_iter().filter(|jar| jar.1 == reagent) {
            let taken = amount.min(left);
            if taken == 0 {
                continue;
            }
            left -= taken;
            then.push(Act::Reagent {
                pos,
                id: reagent.id().into(),
                amount: -(taken as i32),
            });
            then.push(Act::Lightning {
                at: pos.map(f64::from),
            });
        }
        then.push(Act::Stop { pos: ctx.pos });
        ctx.world.act(Act::Omega {
            players,
            element,
            ticks: duration_ticks(shape.stability),
            enchantability: shape.enchantability,
            enchantment_level: shape.enchantment_level,
            then,
        });
    }
}

fn parallel(runes: &mut Vec<Rune>, off: i32, y: i32, kind: RuneKind) {
    runes.extend([[off, 0], [-off, 0], [0, -off], [0, off]].map(|[x, z]| rune(x, y, z, kind)));
}

fn corners(runes: &mut Vec<Rune>, off: i32, y: i32, kind: RuneKind) {
    runes.extend(
        [[off, off], [off, -off], [-off, -off], [-off, off]].map(|[x, z]| rune(x, y, z, kind)),
    );
}

fn offsets(runes: &mut Vec<Rune>, a: i32, b: i32, y: i32, kind: RuneKind) {
    for (x, z) in [(a, b), (b, a)] {
        runes.extend([[x, z], [x, -z], [-x, z], [-x, -z]].map(|[x, z]| rune(x, y, z, kind)));
    }
}

static CONVOCATION: LazyLock<Vec<Rune>> = LazyLock::new(|| {
    let mut runes = Vec::with_capacity(128);
    let r = &mut runes;
    parallel(r, 3, 0, Fire);
    parallel(r, 5, 0, Fire);
    corners(r, 2, 0, Air);
    corners(r, 3, 0, Dusk);
    offsets(r, 3, 4, 0, Air);
    corners(r, 4, 1, Blank);
    corners(r, 4, 2, Earth);
    corners(r, 4, 3, Earth);
    corners(r, 4, 4, Dusk);
    parallel(r, 6, 1, Blank);
    parallel(r, 6, 2, Water);
    parallel(r, 6, 3, Water);
    parallel(r, 6, 4, Dusk);
    offsets(r, 2, 6, 1, Fire);
    offsets(r, 2, 7, 1, Blank);
    offsets(r, 2, 8, 1, Fire);
    offsets(r, 2, 9, 1, Blank);
    offsets(r, 1, 9, 1, Air);
    parallel(r, 9, 2, Dusk);
    corners(r, 6, 3, Blank);
    offsets(r, 6, 7, 3, Blank);
    offsets(r, 5, 7, 3, Air);
    offsets(r, 4, 7, 3, Air);
    runes
});

const PILLARS: [Pos; 8] = [
    [4, 5, 4],
    [-4, 5, 4],
    [4, 5, -4],
    [-4, 5, -4],
    [0, 5, 6],
    [0, 5, -6],
    [6, 5, 0],
    [-6, 5, 0],
];
const JAR: &str = "blood_magic:crystal_belljar";

const OFFERINGS: [Reagent; 8] = [
    Reagent::Aether,
    Reagent::Aquasalus,
    Reagent::Terrae,
    Reagent::Incendium,
    Reagent::Sanctus,
    Reagent::Tenebrae,
    Reagent::Magicales,
    Reagent::Potentia,
];
const OFFERED: i32 = 16_000;
const OFFERED_PER_TICK: i32 = 50;

pub struct Convocation;

impl Ritual for Convocation {
    fn id(&self) -> &'static str {
        "ritual_convocation"
    }

    fn layout(&self) -> &'static [Rune] {
        &CONVOCATION
    }

    fn activation_cost(&self) -> i32 {
        15_000_000
    }

    fn refresh_cost(&self) -> i32 {
        0
    }

    fn crystal_level(&self) -> u8 {
        2
    }

    fn start(&self, ctx: &mut Ctx<'_, '_>) -> bool {
        PILLARS.iter().all(|jar| {
            let at = std::array::from_fn(|a| ctx.pos[a] + jar[a]);
            ctx.world.view.block(at).is_some_and(|cell| cell.id == JAR)
        })
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        if ctx.essence() < self.refresh_cost() {
            sicken_owner(ctx);
            return;
        }
        let mut fulfilled = true;
        for reagent in OFFERINGS {
            let id = reagent.id();
            let taken = ctx.stone.filled.iter().position(|held| held.id == id);
            let amount = taken.map_or(0, |i| ctx.stone.filled[i].amount);
            if amount >= OFFERED {
                continue;
            }
            fulfilled = false;
            let drain = OFFERED_PER_TICK.min(OFFERED - amount);
            if !ctx.drain_reagent(id, drain, true) {
                continue;
            }
            match taken {
                Some(i) => ctx.stone.filled[i].amount += drain,
                None => ctx.stone.filled.push(Held {
                    id: id.into(),
                    amount: drain,
                }),
            }
            let mut roll = || (ctx.world.view.random() * 10.0) as i32;
            if roll() == 0 {
                let (east, west, south, north) = (roll(), roll(), roll(), roll());
                let [x, y, z] = ctx.pos;
                let at = [x + east - west, y + 1, z + south - north].map(f64::from);
                ctx.world.act(Act::Lightning { at });
            }
            break;
        }
        let [x, y, z] = ctx.pos;
        let above = [x, y + 1, z];
        if fulfilled
            && ctx.world.view.demon_blood(above)
            && ctx
                .world
                .view
                .block([x, y + 2, z])
                .is_some_and(|cell| cell.id == "minecraft:air")
        {
            ctx.world.act(Act::DemonPortal {
                owner: ctx.owner,
                pos: above,
                then: vec![Act::Stop { pos: ctx.pos }],
            });
        }
        ctx.syphon(self.refresh_cost());
    }
}

static STALLING: LazyLock<Vec<Rune>> = LazyLock::new(|| {
    let mut runes = Vec::with_capacity(128);
    let r = &mut runes;
    corners(r, 1, 0, Fire);
    offsets(r, 2, 1, 0, Dusk);
    parallel(r, 4, 0, Water);
    parallel(r, 5, 0, Earth);
    corners(r, 4, 0, Air);
    offsets(r, 3, 4, 0, Air);
    parallel(r, 5, 1, Water);
    parallel(r, 5, 2, Earth);
    parallel(r, 4, 3, Water);
    parallel(r, 4, 4, Water);
    parallel(r, 3, 5, Blank);
    parallel(r, 2, 5, Fire);
    parallel(r, 1, 5, Dawn);
    offsets(r, 5, 3, 1, Water);
    offsets(r, 6, 3, 1, Dusk);
    offsets(r, 6, 4, 1, Fire);
    offsets(r, 6, 5, 1, Blank);
    corners(r, 4, 2, Fire);
    corners(r, 4, 3, Air);
    corners(r, 4, 4, Air);
    offsets(r, 4, 3, 2, Blank);
    corners(r, 3, 5, Earth);
    offsets(r, 2, 3, 5, Air);
    runes
});

const STALL_RANGE: f64 = 100.0;
const STALL_TICKS: i32 = 100;

const PYRAMID: [&str; 5] = [
    "minecraft:iron_block",
    "minecraft:gold_block",
    "minecraft:diamond_block",
    "minecraft:emerald_block",
    "minecraft:netherite_block",
];

pub struct Stalling;

impl Ritual for Stalling {
    fn id(&self) -> &'static str {
        "ritual_stalling"
    }

    fn layout(&self) -> &'static [Rune] {
        &STALLING
    }

    fn activation_cost(&self) -> i32 {
        15_000_000
    }

    fn refresh_cost(&self) -> i32 {
        5_000
    }

    fn period(&self) -> u64 {
        20
    }

    fn crystal_level(&self) -> u8 {
        2
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        if ctx.essence() < self.refresh_cost() {
            return;
        }
        let [x, y, z] = ctx.pos.map(f64::from);
        let players: Vec<Owner> = ctx
            .world
            .view
            .bodies(
                [x, y, z].map(|c| c + 0.5 - STALL_RANGE),
                [x, y, z].map(|c| c + 0.5 + STALL_RANGE),
            )
            .into_iter()
            .filter(|body| body.class == Class::Player)
            .filter_map(|body| body.owner)
            .collect();
        if players.is_empty() || !full_beacon(ctx) {
            return;
        }
        ctx.world.act(Act::StallOmega {
            owner: ctx.owner,
            players,
            cost: self.refresh_cost(),
            ticks: STALL_TICKS,
        });
    }
}

fn full_beacon(ctx: &Ctx<'_, '_>) -> bool {
    let [x, y, z] = ctx.pos;
    let view = &*ctx.world.view;
    let is = |pos: Pos, ids: &[&str]| {
        view.block(pos)
            .is_some_and(|cell| ids.contains(&cell.id.as_str()))
    };
    is([x, y + 5, z], &["minecraft:beacon"])
        && view.sees_sky([x, y + 6, z])
        && (1..=4).all(|level| {
            (-level..=level)
                .all(|dx| (-level..=level).all(|dz| is([x + dx, y + 5 - level, z + dz], &PYRAMID)))
        })
}
