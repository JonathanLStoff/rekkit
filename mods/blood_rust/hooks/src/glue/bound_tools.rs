use blood_rust::bound::{self, Area};
use blood_rust::world::Owner;
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};
use std::collections::HashMap;

use super::{config, network, sigil};

const WEAKNESS: &str = "minecraft:weakness";

const INHIBIT: &str = "blood_rust:inhibit";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Pickaxe,
    Axe,
    Shovel,
    Blade,
}

impl Kind {
    fn id(self) -> &'static str {
        match self {
            Kind::Pickaxe => "blood_rust:bound_pickaxe",
            Kind::Axe => "blood_rust:bound_axe",
            Kind::Shovel => "blood_rust:bound_shovel",
            Kind::Blade => "blood_rust:bound_blade",
        }
    }

    fn about(self) -> &'static [&'static str] {
        match self {
            Kind::Pickaxe => &["The Souls of the Damned", "do not like stone..."],
            Kind::Axe => &["Axe me about my puns!"],
            Kind::Shovel => &["No, not that type of spade."],
            Kind::Blade => &["Caution: may cause", "a bad day..."],
        }
    }

    fn interval(self) -> i64 {
        match self {
            Kind::Blade => bound::BLADE_INTERVAL,
            _ => bound::TOOL_INTERVAL,
        }
    }

    fn interval_lp(self) -> i32 {
        match self {
            Kind::Blade => bound::BLADE_INTERVAL_LP,
            _ => bound::TOOL_INTERVAL_LP,
        }
    }

    fn area(self) -> Option<Area> {
        match self {
            Kind::Pickaxe => Some(Area::Cube),
            Kind::Axe | Kind::Shovel => Some(Area::Column),
            Kind::Blade => None,
        }
    }
}

pub struct BoundTool(pub Kind);

pub fn register(r: &mut dyn Registrar) {
    for kind in [Kind::Pickaxe, Kind::Axe, Kind::Shovel, Kind::Blade] {
        let key = r.item_key(kind.id());
        r.item_part(key, BoundTool(kind));
    }
}

#[mod_api::horizon_part]
impl ItemPart for BoundTool {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.item_id(event.stack.item()) != self.0.id() {
            return None;
        }
        let (owner, stack) = sigil::bind(&mut game, event.stack, event.player)?;
        if game.is_sneaking() {
            toggle(&mut game, self.0, &stack);
            return Some(InteractionResult::Success);
        }
        if !flag(&stack, "isActive") {
            return None;
        }
        let area = self.0.area()?;
        if config::get().disable_bound_tools_right_click {
            return None;
        }
        if inhibited(&game, event.player) {
            return None;
        }
        area_break(&mut game, self.0, area, event.player, owner, &stack)
            .then_some(InteractionResult::Success)
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(holder) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let Some(mut game) = Game::new(host).map(|game| game.with_player(holder, None)) else {
            return;
        };
        if game.item_id(event.stack.item()) != self.0.id() {
            return;
        }
        let Some(owner) = network::owner_of(event.stack).map(|binding| binding.owner) else {
            return;
        };
        if !flag(event.stack, "isActive") {
            return;
        }
        let delay = bridge::custom_data(event.stack)
            .get("worldTimeDelay")
            .and_then(|text| text.parse::<i64>().ok())
            .unwrap_or(0);
        let due = bound::due(game.game_time(), delay, self.0.interval());
        if due && !game.is_creative() && !network::charge(&mut game, owner, self.0.interval_lp()) {
            let mut stack = event.stack.clone();
            set_entries(&mut stack, &[("isActive", "false")]);
            set_look(&mut stack, false);
            let held = game.stack(&stack);
            if let Ok(slot) = usize::try_from(event.slot) {
                game.set_slot(slot, Some(&held));
            }
        }
    }

    fn damage_item(&self, _host: &mut dyn ServerHost, event: &mut DamageItemEvent<'_>) -> Flow {
        event.amount = 0;
        Flow::Cancel
    }

    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        if self.0 != Kind::Blade {
            return;
        }
        let Some(player) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let Some(mut game) =
            Game::new(host).map(|game| game.with_player(player, Some(event.stack)))
        else {
            return;
        };
        let Some((owner, _)) = sigil::bind(&mut game, event.stack, player) else {
            return;
        };
        if !network::charge(&mut game, owner, bound::BLADE_HIT_LP) {
            return;
        }
        let Some(key) = game.host.effect_key(WEAKNESS) else {
            return;
        };
        let Some(entity) = game.host.entity(event.entity) else {
            return;
        };
        let Some(living) = game.host.living(entity) else {
            return;
        };
        let effect = ActiveEffect::new(
            key,
            bound::WEAKNESS_TICKS,
            bound::WEAKNESS_AMPLIFIER,
            false,
            true,
            true,
        );
        living.add_effect(&mut *game.host, &effect);
    }
}

