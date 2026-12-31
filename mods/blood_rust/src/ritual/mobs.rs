use super::player::sicken_owner;
use super::RuneKind::{Air, Dusk, Earth, Fire, Water};
use super::{Ctx, Ritual, Rune, RuneKind};
use crate::alchemy::effects::{PLANAR_BINDING, REGENERATION as REGENERATION_EFFECT};
use crate::reagent::Reagent;
use crate::world::{Act, Body, Class, Pos};

const DEFUSE_EVERY: u64 = 10;

const fn rune(x: i32, y: i32, z: i32, kind: RuneKind) -> Rune {
    Rune {
        offset: [x, y, z],
        kind,
    }
}

fn around(ctx: &Ctx<'_, '_>, range: i32) -> Vec<Body> {
    let min = ctx.pos.map(|c| f64::from(c - range));
    let max = ctx.pos.map(|c| f64::from(c + 1 + range));
    ctx.world.view.bodies(min, max)
}

const REGENERATION: &[Rune] = &[
    rune(4, 0, 0, Air),
    rune(5, 0, -1, Air),
    rune(5, 0, 1, Air),
    rune(-4, 0, 0, Air),
    rune(-5, 0, -1, Air),
    rune(-5, 0, 1, Air),
    rune(0, 0, 4, Fire),
    rune(-1, 0, 5, Fire),
    rune(1, 0, 5, Fire),
    rune(0, 0, -4, Fire),
    rune(-1, 0, -5, Fire),
    rune(1, 0, -5, Fire),
    rune(3, 0, 5, Water),
    rune(5, 0, 3, Water),
    rune(3, 0, -5, Water),
    rune(5, 0, -3, Water),
    rune(-3, 0, 5, Water),
    rune(-5, 0, 3, Water),
    rune(-3, 0, -5, Water),
    rune(-5, 0, -3, Water),
    rune(-3, 0, -3, Dusk),
    rune(-3, 0, 3, Dusk),
    rune(3, 0, -3, Dusk),
    rune(3, 0, 3, Dusk),
    rune(4, 0, 5, Earth),
    rune(4, -1, 5, Earth),
    rune(5, 0, 4, Earth),
    rune(5, -1, 4, Earth),
    rune(5, 0, 5, Earth),
    rune(4, 0, -5, Earth),
    rune(4, -1, -5, Earth),
    rune(5, 0, -4, Earth),
    rune(5, -1, -4, Earth),
    rune(5, 0, -5, Earth),
    rune(-4, 0, 5, Earth),
    rune(-4, -1, 5, Earth),
    rune(-5, 0, 4, Earth),
    rune(-5, -1, 4, Earth),
    rune(-5, 0, 5, Earth),
    rune(-4, 0, -5, Earth),
    rune(-4, -1, -5, Earth),
    rune(-5, 0, -4, Earth),
    rune(-5, -1, -4, Earth),
    rune(-5, 0, -5, Earth),
];

const REGENERATION_PERIOD: i32 = 50;

pub struct Regeneration;

impl Ritual for Regeneration {
    fn id(&self) -> &'static str {
        "ritual_regen"
    }

    fn layout(&self) -> &'static [Rune] {
        REGENERATION
    }

    fn activation_cost(&self) -> i32 {
        25_000
    }

    fn refresh_cost(&self) -> i32 {
        20
    }

    fn period(&self) -> u64 {
        REGENERATION_PERIOD as u64
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let praesidium = ctx.drain_reagent(Reagent::Praesidium.id(), 2, false);
        let bodies: Vec<Body> = around(ctx, if praesidium { 45 } else { 15 })
            .into_iter()
            .filter(|b| matches!(b.class, Class::Player | Class::Mob))
            .collect();
        let weight = |b: &Body| if b.class == Class::Player { 10 } else { 1 };
        let virtus = ctx.drain_reagent(Reagent::Virtus.id(), 10, false);
        let cost = self.refresh_cost() * if virtus { 3 } else { 1 };
        let potency = i32::from(virtus);
        if ctx.essence() < cost * bodies.iter().map(weight).sum::<i32>() {
            sicken_owner(ctx);
            return;
        }
        let mut healed = 0;
        for body in &bodies {
            let reductus = ctx.drain_reagent(Reagent::Reductus.id(), 10, false);
            if (reductus && body.class != Class::Player) || body.health + 0.1 >= body.max_health {
                continue;
            }
            let renew = body
                .effect(REGENERATION_EFFECT)
                .is_none_or(|e| e.amplifier <= potency && e.ticks <= REGENERATION_PERIOD);
            if !renew || (virtus && !ctx.drain_reagent(Reagent::Virtus.id(), 10, true)) {
                continue;
            }
            ctx.world.act(Act::Effect {
                body: body.id,
                id: "minecraft:regeneration",
                ticks: REGENERATION_PERIOD + 2,
                amplifier: potency,
            });
            if reductus {
                ctx.drain_reagent(Reagent::Reductus.id(), 10, true);
            }
            healed += weight(body);
        }
        if healed > 0 {
            if praesidium {
                ctx.drain_reagent(Reagent::Praesidium.id(), 2, true);
            }
            ctx.syphon(cost * healed);
        }
    }
}

