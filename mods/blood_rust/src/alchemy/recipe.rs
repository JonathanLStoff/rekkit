use rekkit_core::inventory::ItemStack;

pub const ANY_DAMAGE: u16 = 32767;

pub const PROGRESS_NEEDED: u32 = 100;

pub const INPUT_SLOTS: usize = 5;

#[derive(Debug, Clone)]
pub struct Recipe {
    pub output: ItemStack,
    pub amount_needed: u32,
    pub tier: u8,
    pub inputs: [Option<ItemStack>; INPUT_SLOTS],
}

impl Recipe {
    pub fn new(
        output: ItemStack,
        amount_needed: u32,
        tier: u8,
        inputs: &[Option<ItemStack>],
    ) -> Self {
        let mut slots: [Option<ItemStack>; INPUT_SLOTS] = Default::default();
        for (slot, input) in slots.iter_mut().zip(inputs) {
            *slot = input.clone();
        }
        Self {
            output,
            amount_needed,
            tier,
            inputs: slots,
        }
    }

    pub fn matches(&self, orb: Option<u8>, inputs: &[Option<ItemStack>; INPUT_SLOTS]) -> bool {
        match orb {
            Some(level) if level >= self.tier => {}
            _ => return false,
        }
        let mut taken = [false; INPUT_SLOTS];
        for want in self.inputs.iter().flatten() {
            let free = (0..INPUT_SLOTS).find(|&j| {
                !taken[j]
                    && inputs[j]
                        .as_ref()
                        .is_some_and(|have| same_input(have, want))
            });
            match free {
                Some(j) => taken[j] = true,
                None => return false,
            }
        }
        true
    }
}

fn same_input(have: &ItemStack, want: &ItemStack) -> bool {
    let wool = want.item_id == "minecraft:wool"
        && have.item_id.starts_with("minecraft:")
        && have.item_id.ends_with("_wool");
    (wool || have.item_id == want.item_id)
        && (want.damage == ANY_DAMAGE || have.damage == want.damage)
}

pub fn find<'a>(
    recipes: &'a [Recipe],
    orb: Option<u8>,
    inputs: &[Option<ItemStack>; INPUT_SLOTS],
) -> Option<&'a Recipe> {
    recipes.iter().find(|recipe| recipe.matches(orb, inputs))
}

pub fn consume(
    recipe: &Recipe,
    inputs: &mut [Option<ItemStack>; INPUT_SLOTS],
    container: impl Fn(&ItemStack) -> Option<ItemStack>,
) {
    let mut taken = [false; INPUT_SLOTS];
    for want in recipe.inputs.iter().flatten() {
        let Some(j) = (0..INPUT_SLOTS).find(|&j| {
            !taken[j]
                && inputs[j]
                    .as_ref()
                    .is_some_and(|have| same_input(have, want))
        }) else {
            continue;
        };
        taken[j] = true;
        match inputs[j].as_ref().and_then(&container) {
            Some(back) => inputs[j] = Some(back),
            None => {
                if let Some(have) = inputs[j].as_mut() {
                    have.count = have.count.saturating_sub(1);
                    if have.count == 0 {
                        inputs[j] = None;
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Craft {
    pub progress: u32,
    pub amount_used: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Idle,

    Blocked,

    Stalled,

    Advanced,

    Crafted,
}

pub fn speed(acceleration_time: u32) -> u32 {
    if acceleration_time > 0 {
        5
    } else {
        1
    }
}

pub fn craft_tick(
    craft: &mut Craft,
    recipe: Option<&Recipe>,
    acceleration_time: u32,
    inputs: &mut [Option<ItemStack>; INPUT_SLOTS],
    output: &mut Option<ItemStack>,
    container: impl Fn(&ItemStack) -> Option<ItemStack>,
    pay: impl FnOnce(i32) -> bool,
) -> Step {
    let Some(recipe) = recipe else {
        craft.progress = 0;
        return Step::Idle;
    };
    if craft.progress == 0 {
        craft.amount_used = recipe.amount_needed;
    }

    let mut result = recipe.output.clone();
    match output {
        None => {}
        Some(current)
            if current.item_id == result.item_id
                && result.count <= current.max_stack_size.saturating_sub(current.count) => {}
        Some(_) => return Step::Blocked,
    }

    let step = speed(acceleration_time);
    let cost = i32::try_from(craft.amount_used.saturating_mul(step)).unwrap_or(i32::MAX);
    if !pay(cost) {
        return Step::Stalled;
    }
    craft.progress += step;
    if craft.progress < PROGRESS_NEEDED {
        return Step::Advanced;
    }

    craft.progress = 0;
    consume(recipe, inputs, container);
    result.count += output.take().map_or(0, |current| current.count);
    *output = Some(result);
    Step::Crafted
}
