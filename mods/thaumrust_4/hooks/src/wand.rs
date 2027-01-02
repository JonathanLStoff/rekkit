use crate::stack;
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};
use std::collections::HashMap;
use tc::aspect::{AspectList, find, shown_name};
use tc::wand::{Discount, VIS, Wand};

const ITEM: &str = "thaumrust_4:wand";
const THAUMONOMICON: &str = "thaumrust_4:thaumonomicon";
const CARRIED: [usize; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 40];
const WORN: &[(usize, &str, f64, f64)] = &[
    (39, "thaumrust_4:goggles_of_revealing", 0.05, 0.05),
    (39, "thaumrust_4:void_robe_hood", 0.05, 0.05),
    (38, "thaumrust_4:void_robe_robe", 0.05, 0.05),
    (37, "thaumrust_4:void_robe_leggings", 0.05, 0.05),
    (38, "thaumrust_4:thaumostatic_harness", 0.02, 0.05),
    (38, "thaumrust_4:robe_chestplate", 0.02, 0.02),
    (37, "thaumrust_4:robe_leggings", 0.02, 0.02),
    (36, "thaumrust_4:robe_boots", 0.01, 0.01),
    (36, "thaumrust_4:crimson_boots", 0.01, 0.01),
];
const PRIMALS: [&str; 6] = ["aer", "terra", "ignis", "aqua", "ordo", "perditio"];
const GREY: u32 = 0xFF_AAAAAA;

fn game<'a>(host: &'a mut dyn ServerHost, player: u128) -> Option<Game<'a>> {
    Some(Game::new(host)?.with_player(player, None))
}

fn carried(game: &mut Game<'_>) -> Option<(usize, ItemStack)> {
    let hand = game.main_hand();
    let wands: Vec<_> = CARRIED
        .into_iter()
        .filter_map(|slot| Some((slot, game.slot(slot)?)))
        .filter(|(_, stack)| stack.item == ITEM)
        .collect();
    let (slot, stack) = wands
        .iter()
        .find(|(_, stack)| Some(stack) == hand.as_ref())
        .or(wands.first())?;
    game.engine(stack).map(|s| (*slot, s))
}

fn capitalise(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

fn kind(wand: &Wand) -> &'static str {
    if wand.rod_data().is_some_and(|r| r.staff) {
        "staff"
    } else if wand.sceptre {
        "sceptre"
    } else {
        "wand"
    }
}

fn label(wand: &Wand) -> String {
    let rod = match wand.rod.as_str() {
        "wood" => "Wooden".to_owned(),
        other => capitalise(other.split('_').next().unwrap_or(other)),
    };
    format!(
        "{} Capped {rod} {}",
        capitalise(&wand.cap),
        capitalise(kind(wand))
    )
}

pub(crate) fn dress(stack: &mut ItemStack, wand: &Wand) {
    let focus = wand.focus.as_ref().map_or("none", |f| f.kind.id());
    let strings = [wand.cap.as_str(), wand.rod.as_str(), focus, kind(wand)];
    let mut data = Compound::default();
    data.insert(
        "strings".into(),
        Tag::List(strings.iter().map(|s| Tag::String((*s).into())).collect()),
    );
    let mut patch = Compound::default();
    patch.insert("minecraft:custom_model_data".into(), Tag::Compound(data));
    if let Err(error) = stack.apply_components(&patch) {
        log::error!("a wand's look could not be written: {error:?}");
    }
    let name = label(wand);
    bridge::set_custom_data(
        stack,
        &HashMap::<String, String>::new(),
        Some(name.as_str()),
    );
}

pub fn held(host: &mut dyn ServerHost, player: u128) -> Option<Wand> {
    let mut game = game(host, player)?;
    let (_, stack) = carried(&mut game)?;
    stack::read(&stack, "wand")
}