const CONTAINMENT: &[Rune] = &[
    rune(1, 0, 0, Earth),
    rune(-1, 0, 0, Earth),
    rune(0, 0, 1, Earth),
    rune(0, 0, -1, Earth),
    rune(2, 0, 2, Earth),
    rune(2, 0, -2, Earth),
    rune(-2, 0, 2, Earth),
    rune(-2, 0, -2, Earth),
    rune(1, 5, 0, Earth),
    rune(-1, 5, 0, Earth),
    rune(0, 5, 1, Earth),
    rune(0, 5, -1, Earth),
    rune(2, 5, 2, Earth),
    rune(2, 5, -2, Earth),
    rune(-2, 5, 2, Earth),
    rune(-2, 5, -2, Earth),
];

pub struct Containment;

impl Ritual for Containment {
    fn id(&self) -> &'static str {
        "ritual_containment"
    }

    fn layout(&self) -> &'static [Rune] {
        CONTAINMENT
    }

    fn activation_cost(&self) -> i32 {
        2_000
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
        let terrae = ctx.drain_reagent(Reagent::Terrae.id(), 5, false);
        let [x, y, z] = ctx.pos.map(f64::from);
        let centre = [x + 0.5, y + 3.0, z + 0.5];
        let mut held = false;
        for body in around(ctx, if terrae { 10 } else { 5 }) {
            if body.class != Class::Mob {
                continue;
            }
            held = true;
            ctx.world.act(Act::SetMotion {
                body: body.id,
                motion: std::array::from_fn(|a| -0.05 * (body.pos[a] - centre[a])),
            });
            ctx.world.act(Act::SetFall {
                body: body.id,
                distance: 0.0,
            });
            if body.effect(PLANAR_BINDING).is_none()
                && ctx.drain_reagent(Reagent::Magicales.id(), 10, true)
            {
                ctx.world.act(Act::Effect {
                    body: body.id,
                    id: "blood_rust:planar_binding",
                    ticks: 100,
                    amplifier: 0,
                });
            }
            if body.kind == "minecraft:creeper"
                && ctx.drain_reagent(Reagent::Crepitous.id(), 1, true)
            {
                ctx.world.act(Act::ClearTarget { body: body.id });
                if ctx.world.tick.is_multiple_of(DEFUSE_EVERY) {
                    ctx.world.act(Act::Defuse { body: body.id });
                }
            }
        }
        if held && ctx.world.tick.is_multiple_of(2) {
            ctx.syphon(self.refresh_cost());
        }
    }
}

fn altar(ctx: &mut Ctx<'_, '_>) -> Option<Pos> {
    let [px, py, pz] = ctx.pos;
    let mut found = None;
    for x in -5..=5 {
        for z in -5..=5 {
            for y in -10..=10 {
                if !ctx.world.budget.spend_cell() {
                    return found;
                }
                let at = [px + x, py + y, pz + z];
                let cell = ctx.world.view.block(at);
                if cell.is_some_and(|c| c.id == "blood_rust:blood_altar") {
                    found = Some(at);
                }
            }
        }
    }
    found
}

fn near(ctx: &Ctx<'_, '_>, range: f64, height: f64) -> Vec<Body> {
    let [x, y, z] = ctx.pos.map(|c| f64::from(c) + 0.5);
    ctx.world.view.bodies(
        [x - range, y - height, z - range],
        [x + range, y + height, z + range],
    )
}

fn cost_of(refresh: i32, count: usize) -> i32 {
    refresh.saturating_mul(i32::try_from(count).unwrap_or(i32::MAX))
}

