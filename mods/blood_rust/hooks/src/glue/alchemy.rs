use blood_rust::alchemy::machine::{self, Branch, OUTPUT, SLOTS};
use blood_rust::alchemy::recipe::{self, Craft, Recipe, craft_tick};
use blood_rust::alchemy::recipes;
use mod_api::*;
use rekkit_core::inventory::ItemStack as CoreStack;
use rekkit_hooks::Game;
use rekkit_hooks::{bridge, component_text};

use super::{flask, network, registry};

const CHEMISTRY: &str = "blood_rust:alchemic_chemistry_set";
const FLASK: &str = "blood_rust:potion_flask";
const BLANK_SLATE: &str = "blood_rust:blank_slate";
const COMBINATION: &str = "blood_rust:combinational_catalyst";
const POTION: &str = "minecraft:potion";

const WATER: &str = "blood_rust:water_bottle";

pub(super) fn table() -> &'static [Recipe] {
    static TABLE: std::sync::OnceLock<Vec<Recipe>> = std::sync::OnceLock::new();
    TABLE.get_or_init(recipes::table)
}

fn int(nbt: &Compound, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(v)) => *v,
        _ => 0,
    }
}

fn put_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

fn is_water_bottle(stack: &CoreStack) -> bool {
    if stack.item_id != POTION {
        return false;
    }
    let Some(components) = stack.extra.as_deref().and_then(component_text::read) else {
        return false;
    };
    let Some(Tag::Compound(contents)) = components.get(&"minecraft:potion_contents".into()) else {
        return false;
    };
    let plain = matches!(
        contents.get(&"potion".into()),
        Some(Tag::String(id)) if id.to_string().ok().as_deref() == Some("minecraft:water")
    );
    let no_effects = !matches!(
        contents.get(&"custom_effects".into()),
        Some(Tag::List(effects)) if !effects.is_empty()
    );
    plain && no_effects
}

fn to_rules(game: &Game, slot: &ItemStack) -> CoreStack {
    let mut stack = bridge::stack(&game.stack(slot));
    if is_water_bottle(&stack) {
        stack.item_id = WATER.into();
        stack.max_stack_size = 1;
    }
    stack
}

fn to_engine(game: &Game, stack: &CoreStack) -> Option<ItemStack> {
    if stack.item_id != WATER {
        return game.engine(&bridge::engine_stack(stack));
    }
    let mut contents = Compound::default();
    contents.insert("potion".into(), Tag::String("minecraft:water".into()));
    let mut components = Compound::default();
    components.insert("minecraft:potion_contents".into(), Tag::Compound(contents));
    let mut bottle = CoreStack::new(POTION, stack.count);
    bottle.extra = component_text::write(&components);
    game.engine(&bridge::engine_stack(&bottle))
}

fn emptied(stack: &CoreStack) -> Option<CoreStack> {
    matches!(
        stack.item_id.as_str(),
        "minecraft:water_bucket" | "minecraft:lava_bucket"
    )
    .then(|| CoreStack::new("minecraft:bucket", 1))
}

fn spend(game: &Game, items: &mut [Option<ItemStack>], at: usize) {
    let Some(stack) = items[at].as_ref() else {
        return;
    };
    let mut rules = bridge::stack(&game.stack(stack));
    if let Some(bucket) = emptied(&rules) {
        items[at] = game.engine(&bridge::engine_stack(&bucket));
        return;
    }
    rules.count = rules.count.saturating_sub(1);
    if rules.count == 0 {
        items[at] = None;
    } else if let Some(next) = game.engine(&bridge::engine_stack(&rules)) {
        items[at] = Some(next);
    }
}

fn carry(
    items: &[Option<ItemStack>],
    at: usize,
    flask: &blood_rust::flask::Flask,
) -> Option<ItemStack> {
    let mut stack = items[at].clone()?;
    flask::write(&mut stack, flask);
    Some(stack)
}

