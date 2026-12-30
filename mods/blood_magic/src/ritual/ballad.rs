use std::sync::OnceLock;

use rekkit_core::inventory::ItemStack;

use super::world::nausea;
use super::{Ctx, Ritual, Rune};
use crate::alchemy::recipe::{Recipe, ANY_DAMAGE};
use crate::alchemy::recipes;
use crate::reagent::Reagent;
use crate::world::{Act, Pos, Slot};

const ALTAR: &str = "blood_magic:blood_altar";
const TABLE: &str = "blood_magic:alchemic_chemistry_set";

const OUTPUT: usize = 6;

const SIDES: [[[i32; 2]; 4]; 4] = [
    [[0, -1], [0, 1], [1, 0], [-1, 0]],
    [[0, 1], [0, -1], [1, 0], [-1, 0]],
    [[1, 0], [-1, 0], [0, -1], [0, 1]],
    [[-1, 0], [1, 0], [0, -1], [0, 1]],
];

const LAYOUT: &[Rune] = runes![
    (1, 0, 1, Dusk),
    (1, 0, -1, Dusk),
    (-1, 0, -1, Dusk),
    (-1, 0, 1, Dusk),
    (2, 0, 2, Water),
    (2, 0, -2, Water),
    (-2, 0, -2, Water),
    (-2, 0, 2, Water),
    (-3, 0, -2, Fire),
    (-2, 0, -3, Fire),
    (-3, 0, 2, Fire),
    (-2, 0, 3, Fire),
    (3, 0, -2, Fire),
    (2, 0, -3, Fire),
    (3, 0, 2, Fire),
    (2, 0, 3, Fire),
];

pub struct Ballad;

impl Ritual for Ballad {
    fn id(&self) -> &'static str {
        "ritual_ballad_of_alchemy"
    }

    fn layout(&self) -> &'static [Rune] {
        LAYOUT
    }

    fn activation_cost(&self) -> i32 {
        20_000
    }

    fn refresh_cost(&self) -> i32 {
        10
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        if ctx.essence() < self.refresh_cost() * 6 {
            nausea(ctx);
            return;
        }
        let potentia = Reagent::Potentia.id();
        let has_potentia = ctx.drain_reagent(potentia, 2, false);
        let [x, y, z] = ctx.pos;
        let is = |ctx: &Ctx<'_, '_>, pos: Pos, id: &str| {
            ctx.world.view.block(pos).is_some_and(|c| c.id == id)
        };
        let altar = [x, y + 1, z];
        if !is(ctx, altar, ALTAR) {
            return;
        }
        let Some(recipe) = ctx
            .world
            .view
            .inventory(altar)
            .and_then(|slots| slots.into_iter().next().flatten())
            .and_then(|target| recipe_for(&target))
        else {
            return;
        };
        let around = |[dx, dz]: [i32; 2]| [x + dx, y, z + dz];
        let Some([table, out, in1, in2]) = SIDES
            .iter()
            .map(|side| side.map(around))
            .find(|side| is(ctx, side[0], TABLE))
        else {
            return;
        };
        let Some(mut alch) = ctx.world.view.inventory(table) else {
            return;
        };
        alch.resize(OUTPUT + 1, None);
        if has_potentia {
            ctx.world.act(Act::Accelerate {
                pos: table,
                ticks: 5,
            });
            if ctx.world.view.table_working(table) {
                ctx.drain_reagent(potentia, 2, true);
            }
        }
        let chest = |ctx: &mut Ctx<'_, '_>, pos: Pos| {
            (!is(ctx, pos, TABLE))
                .then(|| ctx.world.view.inventory(pos))
                .flatten()
        };
        let mut moved = 0;
        if let Some(mut output) = chest(ctx, out) {
            for slot in [OUTPUT, 1, 2, 3, 4, 5] {
                let Some(stack) = alch[slot].as_ref() else {
                    continue;
                };
                let wanted = slot != OUTPUT
                    && recipe.inputs[slot - 1]
                        .as_ref()
                        .is_some_and(|want| fits(want, stack));
                if wanted {
                    continue;
                }
                if let Some(to_slot) = stash(&mut output, stack) {
                    moved += i32::from(ctx.world.act(Act::MoveOne {
                        from: table,
                        from_slot: slot as u32,
                        to: out,
                        to_slot,
                    }));
                }
            }
        }
        if ctx.world.tick.is_multiple_of(10) {
            for from in [in1, in2] {
                if moved > 0 {
                    break;
                }
                let Some(mut input) = chest(ctx, from) else {
                    continue;
                };
                for (i, want) in recipe.inputs.iter().enumerate() {
                    let Some(want) = want.as_ref().filter(|_| alch[i + 1].is_none()) else {
                        continue;
                    };
                    let found = input.iter().enumerate().find_map(|(j, slot)| {
                        let stack = slot.as_ref().filter(|s| s.count > 0 && fits(want, s))?;
                        Some((j, stack.clone()))
                    });
                    let Some((j, mut stack)) = found else {
                        continue;
                    };
                    moved += i32::from(ctx.world.act(Act::MoveOne {
                        from,
                        from_slot: j as u32,
                        to: table,
                        to_slot: i as u32 + 1,
                    }));
                    stack.count -= 1;
                    input[j] = (stack.count > 0).then(|| stack.clone());
                    stack.count = 1;
                    alch[i + 1] = Some(stack);
                }
            }
        }
        if moved > 0 {
            ctx.syphon(self.refresh_cost() * moved);
        }
    }
}

fn recipe_for(target: &ItemStack) -> Option<&'static Recipe> {
    static TABLE: OnceLock<Vec<Recipe>> = OnceLock::new();
    TABLE
        .get_or_init(recipes::table)
        .iter()
        .find(|r| r.output.item_id == target.item_id && r.output.damage == target.damage)
}

fn fits(want: &ItemStack, stack: &ItemStack) -> bool {
    want.item_id == stack.item_id && (want.damage == ANY_DAMAGE || want.damage == stack.damage)
}

fn stash(chest: &mut [Slot], stack: &ItemStack) -> Option<u32> {
    let at = chest.iter().position(|slot| {
        slot.as_ref().is_none_or(|held| {
            held.item_id == stack.item_id
                && held.damage == stack.damage
                && held.extra == stack.extra
                && held.count < held.max_stack_size
        })
    })?;
    match &mut chest[at] {
        Some(held) => held.count += 1,
        empty => {
            let mut one = stack.clone();
            one.count = 1;
            *empty = Some(one);
        }
    }
    Some(at as u32)
}
