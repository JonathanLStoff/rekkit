use super::{fan, fizz, Throw};
use crate::spell::block_of;
use crate::spell::impact::simple_shot::Shot;
use crate::spell::paradigm::Caster;
use crate::world::{Act, Body, Class, World};

pub const ENERGY: [u32; 4] = [100, 300, 400, 100];

const AIR: &str = "minecraft:air";
const FIRE: &str = "minecraft:fire";

fn living(body: &Body) -> bool {
    matches!(body.class, Class::Player | Class::Mob)
}

pub fn offensive_ranged(caster: &Caster, world: &mut World<'_>) -> Vec<Throw> {
    fizz(caster, world);
    vec![Throw::ahead(Shot::Fire { damage: 7 })]
}

pub fn offensive_melee(caster: &Caster, world: &mut World<'_>) -> Vec<Throw> {
    fizz(caster, world);
    fan(Shot::Fire { damage: 8 }, -1..=1, -1..=1, 10.0, 10.0, 2)
}

pub fn defensive(caster: &Caster, world: &mut World<'_>) {
    fizz(caster, world);
    let [x, y, z] = caster.at;
    let bodies = world
        .view
        .bodies([x - 2.0, y - 2.0, z - 2.0], [x + 3.0, y + 4.0, z + 3.0]);
    for body in bodies.iter().filter(|b| b.id != caster.body && living(b)) {
        world.act(Act::Ignite {
            body: body.id,
            seconds: 100,
        });
        world.act(Act::Hurt {
            body: body.id,
            amount: 2.0,
            cause: "in_fire",
            by: None,
        });
    }
}

pub fn environmental(caster: &Caster, world: &mut World<'_>) {
    fizz(caster, world);
    let [x, y, z] = block_of(caster.at);
    let min = [x - 1, y - 1, z - 1];
    let max = [x + 1, y + 1, z + 1];
    for (pos, cell) in world.cells_in(min, max, min).cells {
        if cell.id == AIR && world.view.random() < 0.8 {
            world.set(pos, FIRE);
        }
    }
}