pub fn store(host: &mut dyn ServerHost, player: u128, wand: &Wand) -> bool {
    let Some(mut game) = game(host, player) else {
        return false;
    };
    let Some((slot, mut stack)) = carried(&mut game) else {
        return false;
    };
    stack::write(&mut stack, "wand", wand);
    dress(&mut stack, wand);
    let new = game.stack(&stack);
    game.set_slot(slot, Some(&new));
    true
}

pub fn discount(host: &mut dyn ServerHost, player: u128) -> Discount {
    let mut total = Discount::default();
    let Some(mut game) = game(host, player) else {
        return total;
    };
    for &(slot, id, other, aer) in WORN {
        if game.slot(slot).is_some_and(|stack| stack.item == id) {
            total.other += other;
            total.aer += aer;
        }
    }
    total
}

pub fn pay(host: &mut dyn ServerHost, player: u128, cost: &AspectList) -> bool {
    let Some(mut wand) = held(host, player) else {
        return false;
    };
    let discount = discount(host, player);
    wand.pay(cost, discount) && store(host, player, &wand)
}

pub fn pay_whole(host: &mut dyn ServerHost, player: u128, cost: &AspectList) -> bool {
    let mut exact = AspectList::new();
    for (tag, amount) in cost.iter() {
        exact.add(tag, amount * VIS);
    }
    pay(host, player, &exact)
}

pub fn tick(host: &mut dyn ServerHost, player: u128) {
    crate::focus::hold_tick(host, player);
    let Some(mut game) = game(host, player) else {
        return;
    };
    let time = game.game_time() as u64;
    let Some((slot, mut stack)) = carried(&mut game) else {
        return;
    };
    let Some(mut wand) = stack::read::<Wand>(&stack, "wand") else {
        return;
    };
    if wand.refill_step(time) {
        stack::write(&mut stack, "wand", &wand);
        let new = game.stack(&stack);
        game.set_slot(slot, Some(&new));
    }
}

pub fn right_click_block(host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    let (pos, player) = (event.click.pos, event.click.player);
    let Some(held) = event.click.stack else {
        return;
    };
    let Some(mut game) = Game::new(host).map(|game| game.with_player(player, Some(held))) else {
        return;
    };
    if game.stack(held).item != ITEM {
        return;
    }
    match game.native_block(pos).as_str() {
        "minecraft:cauldron" => {
            game.set_block(pos, "thaumrust_4:crucible");
        }
        "minecraft:bookshelf" => {
            if stack::read::<Wand>(held, "wand").is_some_and(|wand| wand.focus.is_some()) {
                return;
            }
            game.set_block(pos, "minecraft:air");
            game.pop_resource(
                pos,
                Stack {
                    item: THAUMONOMICON.into(),
                    count: 1,
                    damage: 0,
                    extra: None,
                },
            );
        }
        _ => {
            drop(game);
            crate::device::infernal_furnace::form(host, player, pos);
            crate::essentia::thaumatorium::form(host, player, pos);
            crate::essentia::advanced_furnace::form(host, player, pos);
            crate::device::ward::uncover(host, pos, player);
        }
    }
}

pub fn tooltip(_host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let Some(wand) = stack::read::<Wand>(event.stack, "wand") else {
        return;
    };
    for tag in PRIMALS {
        let amount = wand.vis[PRIMALS.iter().position(|p| *p == tag).unwrap_or(0)] / 100;
        let colour = find(tag).map_or(GREY, |a| a.colour | 0xFF00_0000);
        event.lines.push((
            Text::literal(format!("{}: {amount}", shown_name(tag))),
            colour,
        ));
    }
    let discount = wand.cap_data().map_or(1.0, |c| c.discount);
    event.lines.push((
        Text::literal(format!("Cap discount: {:+.0}%", (1.0 - discount) * 100.0)),
        GREY,
    ));
    event.lines.push((
        Text::literal(format!("Capacity: {} per aspect", wand.capacity() / 100)),
        GREY,
    ));
}
