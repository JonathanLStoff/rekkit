use std::collections::HashMap;

use blood_rust::spell::chain::Paradigm;
use blood_rust::spell::crystal::total_cost;
use blood_rust::spell::effect::{Element, Modifier, SpellEffect};
use blood_rust::spell::impact::earth_tool;
use blood_rust::spell::paradigm::{Caster, look_vector};
use blood_rust::spell::tool::{self as rules, Mine, ToolSpell};
use blood_rust::world::{Act, Budget, Owner, Pos, World};
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};

use super::{acts, network, spell, spell_items};

const TOOL: &str = "blood_rust:dynamic_mace";
const COMPLEX: &str = "blood_rust:complex_spell_crystal";
const SPELL: &str = "bmSpell";
const CRYSTAL: &str = "bmCrystal";
const EXPIRES: &str = "bmExpires";

fn tool_of(data: &HashMap<String, String>) -> Option<ToolSpell> {
    let effects: Vec<SpellEffect> = ::serde_json::from_str(data.get(SPELL)?).ok()?;
    Some(rules::build(&effects))
}

fn crystal_of(game: &Game<'_>, stack: &ItemStack) -> Option<ItemStack> {
    let data = bridge::custom_data(stack);
    let entries: HashMap<String, String> = ::serde_json::from_str(data.get(CRYSTAL)?).ok()?;
    let mut crystal = ItemStack::new(game.key(COMPLEX)?, 1)?;
    bridge::set_custom_data(&mut crystal, &entries, None);
    Some(crystal)
}

fn prepare(
    game: &Game<'_>,
    crystal: &ItemStack,
    effects: &[SpellEffect],
    tool: &ToolSpell,
) -> Option<ItemStack> {
    let mut stack = ItemStack::new(game.key(TOOL)?, 1)?;
    let expires = game.game_time() + i64::from(tool.duration.max(0));
    let entries = HashMap::from([
        (SPELL.to_owned(), ::serde_json::to_string(effects).ok()?),
        (
            CRYSTAL.to_owned(),
            ::serde_json::to_string(&bridge::custom_data(crystal)).ok()?,
        ),
        (EXPIRES.to_owned(), expires.to_string()),
    ]);
    bridge::set_custom_data(&mut stack, &entries, None);
    if let Some(binding) = network::owner_of(crystal) {
        network::bind(&mut stack, TOOL, binding.owner, &binding.name, true);
    }
    if tool.silk_touch {
        let mut levels = Compound::default();
        levels.insert("minecraft:silk_touch".into(), Tag::Int(1));
        let mut patch = Compound::default();
        patch.insert("minecraft:enchantments".into(), Tag::Compound(levels));
        if let Err(error) = stack.apply_components(&patch) {
            log::error!("{TOOL}: silk touch was not set: {error:?}");
        }
    }
    Some(stack)
}

pub(super) fn caster_of(game: &Game<'_>) -> Option<Caster> {
    let who = game
        .level
        .entity_by_uuid(&*game.host, EntityUuid(game.player()?))?;
    let [yaw, pitch] = game.look()?;
    Some(Caster {
        body: who.id(),
        at: game.feet()?,
        look: look_vector(yaw, pitch),
    })
}

fn sift(game: &Game<'_>, stacks: &mut Vec<Stack>) {
    stacks.retain(|stack| {
        let block = game
            .key(&stack.item)
            .and_then(|key| game.host.item_block(key))
            .is_some();
        earth_tool::keeps(&stack.item, block)
    });
}

