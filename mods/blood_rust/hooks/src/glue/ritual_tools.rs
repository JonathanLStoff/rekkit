use std::collections::HashMap;

use blood_rust::ritual::diviner::{self, ENERGY};
use blood_rust::ritual::{
    Check, REGISTRY, RITUAL_STONE, RuneKind, find, layout_check, ritual_name, rotate,
};
use blood_rust::world::Owner;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::bridge;
use rekkit_hooks::game::{Stack, seen};

use super::{acts, network, sigil};

const MASTER: &str = "blood_rust:master_ritual_stone";
const STONE: &str = "blood_rust:ritual_stone";
const DIVINER: &str = "blood_rust:ritual_diviner";
const DISMANTLER: &str = "blood_rust:ritual_dismantler";
const KEY: &str = "blood_rust:key_of_binding";
const AIR: &str = "minecraft:air";
const CAVE_AIR: &str = "minecraft:cave_air";

const MAIN: usize = 36;

fn ritual_key(id: &str) -> &str {
    REGISTRY.iter().find(|e| e.id == id).map_or(id, |e| e.key)
}

const STONE_ROWS: [(RuneKind, &str, u32); 7] = [
    (RuneKind::Blank, "Blank", 0xFFFF_FFFF),
    (RuneKind::Air, "Air", 0xFFFF_FF55),
    (RuneKind::Water, "Water", 0xFFFF_5555),
    (RuneKind::Fire, "Fire", 0xFF55_55FF),
    (RuneKind::Earth, "Earth", 0xFF00_AA00),
    (RuneKind::Dusk, "Dusk", 0xFFAA_00AA),
    (RuneKind::Dawn, "Dawn", 0xFF00_AAFF),
];

const GREY: u32 = 0xFFAA_AAAA;

pub(crate) fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let id = seen(host, event.stack).item;
    if id == DISMANTLER {
        let about = Text::literal("You can turn this upside down?");
        event.lines.push((about, GREY));
        if let Some(binding) = network::owner_of(event.stack) {
            let owner = Text::literal(format!("Current Owner: {}", binding.name));
            event.lines.push((owner, GREY));
        }
    }
    if id != DIVINER {
        return;
    }
    let tuned = tuned(event.stack);
    let mut line = |text: String, colour: u32| event.lines.push((Text::literal(text), colour));
    line("Used to explore new types of rituals".into(), GREY);
    let reach = match tuned.displacement {
        0 => "Can not place Dusk runes",
        1 => "Can place Dusk runes",
        _ => "Can place Dusk and Dawn runes",
    };
    line(reach.into(), GREY);
    let side = diviner::side_name(tuned.direction);
    line(format!("Ritual tuned to face: {side}"), GREY);
    if !["left", "right"]
        .iter()
        .any(|s| host.is_key_down(&format!("key.keyboard.{s}.shift")))
    {
        line("-Press shift for extended information-".into(), 0xFFFF_FF55);
        return;
    }
    if let Some(binding) = network::owner_of(event.stack) {
        line(format!("Current Owner: {}", binding.name), GREY);
    }
    line(format!("RitualID: {}", ritual_key(&tuned.ritual)), GREY);
    let Some(ritual) = find(&tuned.ritual) else {
        return;
    };
    let layout = ritual.layout();
    for (kind, name, colour) in STONE_ROWS {
        let count = layout.iter().filter(|rune| rune.kind == kind).count();
        line(format!("{name} Stones: {count}"), colour);
    }
    line(format!("Total Stones: {}", layout.len()), GREY);
}

struct Tuned {
    ritual: String,
    direction: u8,
    displacement: u8,
}

fn displacement(stack: &ItemStack) -> u8 {
    let patch = stack.components().map(|c| c.as_nbt());
    let Some(Tag::Compound(data)) =
        patch.and_then(|p| p.get(&"minecraft:custom_model_data".into()))
    else {
        return 0;
    };
    let Some(Tag::List(tiers)) = data.get(&"strings".into()) else {
        return 0;
    };
    match tiers.first() {
        Some(Tag::String(tier)) if tier.to_string().is_ok_and(|t| t == "dusk") => 1,
        Some(Tag::String(tier)) if tier.to_string().is_ok_and(|t| t == "dawn") => 2,
        _ => 0,
    }
}

fn tuned(stack: &ItemStack) -> Tuned {
    let data = bridge::custom_data(stack);
    Tuned {
        ritual: data.get("ritual").cloned().unwrap_or_default(),
        direction: data
            .get("direction")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        displacement: displacement(stack),
    }
}

fn put(stack: &mut ItemStack, entries: &[(&str, String)]) {
    let map: HashMap<String, String> = entries
        .iter()
        .map(|(k, v)| (k.to_string(), v.clone()))
        .collect();
    bridge::set_custom_data(stack, &map, None);
}