pub fn attack_entity(host: &mut dyn ServerHost, _event: &mut AttackEntityEvent<'_>) -> Flow {
    let held = host
        .acting_player()
        .and_then(|p| host.living(p.entity()))
        .and_then(|living| living.equipment(&*host, EquipmentSlot::MainHand));
    let Some(held) = held else {
        return Flow::Continue;
    };
    let Some(game) = Game::new(host) else {
        return Flow::Continue;
    };
    let kind = bound_kind(&game, &held);
    if kind.is_some() && !flag(&held, "isActive") {
        return Flow::Cancel;
    }
    Flow::Continue
}

pub fn break_speed(host: &dyn Host, event: &mut PlayerBreakSpeedEvent) {
    let held = host
        .entity(event.player)
        .and_then(|entity| host.living(entity))
        .and_then(|living| living.equipment(host, EquipmentSlot::MainHand));
    let Some(held) = held else {
        return;
    };
    let tool = kind_of(&held.item().id(host)).is_some_and(|kind| kind != Kind::Blade);
    if tool && !flag(&held, "isActive") {
        event.cancelled = true;
    }
}

fn bound_kind(game: &Game<'_>, stack: &ItemStack) -> Option<Kind> {
    kind_of(&game.item_id(stack.item()))
}

fn kind_of(id: &str) -> Option<Kind> {
    [Kind::Pickaxe, Kind::Axe, Kind::Shovel, Kind::Blade]
        .into_iter()
        .find(|kind| kind.id() == id)
}

fn toggle(game: &mut Game<'_>, kind: Kind, stack: &ItemStack) {
    let active = if flag(stack, "isActive") {
        "false"
    } else {
        "true"
    };
    let delay = bound::switch_delay(game.game_time(), kind.interval()).to_string();
    let mut next = stack.clone();
    set_entries(
        &mut next,
        &[("isActive", active), ("worldTimeDelay", &delay)],
    );
    set_look(&mut next, active == "true");
    let held = game.stack(&next);
    game.set_held(&held);
}

fn area_break(
    game: &mut Game<'_>,
    kind: Kind,
    area: Area,
    player: u128,
    owner: Owner,
    tool: &ItemStack,
) -> bool {
    if !network::charge(game, owner, bound::AREA_LP) {
        return false;
    }
    let Some(feet) = game.feet() else {
        return false;
    };
    let base = feet.map(|c| c.floor() as i32);
    let targets: Vec<[i32; 3]> = area
        .offsets()
        .into_iter()
        .map(|[dx, dy, dz]| [base[0] + dx, base[1] + dy, base[2] + dz])
        .filter(|&pos| {
            game.is_loaded(pos) && breakable(game, pos) && sigil::may_change(game, player, pos)
        })
        .filter(|&pos| {
            let speed = game
                .level
                .block_break_speed(&*game.host, pos, Some(tool))
                .unwrap_or(0.0);
            bound::mines(speed) || (kind == Kind::Axe && is_leaves(game, pos))
        })
        .collect();
    let level = game.level;
    let mut drops: Vec<Stack> = Vec::new();
    for pos in targets {
        let Ok(Some(stacks)) = level.destroy_block(game.host, pos, true, Some(tool), true) else {
            continue;
        };
        for stack in stacks {
            let stack = game.stack(&stack);
            let count = stack.count;
            let kind = Stack { count: 0, ..stack };
            match drops.iter_mut().find(|sum| {
                Stack {
                    count: 0,
                    ..(*sum).clone()
                } == kind
            }) {
                Some(sum) => sum.count += count,
                None => drops.push(Stack { count, ..kind }),
            }
        }
    }
    let eyes = [base[0], base[1] + 1, base[2]];
    for mut sum in drops {
        let most = game
            .key(&sum.item)
            .and_then(|key| game.host.max_stack_size(key))
            .unwrap_or(1)
            .max(1);
        while sum.count > 0 {
            let count = sum.count.min(most);
            sum.count -= count;
            let stack = Stack {
                count,
                ..sum.clone()
            };
            game.pop_resource(eyes, stack);
        }
    }
    true
}