fn roll(game: &mut Game) -> f32 {
    let level = game.level;
    let roll = level.with_random(game.host, |random| random.next_int_bound(100));
    roll.and_then(Result::ok).map_or(0, i32::unsigned_abs) as f32 / 100.0
}

fn potion_tick(
    game: &mut Game,
    craft: &mut Craft,
    branch: Branch,
    items: &mut [Option<ItemStack>],
    core: &[Option<CoreStack>; SLOTS],
) -> (bool, bool) {
    if core[OUTPUT].is_some() {
        return (false, false);
    }
    let find = |pick: &dyn Fn(&str) -> bool| {
        (1..OUTPUT).find(|&i| core[i].as_ref().is_some_and(|s| pick(s.item_id.as_str())))
    };
    let name_of = |at: usize| {
        core[at]
            .as_ref()
            .map(|s| s.item_id.to_string())
            .unwrap_or_default()
    };
    let Some(flask_at) = find(&|s| s == FLASK) else {
        return (false, false);
    };
    let Some(stack) = items[flask_at].as_ref() else {
        return (false, false);
    };
    let before = flask::read(stack);

    if branch == Branch::Combine && before.combine().is_none() {
        return (false, false);
    }
    craft.progress += 1;
    if !machine::done(craft.progress) {
        return (false, false);
    }
    craft.progress = 0;

    let (spent, output, lost): (Vec<usize>, Option<ItemStack>, bool) = match branch {
        Branch::Concentrate(_) | Branch::Lengthen(_) => {
            let (Some(ing), Some(catalyst)) = (
                find(&|s| blood_rust::flask::ingredient(s).is_some()),
                find(&|s| machine::catalyst(s).is_some()),
            ) else {
                return (false, false);
            };
            let next =
                machine::potion_result(branch, &before, &name_of(ing), &name_of(catalyst), 0.0);
            (
                vec![ing, catalyst],
                next.and_then(|f| carry(items, flask_at, &f)),
                false,
            )
        }
        Branch::Bind => {
            let (Some(ing), Some(agent)) = (
                find(&|s| blood_rust::flask::ingredient(s).is_some()),
                find(&|s| machine::bind_chance(s, 0).is_some()),
            ) else {
                return (false, false);
            };
            let success = roll(game);
            let next =
                machine::potion_result(branch, &before, &name_of(ing), &name_of(agent), success);
            let lost = next.is_none();
            (
                vec![ing, agent],
                next.and_then(|f| carry(items, flask_at, &f)),
                lost,
            )
        }
        Branch::Throw => {
            let Some(slate) = find(&|s| s == BLANK_SLATE) else {
                return (false, false);
            };
            let next = machine::potion_result(branch, &before, "", "", 0.0);
            (
                vec![slate],
                next.and_then(|f| carry(items, flask_at, &f)),
                false,
            )
        }
        Branch::Fill => {
            let Some(agent) = find(&|s| machine::fill_amount(s, 0, 0.0).is_some()) else {
                return (false, false);
            };
            let amount =
                machine::fill_amount(&name_of(agent), before.effects.len() as i32, roll(game))
                    .unwrap_or(0);
            let mut out = items[flask_at].clone();
            if let Some(stack) = out.as_mut() {
                stack.set_damage((stack.damage() as i32 - amount).max(0) as u32);
            }
            (vec![agent], out, false)
        }
        Branch::Combine => {
            let Some(catalyst) = find(&|s| s == COMBINATION) else {
                return (false, false);
            };
            let next = machine::potion_result(branch, &before, "", "", 0.0);
            (
                vec![catalyst],
                next.and_then(|f| carry(items, flask_at, &f)),
                false,
            )
        }
        _ => return (false, false),
    };

    spend(game, items, flask_at);
    for at in spent {
        spend(game, items, at);
    }
    items[OUTPUT] = output;
    (true, lost)
}

struct ChemistryBlock;