fn run<R>(
    game: &mut Game<'_>,
    held: &ItemStack,
    sifts: bool,
    rule: impl FnOnce(&mut World<'_>) -> R,
) -> R {
    let tick = game.game_time() as u64;
    let held = game.stack(held);
    let (out, acts) = {
        let mut view = acts::view(&mut *game.host, game.level);
        let mut budget = Budget::default();
        let mut world = World::new(&mut view, &mut budget, tick);
        let out = rule(&mut world);
        (out, world.finish())
    };
    let mut rest = Vec::new();
    for act in acts {
        match act {
            Act::BreakSmelt { pos } => {
                if !game.is_loaded(pos) {
                    continue;
                }
                let mut stacks = game.block_drops_with(pos, &held);
                if sifts {
                    sift(game, &mut stacks);
                }
                if game.set_block(pos, "minecraft:air") {
                    for stack in stacks {
                        let stack = acts::smelted(game, stack);
                        game.pop_resource(pos, stack);
                    }
                }
            }
            Act::Break { pos, drops } => {
                if !game.is_loaded(pos) {
                    continue;
                }
                let mut stacks = if drops {
                    game.block_drops_with(pos, &held)
                } else {
                    Vec::new()
                };
                if sifts {
                    sift(game, &mut stacks);
                }
                if game.set_block(pos, "minecraft:air") {
                    for stack in stacks {
                        game.pop_resource(pos, stack);
                    }
                }
            }
            act => rest.push(act),
        }
    }
    let left = acts::carry_out(&mut *game.host, game.level, rest);
    if !left.is_empty() {
        log::error!("{TOOL}: {} acts were not carried out", left.len());
    }
    out
}

pub fn right_click_item(host: HostSide, event: &mut RightClickItemEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    let crystal = event.click.stack;
    let player = event.click.player;
    let name = host
        .player(player)
        .and_then(|p| p.name(&*host))
        .unwrap_or_default();
    let Some(mut game) = Game::new(host).map(|g| g.with_player(player, Some(crystal))) else {
        return;
    };
    if game.item_id(crystal.item()) != COMPLEX || game.answered() || game.is_sneaking() {
        return;
    }

    let Some((paradigm, chain)) = spell_items::link_of(crystal).and_then(|link| {
        spell_items::at_link(&mut game, &link, |game, pos| {
            (spell::paradigm_at(game, pos)? == Paradigm::Tool).then(|| spell::walk(game, pos))?
        })
    }) else {
        return;
    };
    let mut crystal = crystal.clone();
    if !network::bind(&mut crystal, COMPLEX, Owner(player), &name, true) {
        return;
    }
    let Some(owner) = network::owner_of(&crystal).map(|b| b.owner) else {
        return;
    };

    event.cancelled = true;
    *event.cancellation_result = InteractionResult::Success;
    let tool = rules::build(&chain.buffer);
    let Some(stack) = prepare(&game, &crystal, &chain.buffer, &tool) else {
        log::error!("{TOOL} could not be made; nothing charged");
        return;
    };
    if !network::charge(&mut game, owner, total_cost(paradigm, &chain.buffer)) {
        return;
    }
    let held = game.stack(&stack);
    game.set_held(&held);
    if let Some(caster) = caster_of(&game) {
        run(&mut game, &stack, false, |world| {
            rules::summon(&tool, &caster, world)
        });
    }
    spell_items::fizz(&mut game);
}

fn mine_of(host: &dyn Host, level: LevelRef, pos: Pos) -> Mine {
    let mut mine = Mine {
        class: None,
        level: 0,
        material: None,
        tool_free: true,
    };
    let Some(block) = level.block(host, pos) else {
        return mine;
    };
    let is = |tag| host.block_in_tag(block, tag) == Some(true);
    mine.class = ["pickaxe", "shovel", "axe"].into_iter().find(|class| {
        is(match *class {
            "pickaxe" => "minecraft:mineable/pickaxe",
            "shovel" => "minecraft:mineable/shovel",
            _ => "minecraft:mineable/axe",
        })
    });
    mine.level = if is("minecraft:needs_diamond_tool") {
        3
    } else if is("minecraft:needs_iron_tool") {
        2
    } else if is("minecraft:needs_stone_tool") {
        1
    } else {
        0
    };
    mine.material = mine.class;
    mine.tool_free = mine.class != Some("pickaxe");
    mine
}

fn struck_face([eye, view]: [[f64; 3]; 2], pos: Pos) -> u8 {
    let mut best = (f64::NEG_INFINITY, 1);

    for (axis, low) in [(0, 4), (1, 0), (2, 2)] {
        if view[axis] == 0.0 {
            continue;
        }
        let positive = view[axis] > 0.0;
        let plane = f64::from(pos[axis]) + if positive { 0.0 } else { 1.0 };
        let entry = (plane - eye[axis]) / view[axis];
        if entry > best.0 {
            best = (entry, if positive { low } else { low + 1 });
        }
    }
    best.1
}

fn acting(host: &mut dyn ServerHost) -> Option<(u128, ItemStack)> {
    let player = host.acting_player()?;
    let living = host.living(player.entity())?;
    let held = living.equipment(&*host, EquipmentSlot::MainHand)?;
    (held.item().id(&*host) == TOOL).then(|| (player.uuid(), held))
}

pub fn break_block(host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) {
    if event.cancelled {
        return;
    }
    let Some((player, held)) = acting(host) else {
        return;
    };
    let Some(tool) = tool_of(&bridge::custom_data(&held)) else {
        return;
    };
    let Some(owner) = network::owner_of(&held).map(|b| b.owner) else {
        return;
    };
    let Some(mut game) = Game::new(host).map(|g| g.with_player(player, Some(&held))) else {
        return;
    };
    if game.is_creative() {
        return;
    }
    let (Some(caster), Some(sight)) = (caster_of(&game), game.sight()) else {
        return;
    };
    event.cancelled = true;
    let at = event.pos;

    let reach = tool
        .effects
        .iter()
        .filter(|e| (e.element, e.modifier) == (Element::Earth, Modifier::Environmental))
        .map(|e| i32::from(e.levels.power).max(2 * i32::from(e.levels.potency)))
        .max()
        .unwrap_or(0);
    let mut mines = HashMap::new();
    for x in at[0] - reach..=at[0] + reach {
        for y in at[1] - reach..=at[1] + reach {
            for z in at[2] - reach..=at[2] + reach {
                mines.insert([x, y, z], mine_of(&*game.host, game.level, [x, y, z]));
            }
        }
    }
    let unread = Mine {
        class: None,
        level: 0,
        material: None,
        tool_free: false,
    };
    let mine = |pos: Pos| mines.get(&pos).copied().unwrap_or(unread);
    let side = struck_face(sight, at);
    let cost = run(&mut game, &held, rules::sifts(&tool), |world| {
        rules::break_block(&tool, &caster, at, side, &mine, world)
    });
    if cost > 0 {
        network::charge(&mut game, owner, i32::try_from(cost).unwrap_or(i32::MAX));
    }
}

fn held_tool(host: &dyn Host, entity: u32) -> Option<ToolSpell> {
    let living = host.living(host.entity(entity)?)?;
    let held = living.equipment(host, EquipmentSlot::MainHand)?;
    if held.item().id(host) != TOOL {
        return None;
    }
    tool_of(&bridge::custom_data(&held))
}

pub fn break_speed(mut host: HostSide, event: &mut PlayerBreakSpeedEvent) {
    let speed = |host: &dyn Host, level: LevelRef| {
        let tool = held_tool(host, event.player)?;
        let class = mine_of(host, level, event.pos).class?;
        tool.tiers.iter().find(|t| t.class == class).map(|t| t.dig)
    };
    let factor = match host.reborrow() {
        HostSide::Server(host) => {
            let Some(level) = Game::new(host).map(|game| game.level) else {
                return;
            };
            speed(&*host, level)
        }
        HostSide::Client(host) => {
            let Some(level) = host.client_session().client_level() else {
                return;
            };
            speed(&*host, level)
        }
    };
    event.new_speed *= factor.unwrap_or(1.0);
}

pub fn harvest_check(mut host: HostSide, event: &mut PlayerHarvestCheckEvent) {
    let check = |host: &dyn Host, level: LevelRef| {
        let tool = held_tool(host, event.player)?;
        let mine = mine_of(host, level, event.pos);
        (!mine.tool_free).then(|| tool.level(mine.class) >= mine.level)
    };
    let can = match host.reborrow() {
        HostSide::Server(host) => {
            let Some(level) = Game::new(host).map(|game| game.level) else {
                return;
            };
            check(&*host, level)
        }
        HostSide::Client(host) => {
            let Some(level) = host.client_session().client_level() else {
                return;
            };
            check(&*host, level)
        }
    };
    if let Some(can) = can {
        event.can_harvest = can;
    }
}

struct MultiTool;

#[mod_api::horizon_part]
impl ItemPart for MultiTool {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.item_id(event.stack.item()) != TOOL || !game.is_sneaking() {
            return None;
        }
        let crystal = crystal_of(&game, event.stack)?;
        let held = game.stack(&crystal);
        game.set_held(&held);
        Some(InteractionResult::Success)
    }

    fn on_left_click_entity(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnLeftClickEntityEvent<'_>,
    ) -> Flow {
        let Some(mut game) =
            Game::new(host).map(|g| g.with_player(event.player, Some(event.stack)))
        else {
            return Flow::Continue;
        };
        if game.item_id(event.stack.item()) != TOOL {
            return Flow::Continue;
        }
        let Some(tool) = tool_of(&bridge::custom_data(event.stack)) else {
            return Flow::Continue;
        };
        let Some(caster) = caster_of(&game) else {
            return Flow::Continue;
        };
        let Ok(id) = u32::try_from(event.entity) else {
            return Flow::Continue;
        };
        let hit = run(&mut game, event.stack, false, |world| {
            let min = caster.at.map(|c| c - 16.0);
            let max = caster.at.map(|c| c + 16.0);
            let body = world.view.bodies(min, max).into_iter().find(|b| b.id == id);

            let body = body.filter(|b| b.max_health > 0.0)?;
            rules::hit(&tool, &caster, &body, world);
            Some(())
        });
        if hit.is_some() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(holder) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut game = game.with_player(holder, None);
        if game.item_id(event.stack.item()) != TOOL {
            return;
        }
        let expires = bridge::custom_data(event.stack)
            .get(EXPIRES)
            .and_then(|text| text.parse::<i64>().ok());
        if expires.is_none_or(|at| game.game_time() < at) {
            return;
        }
        let Some(crystal) = crystal_of(&game, event.stack) else {
            return;
        };
        let held = game.stack(&crystal);
        if let Ok(slot) = usize::try_from(event.slot) {
            game.set_slot(slot, Some(&held));
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(TOOL);
    r.item_part(key, MultiTool);
}