fn is_leaves(game: &Game<'_>, pos: [i32; 3]) -> bool {
    let host: &dyn Host = &*game.host;
    game.level
        .block(host, pos)
        .is_some_and(|block| host.block_in_tag(block, "minecraft:leaves") == Some(true))
}

fn set_entries(stack: &mut ItemStack, entries: &[(&str, &str)]) {
    let map: HashMap<String, String> = entries
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect();
    bridge::set_custom_data(stack, &map, None);
}

pub fn broke(host: &mut dyn ServerHost, event: &BreakBlockEvent<'_>) {
    if event.cancelled {
        return;
    }
    let Some((player, held)) = acting_held(host) else {
        return;
    };
    let Some(game) = Game::new(host) else {
        return;
    };
    let kind = bound_kind(&game, &held);
    let Some(owner) = network::owner_of(&held).map(|binding| binding.owner) else {
        return;
    };
    if kind != Some(Kind::Pickaxe) {
        return;
    }
    let mut game = game.with_player(player, None);
    if game.is_creative() {
        return;
    }
    network::charge(&mut game, owner, bound::PICKAXE_BLOCK_LP);
}

fn acting_held(host: &mut dyn ServerHost) -> Option<(u128, ItemStack)> {
    let player = host.acting_player()?;
    let held = host
        .living(player.entity())?
        .equipment(&*host, EquipmentSlot::MainHand)?;
    Some((player.uuid(), held))
}

fn breakable(game: &Game<'_>, pos: [i32; 3]) -> bool {
    game.level
        .block_state(&*game.host, pos)
        .and_then(|state| game.host.block_states().destroy_speed(state))
        .is_some_and(|hardness| hardness >= 0.0)
}

fn inhibited(game: &Game<'_>, player: u128) -> bool {
    let Some(key) = game.host.effect_key(INHIBIT) else {
        return false;
    };
    let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return false;
    };
    let Some(living) = game.host.living(entity) else {
        return false;
    };
    living
        .effects(&*game.host)
        .is_some_and(|effects| effects.iter().any(|effect| effect.id == key))
}

pub(super) fn set_look(stack: &mut ItemStack, on: bool) {
    let mut data = Compound::default();
    data.insert("flags".into(), Tag::List(vec![Tag::Byte(i8::from(on))]));
    let mut patch = Compound::default();
    patch.insert("minecraft:custom_model_data".into(), Tag::Compound(data));
    if let Err(error) = stack.apply_components(&patch) {
        log::error!("a bound tool's look could not be written: {error:?}");
    }
}

fn flag(stack: &ItemStack, key: &str) -> bool {
    bridge::custom_data(stack)
        .get(key)
        .is_some_and(|value| value == "true" || value == "1")
}

pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let Some(kind) = kind_of(&event.stack.item().id(host)) else {
        return;
    };
    let mut line = |text: &str| event.lines.push((Text::literal(text), network::GREY));
    for text in kind.about() {
        line(text);
    }
    let data = bridge::custom_data(event.stack);
    if data.is_empty() {
        return;
    }
    line(if flag(event.stack, "isActive") {
        "Activated"
    } else {
        "Deactivated"
    });
    if let Some(binding) = network::owner_of(event.stack) {
        line(&format!("{}{}", network::CURRENT_OWNER, binding.name));
    }
}