#[mod_api::horizon_part]
impl BlockPart for ChemistryBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for ChemistryBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        if game.native_block(pos) != CHEMISTRY {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        let before = event.entity.nbt.clone();
        let mut nbt = before.clone();
        let mut craft = Craft {
            progress: int(&nbt, "Progress").max(0) as u32,
            amount_used: int(&nbt, "AmountUsed").max(0) as u32,
        };
        let acceleration = int(&nbt, "Acceleration").saturating_sub(1).max(0);

        event.entity.items.resize(SLOTS, None);
        let engine = event.entity.items.clone();
        let mut core: [Option<CoreStack>; SLOTS] =
            std::array::from_fn(|i| engine[i].as_ref().map(|slot| to_rules(&game, slot)));
        let core_before = core.clone();

        let orb_tier = core[0].as_ref().and_then(|s| registry::tier_of(&s.item_id));
        let owner = engine[0].as_ref().and_then(network::owner_of);

        let mut slot_changed = false;
        let mut exploded = false;
        match machine::branch(&core) {
            Branch::Recipe => {
                let mut inputs: [Option<CoreStack>; 5] =
                    std::array::from_fn(|i| core[i + 1].clone());
                let mut output = core[OUTPUT].clone();
                let found = recipe::find(table(), orb_tier, &inputs);
                network::update(|net| {
                    craft_tick(
                        &mut craft,
                        found,
                        acceleration as u32,
                        &mut inputs,
                        &mut output,
                        emptied,
                        |cost| owner.as_ref().is_some_and(|b| net.syphon(b.owner, cost)),
                    );
                });
                for (i, slot) in inputs.into_iter().enumerate() {
                    core[i + 1] = slot;
                }
                core[OUTPUT] = output;
            }
            Branch::Nothing => {}
            branch => {
                let (changed, lost) = potion_tick(
                    &mut game,
                    &mut craft,
                    branch,
                    &mut event.entity.items,
                    &core,
                );
                slot_changed = changed;
                exploded = lost;
            }
        }

        put_int(&mut nbt, "Progress", craft.progress as i32);
        put_int(&mut nbt, "AmountUsed", craft.amount_used as i32);
        put_int(&mut nbt, "Acceleration", acceleration);

        for i in 0..SLOTS {
            if core[i] == core_before[i] {
                continue;
            }
            let next = core[i].as_ref().map(|c| to_engine(&game, c));
            match next {
                Some(Some(stack)) => event.entity.items[i] = Some(stack),
                None => event.entity.items[i] = None,
                Some(None) => continue,
            }
            slot_changed = true;
        }

        if nbt == before && !slot_changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        } else {
            event.entity.nbt = nbt;
            *event.reply = BlockEntityTickReply::Changed;
        }

        if exploded {
            let level = game.level;
            let center = [
                f64::from(pos[0]) + 0.5,
                f64::from(pos[1]) + 1.0,
                f64::from(pos[2]) + 0.5,
            ];
            let _ = level.explode(
                game.host,
                None,
                center,
                2.0,
                false,
                ExplosionInteraction::None,
                ExplosionSettings::default(),
            );
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(CHEMISTRY);
    let entity = r
        .block_entity_type("alchemic_chemistry_set")
        .blocks(&["alchemic_chemistry_set"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, ChemistryBlock) {
        log::error!("{CHEMISTRY}: {error:?}");
    }
    if let Err(error) = r.block_entity_part(&entity, super::alchemy_screen::ChemistryBlock) {
        log::error!("{CHEMISTRY}: {error:?}");
    }

    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            faces: std::array::from_fn(|side| {
                if side == 0 {
                    vec![OUTPUT]
                } else {
                    (0..OUTPUT).collect()
                }
            }),
            inputs: (0..OUTPUT).collect(),
            outputs: vec![OUTPUT],
            menu: Some(CHEMISTRY.into()),
        },
    );
}