const SUFFERING_RUNES: &[Rune] = &[
    rune(1, 0, 1, Fire),
    rune(-1, 0, 1, Fire),
    rune(1, 0, -1, Fire),
    rune(-1, 0, -1, Fire),
    rune(2, -1, 2, Fire),
    rune(2, -1, -2, Fire),
    rune(-2, -1, 2, Fire),
    rune(-2, -1, -2, Fire),
    rune(0, -1, 2, Earth),
    rune(2, -1, 0, Earth),
    rune(0, -1, -2, Earth),
    rune(-2, -1, 0, Earth),
    rune(-3, -1, -3, Dusk),
    rune(3, -1, -3, Dusk),
    rune(-3, -1, 3, Dusk),
    rune(3, -1, 3, Dusk),
    rune(2, -1, 4, Water),
    rune(4, -1, 2, Water),
    rune(-2, -1, 4, Water),
    rune(4, -1, -2, Water),
    rune(2, -1, -4, Water),
    rune(-4, -1, 2, Water),
    rune(-2, -1, -4, Water),
    rune(-4, -1, -2, Water),
    rune(1, 0, 4, Water),
    rune(4, 0, 1, Water),
    rune(1, 0, -4, Water),
    rune(-4, 0, 1, Water),
    rune(-1, 0, 4, Water),
    rune(4, 0, -1, Water),
    rune(-1, 0, -4, Water),
    rune(-4, 0, -1, Water),
    rune(4, 1, 0, Air),
    rune(0, 1, 4, Air),
    rune(-4, 1, 0, Air),
    rune(0, 1, -4, Air),
];

pub struct Suffering;

impl Ritual for Suffering {
    fn id(&self) -> &'static str {
        "ritual_suffering"
    }

    fn layout(&self) -> &'static [Rune] {
        SUFFERING_RUNES
    }

    fn activation_cost(&self) -> i32 {
        50_000
    }

    fn refresh_cost(&self) -> i32 {
        2
    }

    fn period(&self) -> u64 {
        25
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let Some(altar) = altar(ctx) else {
            return;
        };
        let potentia = ctx.drain_reagent(Reagent::Potentia.id(), 10, false);

        let height = if potentia { 20.5 } else { 10.5 };
        let mut bodies = near(ctx, 10.5, height);
        bodies.retain(|b| matches!(b.class, Class::Player | Class::Mob));

        let mut planned = 0;
        let mut offensa = ctx.drain_reagent(Reagent::Offensa.id(), 3, false);
        if ctx.essence() < cost_of(self.refresh_cost(), bodies.len()) {
            sicken_owner(ctx);
            return;
        }
        for body in &bodies {
            if body.class != Class::Mob || body.health <= 0.0 {
                continue;
            }
            offensa = offensa && ctx.drain_reagent(Reagent::Offensa.id(), 3, true);
            let tenebrae = ctx.drain_reagent(Reagent::Tenebrae.id(), planned + 5, false);
            let amount = 10 * if tenebrae { 2 } else { 1 } * if offensa { 2 } else { 1 };
            let mut then = vec![
                Act::Sacrifice {
                    pos: altar,
                    amount,
                    is_sacrifice: true,
                },
                Act::Lp {
                    owner: ctx.owner,
                    delta: -i64::from(self.refresh_cost()),
                },
            ];
            if tenebrae {
                planned += 5;
                then.push(Act::Reagent {
                    pos: ctx.pos,
                    id: Reagent::Tenebrae.id().into(),
                    amount: -5,
                });
            }
            ctx.world.act(Act::HurtThen {
                body: body.id,
                amount: if offensa { 2.0 } else { 1.0 },
                cause: "minecraft:out_of_world",
                then,
            });
        }
        if potentia {
            ctx.drain_reagent(Reagent::Potentia.id(), 10, true);
        }
    }
}