fn stored_at(stack: &ItemStack) -> Option<[i32; 3]> {
    let text = bridge::custom_data(stack).get("stored").cloned()?;
    let mut parts = text.split(',').map(|p| p.parse::<i32>().ok());
    Some([parts.next()??, parts.next()??, parts.next()??])
}

fn offset(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn bind_held(game: &mut Game<'_>, tool: &mut ItemStack, player: u128, name: &str) -> Option<Owner> {
    let item = game.item_id(tool.item());
    if network::owner_of(tool).is_none() && network::bind(tool, &item, Owner(player), name, true) {
        let held = game.stack(tool);
        game.set_held(&held);
    }
    network::owner_of(tool).map(|binding| binding.owner)
}

fn stone_slot(game: &mut Game<'_>) -> Option<usize> {
    (0..MAIN).find(|&i| game.slot(i).is_some_and(|s| s.item == STONE))
}

fn place_stone(
    game: &mut Game<'_>,
    player: u128,
    owner: Owner,
    master: [i32; 3],
    tuned: &Tuned,
) -> bool {
    if game.native_block(master) != MASTER {
        return false;
    }
    let Some(ritual) = find(&tuned.ritual) else {
        return false;
    };
    let creative = game.is_creative();
    let slot = stone_slot(game);
    for rune in ritual.layout() {
        let at = offset(master, rotate(tuned.direction, rune.offset));
        let block = game.native_block(at);
        let empty = block == AIR || block == CAVE_AIR;
        if empty && slot.is_none() && !creative {
            continue;
        }
        if !empty {
            if block != RITUAL_STONE {
                return true;
            }
            if game.native_block_property(at, "rune").as_deref() == Some(rune.kind.state_name()) {
                continue;
            }
        }
        if !diviner::may_place(rune.kind, tuned.displacement)
            || !sigil::may_change(game, player, at)
        {
            return true;
        }
        let state = rune.kind.state_name();
        let placed = if empty {
            game.set_block_with(at, RITUAL_STONE, &[("rune", state)])
        } else {
            game.native_set_block_property(at, "rune", state)
        };
        if placed {
            network::charge(game, owner, ENERGY);
            if let (true, false, Some(i)) = (empty, creative, slot) {
                take_one(game, i);
            }
        }
        return true;
    }
    false
}

fn take_one(game: &mut Game<'_>, i: usize) {
    let Some(mut stack) = game.slot(i) else {
        return;
    };
    if stack.count <= 1 {
        game.set_slot(i, None);
    } else {
        stack.count -= 1;
        game.set_slot(i, Some(&stack));
    }
}

fn rotate_ritual(game: &mut Game<'_>, tool: &mut ItemStack, next: bool) {
    let current = tuned(tool).ritual;
    let ritual = diviner::rotate_ritual(&current, next);
    put(
        tool,
        &[("ritual", ritual.to_string()), ("stored", String::new())],
    );
    game.native_chat(&format!(
        "Current Ritual: {}",
        ritual_name(ritual_key(ritual))
    ));
    let held = game.stack(tool);
    game.set_held(&held);
}

fn cycle_side(game: &mut Game<'_>, tool: &mut ItemStack) {
    let direction = diviner::next_direction(tuned(tool).direction);
    put(
        tool,
        &[
            ("direction", direction.to_string()),
            ("stored", String::new()),
        ],
    );
    game.native_chat(&format!(
        "Ritual tuned to face: {}",
        diviner::side_name(direction)
    ));
    let held = game.stack(tool);
    game.set_held(&held);
}

struct Diviner;

#[mod_api::horizon_part]
impl ItemPart for Diviner {
    fn item_name(&self, _: &dyn Host, event: &mut ItemNameEvent<'_>) {
        let ritual = tuned(event.stack).ritual;
        if !ritual.is_empty() {
            let name = ritual_name(ritual_key(&ritual));
            *event.name = Some(Text::literal(format!("Ritual: {name}")));
        }
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let name = host
            .player(event.player)
            .and_then(|player| player.name(&*host))
            .unwrap_or_default();
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() || game.item_id(event.stack.item()) != DIVINER {
            return None;
        }
        let mut tool = event.stack.clone();
        bind_held(&mut game, &mut tool, event.player, &name)?;
        if !game.is_sneaking() {
            return None;
        }
        rotate_ritual(&mut game, &mut tool, true);

        Some(InteractionResult::Consume)
    }

    fn on_entity_swing(&self, host: HostSide, event: &mut OnEntitySwingEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        if event.hand != Hand::Main {
            return Flow::Continue;
        }
        let Some(player) = host.acting_player().map(|p| p.uuid()) else {
            return Flow::Continue;
        };
        let name = host
            .player(player)
            .and_then(|player| player.name(&*host))
            .unwrap_or_default();
        let Some(game) = Game::new(host) else {
            return Flow::Continue;
        };
        let mut game = game.with_player(player, Some(event.stack));
        let mut tool = event.stack.clone();
        if bind_held(&mut game, &mut tool, player, &name).is_some() && game.is_sneaking() {
            rotate_ritual(&mut game, &mut tool, false);
        }
        Flow::Continue
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let name = host
            .player(event.player)
            .and_then(|player| player.name(&*host))
            .unwrap_or_default();
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.item_id(event.stack.item()) != DIVINER {
            return None;
        }
        let mut tool = event.stack.clone();
        let owner = bind_held(&mut game, &mut tool, event.player, &name)?;
        let pos = event.pos;
        if place_stone(&mut game, event.player, owner, pos, &tuned(&tool)) {
            let text = format!("{},{},{}", pos[0], pos[1], pos[2]);
            put(&mut tool, &[("stored", text)]);
            let held = game.stack(&tool);
            game.set_held(&held);
            game.answer();
            return Some(if game.is_sneaking() {
                InteractionResult::Consume
            } else {
                InteractionResult::Success
            });
        }
        let block = game.native_block(pos);
        if block == RITUAL_STONE || block == MASTER || game.is_sneaking() {
            return None;
        }
        cycle_side(&mut game, &mut tool);
        game.answer()
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(pos) = stored_at(event.stack) else {
            return;
        };
        let Some(holder) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut game = game.with_player(holder, None);
        if game.game_time() % 5 != 0 {
            return;
        }
        let mut tool = event.stack.clone();
        let Some(owner) = network::owner_of(&tool).map(|b| b.owner) else {
            return;
        };
        if place_stone(&mut game, holder, owner, pos, &tuned(&tool)) {
            return;
        }
        put(&mut tool, &[("stored", String::new())]);
        if let Ok(slot) = usize::try_from(event.slot) {
            let held = game.stack(&tool);
            game.set_slot(slot, Some(&held));
        }
    }
}

struct Dismantler;

#[mod_api::horizon_part]
impl ItemPart for Dismantler {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let name = host
            .player(event.player)
            .and_then(|player| player.name(&*host))
            .unwrap_or_default();
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.item_id(event.stack.item()) != DISMANTLER {
            return None;
        }

        bind_held(&mut game, &mut event.stack.clone(), event.player, &name)?;
        let master = event.pos;
        if game.native_block(master) != MASTER {
            return None;
        }
        let found = {
            let view = acts::view(&mut *game.host, game.level);
            REGISTRY
                .iter()
                .filter_map(|e| match layout_check(&view, master, e.ritual.layout()) {
                    Check::Valid(facing) => Some((e.ritual, facing)),
                    _ => None,
                })
                .max_by_key(|(ritual, _)| ritual.layout().len())
        };
        let (ritual, facing) = found?;
        let mut taken = 0;
        for rune in ritual.layout() {
            let at = offset(master, rotate(facing, rune.offset));
            if game.native_block(at) == RITUAL_STONE
                && sigil::may_change(&game, event.player, at)
                && game.set_block(at, AIR)
            {
                taken += 1;
            }
        }
        let feet = game.feet().map_or(master, |f| f.map(|c| c.floor() as i32));

        for _ in 0..taken {
            let stone = Stack {
                item: STONE.to_owned(),
                count: 1,
                damage: 0,
                extra: None,
            };
            if !game.give_whole(&stone) {
                game.pop_resource(feet, stone);
            }
        }
        Some(InteractionResult::Success)
    }
}

struct Key;

#[mod_api::horizon_part]
impl ItemPart for Key {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let name = host
            .player(event.player)
            .and_then(|player| player.name(&*host))
            .unwrap_or_default();
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.item_id(event.stack.item()) != KEY {
            return None;
        }
        let mut tool = event.stack.clone();
        bind_held(&mut game, &mut tool, event.player, &name)?;
        if game.is_sneaking() {
            return None;
        }
        let binding = network::owner_of(&tool)?;
        for i in 0..MAIN {
            let Some(stack) = game.slot(i) else {
                continue;
            };
            let Some(mut item) = game.engine(&stack) else {
                continue;
            };
            let id = game.item_id(item.item());
            if id == KEY || network::owner_of(&item).is_some() {
                continue;
            }
            if network::bind(&mut item, &id, binding.owner, &binding.name, true) {
                let held = game.stack(&item);
                game.set_slot(i, Some(&held));
            }
        }
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let diviner = r.item_key(DIVINER);
    r.item_part(diviner, Diviner);
    let dismantler = r.item_key(DISMANTLER);
    r.item_part(dismantler, Dismantler);
    let key = r.item_key(KEY);
    r.item_part(key, Key);
}