const FEATHERED_KNIFE_RUNES: &[Rune] = &[
    rune(1, 0, 0, Dusk),
    rune(-1, 0, 0, Dusk),
    rune(0, 0, 1, Dusk),
    rune(0, 0, -1, Dusk),
    rune(2, -1, 0, Water),
    rune(-2, -1, 0, Water),
    rune(0, -1, 2, Water),
    rune(0, -1, -2, Water),
    rune(1, -1, 1, Air),
    rune(1, -1, -1, Air),
    rune(-1, -1, 1, Air),
    rune(-1, -1, -1, Air),
    rune(4, -1, 2, Fire),
    rune(2, -1, 4, Fire),
    rune(-4, -1, 2, Fire),
    rune(2, -1, -4, Fire),
    rune(4, -1, -2, Fire),
    rune(-2, -1, 4, Fire),
    rune(-4, -1, -2, Fire),
    rune(-2, -1, -4, Fire),
    rune(4, 0, 2, Earth),
    rune(2, 0, 4, Earth),
    rune(-4, 0, 2, Earth),
    rune(2, 0, -4, Earth),
    rune(4, 0, -2, Earth),
    rune(-2, 0, 4, Earth),
    rune(-4, 0, -2, Earth),
    rune(-2, 0, -4, Earth),
    rune(4, 0, 3, Earth),
    rune(3, 0, 4, Earth),
    rune(-4, 0, 3, Earth),
    rune(3, 0, -4, Earth),
    rune(4, 0, -3, Earth),
    rune(-3, 0, 4, Earth),
    rune(-4, 0, -3, Earth),
    rune(-3, 0, -4, Earth),
    rune(3, 0, 3, Air),
    rune(3, 0, -3, Air),
    rune(-3, 0, 3, Air),
    rune(-3, 0, -3, Air),
];

pub struct FeatheredKnife;

impl Ritual for FeatheredKnife {
    fn id(&self) -> &'static str {
        "ritual_feathered_knife"
    }

    fn layout(&self) -> &'static [Rune] {
        FEATHERED_KNIFE_RUNES
    }

    fn activation_cost(&self) -> i32 {
        50_000
    }

    fn refresh_cost(&self) -> i32 {
        20
    }

    fn period(&self) -> u64 {
        10
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let potentia = ctx.drain_reagent(Reagent::Potentia.id(), 5, false);
        if !potentia && !ctx.world.tick.is_multiple_of(20) {
            return;
        }
        let Some(altar) = altar(ctx) else {
            return;
        };
        let reductus = ctx.drain_reagent(Reagent::Reductus.id(), 3, false);
        let (range, height) = if reductus { (8.0, 8.0) } else { (15.0, 20.0) };
        let mut players = near(ctx, range, height);
        players.retain(|b| b.class == Class::Player);
        if ctx.essence() < cost_of(self.refresh_cost(), players.len()) {
            sicken_owner(ctx);
            return;
        }
        let magicales = ctx.drain_reagent(Reagent::Magicales.id(), 2, false);
        let mut sanctus = ctx.drain_reagent(Reagent::Sanctus.id(), 5, false);
        let mut cut = 0;
        for player in &players {
            sanctus = sanctus && ctx.drain_reagent(Reagent::Sanctus.id(), 5, false);
            let threshold = if sanctus { 0.7 } else { 0.3 };
            if (magicales && player.owner != Some(ctx.owner))
                || player.health / player.max_health <= threshold
            {
                continue;
            }
            ctx.world.act(Act::SetHealth {
                body: player.id,
                health: player.health - 1.0,
            });
            ctx.world.act(Act::Sacrifice {
                pos: altar,
                amount: 100,
                is_sacrifice: false,
            });
            cut += 1;
            if sanctus {
                ctx.drain_reagent(Reagent::Sanctus.id(), 5, true);
            }
            if magicales {
                ctx.drain_reagent(Reagent::Magicales.id(), 2, true);
                break;
            }
        }
        if cut == 0 {
            return;
        }
        if reductus {
            ctx.drain_reagent(Reagent::Reductus.id(), 3, true);
        }
        if potentia {
            ctx.drain_reagent(Reagent::Potentia.id(), 5, true);
        }
        ctx.syphon(cost_of(self.refresh_cost(), cut));
    }
}

const ANIMAL_GROWTH_RUNES: &[Rune] = &[
    rune(0, 0, 2, Dusk),
    rune(2, 0, 0, Dusk),
    rune(0, 0, -2, Dusk),
    rune(-2, 0, 0, Dusk),
    rune(0, 0, 1, Water),
    rune(1, 0, 0, Water),
    rune(0, 0, -1, Water),
    rune(-1, 0, 0, Water),
    rune(1, 0, 2, Earth),
    rune(-1, 0, 2, Earth),
    rune(1, 0, -2, Earth),
    rune(-1, 0, -2, Earth),
    rune(2, 0, 1, Air),
    rune(2, 0, -1, Air),
    rune(-2, 0, 1, Air),
    rune(-2, 0, -1, Air),
];

fn breeding_foods(kind: &str) -> &'static [&'static str] {
    const SEEDS: &[&str] = &[
        "wheat_seeds",
        "melon_seeds",
        "pumpkin_seeds",
        "beetroot_seeds",
        "torchflower_seeds",
        "pitcher_pod",
    ];
    match kind.strip_prefix("minecraft:").unwrap_or_default() {
        "cow" | "mooshroom" | "sheep" | "goat" => &["wheat"],
        "pig" => &["carrot", "potato", "beetroot"],
        "chicken" => SEEDS,
        "horse" | "donkey" => &["golden_carrot", "golden_apple", "enchanted_golden_apple"],
        "llama" | "trader_llama" => &["hay_block"],
        "rabbit" => &["carrot", "golden_carrot", "dandelion"],
        "wolf" => &[
            "beef",
            "cooked_beef",
            "porkchop",
            "cooked_porkchop",
            "chicken",
            "cooked_chicken",
            "mutton",
            "cooked_mutton",
            "rabbit",
            "cooked_rabbit",
            "rotten_flesh",
        ],
        "cat" | "ocelot" => &["cod", "salmon"],
        "fox" => &["sweet_berries", "glow_berries"],
        "panda" => &["bamboo"],
        "bee" => &[
            "dandelion",
            "poppy",
            "blue_orchid",
            "allium",
            "azure_bluet",
            "red_tulip",
            "orange_tulip",
            "white_tulip",
            "pink_tulip",
            "oxeye_daisy",
            "cornflower",
            "lily_of_the_valley",
            "wither_rose",
            "torchflower",
            "sunflower",
            "lilac",
            "rose_bush",
            "peony",
        ],
        "turtle" => &["seagrass"],
        "axolotl" => &["tropical_fish_bucket"],
        "frog" => &["slime_ball"],
        "hoglin" => &["crimson_fungus"],
        "strider" => &["warped_fungus"],
        "camel" => &["cactus"],
        "sniffer" => &["torchflower_seeds"],
        "armadillo" => &["spider_eye"],
        _ => &[],
    }
}

pub struct AnimalGrowth;

impl Ritual for AnimalGrowth {
    fn id(&self) -> &'static str {
        "ritual_animal_growth"
    }

    fn layout(&self) -> &'static [Rune] {
        ANIMAL_GROWTH_RUNES
    }

    fn activation_cost(&self) -> i32 {
        10_000
    }

    fn refresh_cost(&self) -> i32 {
        2
    }

    fn period(&self) -> u64 {
        20
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let [x, y, z] = ctx.pos.map(f64::from);
        let mut animals = Vec::new();
        for body in ctx
            .world
            .view
            .bodies([x - 2.0, y + 1.0, z - 2.0], [x + 3.0, y + 3.0, z + 3.0])
        {
            if body.class != Class::Mob {
                continue;
            }
            if let Some(animal) = ctx.world.view.animal(body.id) {
                animals.push((body, animal));
            }
        }
        if ctx.essence() < cost_of(self.refresh_cost(), animals.len()) {
            sicken_owner(ctx);
        } else {
            let mut reductus = ctx.drain_reagent(Reagent::Reductus.id(), 1, false);
            let mut aged = 0;
            for (body, animal) in &mut animals {
                let age = if animal.age < 0 {
                    (animal.age + 100).min(0)
                } else {
                    reductus = reductus && ctx.drain_reagent(Reagent::Reductus.id(), 1, false);
                    if !reductus || animal.in_love.is_none() || animal.age == 0 {
                        continue;
                    }
                    ctx.drain_reagent(Reagent::Reductus.id(), 1, true);
                    (animal.age - 40).max(0)
                };
                animal.age = age;
                ctx.world.act(Act::SetAge { body: body.id, age });
                aged += 1;
            }
            ctx.syphon(cost_of(self.refresh_cost(), aged));
        }
        if !ctx.drain_reagent(Reagent::Virtus.id(), 10, false) || ctx.essence() < BREEDING_COST {
            return;
        }
        let above = [ctx.pos[0], ctx.pos[1] + 1, ctx.pos[2]];
        let below = [ctx.pos[0], ctx.pos[1] - 1, ctx.pos[2]];
        let found = [above, below]
            .into_iter()
            .find_map(|at| ctx.world.view.inventory(at).map(|slots| (at, slots)));
        let Some((pos, mut slots)) = found else {
            return;
        };
        for (body, animal) in &animals {
            if animal.age != 0 || animal.in_love != Some(0) {
                continue;
            }
            let foods = breeding_foods(&body.kind);
            for (slot, held) in (0u32..).zip(slots.iter_mut()) {
                let Some(stack) = held else {
                    continue;
                };
                let eats = stack
                    .item_id
                    .strip_prefix("minecraft:")
                    .is_some_and(|id| foods.contains(&id));
                if !eats || stack.count == 0 {
                    continue;
                }
                stack.count -= 1;
                ctx.world.act(Act::TakeItem {
                    pos,
                    slot,
                    count: 1,
                });
                ctx.world.act(Act::Breed { body: body.id });

                ctx.drain_reagent(Reagent::Virtus.id(), 10, true);
                ctx.syphon(BREEDING_COST);
                break;
            }
        }
    }
}

const BREEDING_COST: i32 = 50;

const SUPPRESSION_RUNES: &[Rune] = &[
    rune(2, 0, 2, Water),
    rune(2, 0, -2, Water),
    rune(-2, 0, 2, Water),
    rune(-2, 0, -2, Water),
    rune(-2, 0, -1, Air),
    rune(-1, 0, -2, Air),
    rune(-2, 0, 1, Air),
    rune(1, 0, -2, Air),
    rune(2, 0, 1, Air),
    rune(1, 0, 2, Air),
    rune(2, 0, -1, Air),
    rune(-1, 0, 2, Air),
];

pub struct Suppression;

fn in_ball(offset: Pos, radius: i32) -> bool {
    let across = 2 * radius + 1;
    across > 0 && 4 * offset.iter().map(|c| c * c).sum::<i32>() < across * across
}

impl Ritual for Suppression {
    fn id(&self) -> &'static str {
        "ritual_supression"
    }

    fn layout(&self) -> &'static [Rune] {
        SUPPRESSION_RUNES
    }

    fn activation_cost(&self) -> i32 {
        10_000
    }

    fn refresh_cost(&self) -> i32 {
        2
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let aquasalus = ctx.drain_reagent(Reagent::Aquasalus.id(), 15, false);
        let aether = ctx.drain_reagent(Reagent::Aether.id(), 15, false);
        let full: i32 = match (aether, aquasalus) {
            (true, true) => 30,
            (true, false) => 20,
            (false, true) => 15,
            (false, false) => 10,
        };
        let layer = (ctx.world.tick % (2 * full as u64 + 1)) as i32 - full;
        let growing = ctx.stone.var1 <= full;
        let radius = if growing { ctx.stone.var1 } else { full };
        if growing {
            ctx.stone.var1 += 1;
        }
        if ctx.essence() < self.refresh_cost() {
            sicken_owner(ctx);
            return;
        }
        let mut cells = Vec::new();
        for x in -radius..=radius {
            for z in -radius..=radius {
                if in_ball([x, layer, z], radius) {
                    cells.push([x, layer, z]);
                }
            }
        }
        if growing {
            for y in (-radius..=radius).filter(|y| *y != layer) {
                for x in -radius..=radius {
                    for z in -radius..=radius {
                        let at = [x, y, z];
                        if in_ball(at, radius) && !in_ball(at, radius - 1) {
                            cells.push(at);
                        }
                    }
                }
            }
        }
        for offset in cells {
            if !ctx.world.budget.spend_cell() {
                break;
            }
            let pos = std::array::from_fn(|a| ctx.pos[a] + offset[a]);

            let held = ctx.world.view.block(pos).is_some_and(|c| {
                c.id == "blood_rust:spectral_container"
                    || (c.fluid
                        && c.state.contains_key("level")
                        && !c.state.contains_key("waterlogged"))
            });
            if held {
                ctx.world.act(Act::Contain {
                    pos,
                    ticks: 3 * full,
                });
            }
        }
        ctx.syphon(self.refresh_cost());
        if ctx.world.tick.is_multiple_of(100) {
            ctx.drain_reagent(Reagent::Aquasalus.id(), 15, true);
            ctx.drain_reagent(Reagent::Aether.id(), 15, true);
        }
    }
}
