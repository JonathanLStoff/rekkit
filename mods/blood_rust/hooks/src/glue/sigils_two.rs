use std::collections::HashMap;

use blood_rust::alchemy::effects;
use blood_rust::ritual::world::is_plant;
use blood_rust::sigil::{Toggle, growth, spectral as area};
use blood_rust::world::{Owner, View};
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};

use super::{acts, bound_tools, config, network, sigil, spectral};

const ASSASSIN: &str = "blood_rust:sigil_of_the_assassin";
const CONTAINER: &str = "blood_rust:spectral_container";
pub(super) const INHIBITOR: &str = "blood_rust:armour_inhibitor";
const ACTIVE: &str = "isActive";
const STAMP: &str = "worldTimeDelay";

const MINING: &str = "minecraft:haste";
const LP_USED: &str = "LPUsed";

const REACH: f64 = 10.0;
const ASSASSIN_COST: i32 = 100;

fn number(data: &HashMap<String, String>, key: &str) -> Option<i64> {
    data.get(key)?.parse().ok()
}

pub(super) fn active(data: &HashMap<String, String>) -> bool {
    data.get(ACTIVE).is_some_and(|v| v == "true" || v == "1")
}

fn bind<'a>(
    host: &'a mut dyn ServerHost,
    event: &UseItemEvent<'_>,
    id: &str,
) -> Option<(Game<'a>, Owner, ItemStack)> {
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    if game.answered() || game.item_id(event.stack.item()) != id {
        return None;
    }
    let (owner, stack) = sigil::bind(&mut game, event.stack, event.player)?;
    (!game.is_sneaking()).then_some((game, owner, stack))
}

fn save(stack: &mut ItemStack, data: &HashMap<String, String>) {
    bridge::set_custom_data(stack, data, None);
    bound_tools::set_look(stack, active(data));
}

struct Inhibitor;

#[mod_api::horizon_part]
impl ItemPart for Inhibitor {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let (mut game, _, mut stack) = bind(host, event, INHIBITOR)?;
        let mut data = bridge::custom_data(&stack);
        let on = !active(&data);
        data.insert(ACTIVE.into(), on.to_string());
        save(&mut stack, &data);
        let held = game.stack(&stack);
        game.set_held(&held);
        Some(InteractionResult::Success)
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        if !active(&bridge::custom_data(event.stack)) {
            return;
        }
        let Some(holder) = host.acting_player() else {
            return;
        };
        let (player, entity) = (holder.uuid(), holder.entity());
        let Some(game) = Game::new(host) else {
            return;
        };
        let mut game = game.with_player(player, None);
        let id = format!("blood_rust:{}", effects::INHIBIT);
        give(&mut game, entity, &id, 2, 0);
    }
}

struct Switch(Toggle);

#[mod_api::horizon_part]
impl ItemPart for Switch {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let (mut game, owner, mut stack) = bind(host, event, self.0.id())?;
        let mut data = bridge::custom_data(&stack);
        let mut on = !active(&data);
        if on {
            let cfg = config::get();
            let paid = (self.0.needs_payment() && game.is_creative())
                || network::charge(&mut game, owner, self.0.cost(&cfg));
            on = paid || !self.0.needs_payment();
            if paid {
                let stamp = (game.game_time() - 1).rem_euclid(self.0.interval());
                data.insert(STAMP.into(), stamp.to_string());
            }
        }
        data.insert(ACTIVE.into(), on.to_string());
        save(&mut stack, &data);
        let held = game.stack(&stack);
        game.set_held(&held);
        Some(InteractionResult::Success)
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if self.0 != Toggle::GreenGrove {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.item_id(event.stack.item()) != self.0.id() {
            return None;
        }
        let (owner, _) = sigil::bind(&mut game, event.stack, event.player)?;
        if !game.level.bone_meal(&mut *game.host, event.pos) {
            return None;
        }
        network::charge(&mut game, owner, self.0.cost(&config::get()));
        game.answer()
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(holder) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let Some(game) = Game::new(host) else {
            return;
        };
        if game.item_id(event.stack.item()) != self.0.id() {
            return;
        }
        let mut data = bridge::custom_data(event.stack);
        if !active(&data) {
            return;
        }
        let Some(owner) = network::owner_of(event.stack).map(|b| b.owner) else {
            return;
        };
        let mut game = game.with_player(holder, None);
        let cfg = config::get();
        let due = game.game_time() % self.0.interval() == number(&data, STAMP).unwrap_or(0);
        let used = number(&data, LP_USED).unwrap_or(0);
        let built = work(&mut game, self.0, holder);
        let mut changed = built > 0;
        let mut total = used + built;
        if due {
            let cost = match self.0 {
                Toggle::Bridge => i32::try_from(used).unwrap_or(i32::MAX),
                _ => self.0.cost(&cfg),
            };
            let free = game.is_creative() && self.0.spares_creative();
            if free || network::charge(&mut game, owner, cost) {
                changed |= total != built;
                total = built;
            } else {
                data.insert(ACTIVE.into(), "false".into());
                changed = true;
            }
        }

        if !changed {
            return;
        }
        if self.0 == Toggle::Bridge {
            data.insert(LP_USED.into(), total.to_string());
        }
        let mut stack = event.stack.clone();
        save(&mut stack, &data);
        let held = game.stack(&stack);
        if let Ok(slot) = usize::try_from(event.slot) {
            game.set_slot(slot, Some(&held));
        }
    }
}

pub(super) fn work(game: &mut Game<'_>, toggle: Toggle, holder: u128) -> i64 {
    let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(holder)) else {
        return 0;
    };
    let Some(feet) = game.feet() else {
        return 0;
    };
    let at = feet.map(|v| v.floor() as i32);
    match toggle {
        Toggle::Affinity => {
            entity.set_fall_distance(&mut *game.host, 0.0);
            give(game, entity, "minecraft:water_breathing", 2, 0);
            give(game, entity, "minecraft:fire_resistance", 2, 0);
        }
        Toggle::Whirlwind => {
            let id = format!("blood_rust:{}", effects::PROJECTILE_PROTECT);
            give(game, entity, &id, 2, 1);
        }
        Toggle::Severance => {
            let id = format!("blood_rust:{}", effects::PLANAR_BINDING);
            for body in near(game, feet, 5.0) {
                let mob = game
                    .host
                    .living(body)
                    .is_some_and(|living| living.player(&*game.host).is_none());
                if mob {
                    give(game, body, &id, 5, 0);
                }
            }
        }
        Toggle::Suppression => suppress(game, at),
        Toggle::Bridge => {
            let sneaking = game.is_sneaking();
            if entity.on_ground(&*game.host) == Some(true) || sneaking {
                return bridge_floor(game, holder, at, if sneaking { -2 } else { -1 });
            }
        }
        Toggle::Magnetism => {
            let Some(player) = game.host.player(holder) else {
                return 0;
            };
            for body in near(game, feet, 5.5) {
                let kind = body.kind(&*game.host).map(|k| k.id(&*game.host));
                let touched = match kind.as_deref() {
                    Some("minecraft:item") => game
                        .host
                        .item_entity(body)
                        .map(|item| player.touch_item(&mut *game.host, item).map(|_| ())),
                    Some("minecraft:experience_orb") => {
                        Some(player.touch_orb(&mut *game.host, body).map(|_| ()))
                    }
                    _ => None,
                };
                if let Some(Err(error)) = touched {
                    log::debug!("blood_rust: the sigil of magnetism is refused: {error:?}");
                }
            }
        }
        Toggle::Harvest => harvest(game, at),

        Toggle::Compression => compress(game, at),
        Toggle::Haste => give(game, entity, "blood_rust:boost", 3, 1),
        Toggle::FastMiner => give(game, entity, MINING, 2, 1),
        Toggle::GreenGrove => grow_round(game, feet),
    }
    0
}

fn grow_round(game: &mut Game<'_>, feet: [f64; 3]) {
    let x = (feet[0] - 0.5).round() as i32;
    let y = feet[1].floor() as i32;
    let z = (feet[2] - 0.5).round() as i32;
    let now = game.game_time();
    for ix in x - 3..=x + 3 {
        for iz in z - 3..=z + 3 {
            for iy in y - 2..=y + 2 {
                let pick = now + i64::from(ix) + i64::from(iy) * 31 + i64::from(iz) * 17;
                let at = [ix, iy, iz];
                if pick.rem_euclid(50) == 0
                    && acts::view(&mut *game.host, game.level)
                        .block(at)
                        .is_some_and(|cell| is_plant(&cell))
                {
                    game.level.block_random_tick(&mut *game.host, at);
                }
            }
        }
    }
}

fn near(game: &mut Game<'_>, centre: [f64; 3], range: f64) -> Vec<EntityRef> {
    let host: &dyn ServerHost = &*game.host;
    game.level
        .entities_in(host, centre.map(|v| v - range), centre.map(|v| v + range))
        .unwrap_or_default()
}

pub(super) fn give(game: &mut Game<'_>, entity: EntityRef, id: &str, ticks: i32, amplifier: i32) {
    let ambient = id == MINING;
    let Some(key) = game.host.effect_key(id) else {
        return;
    };
    if let Some(living) = game.host.living(entity) {
        let effect = ActiveEffect::new(key, ticks, amplifier, ambient, true, true);
        living.add_effect(&mut *game.host, &effect);
    }
}

fn suppress(game: &mut Game<'_>, at: [i32; 3]) {
    for offset in area::sphere() {
        let pos: [i32; 3] = std::array::from_fn(|a| at[a] + offset[a]);
        match game.native_block(pos).as_str() {
            CONTAINER => {
                game.native_with_mod_block_entity(pos, |entity| {
                    entity
                        .nbt
                        .insert("ticksRemaining".into(), Tag::Int(area::SUPPRESS_TICKS));
                });
            }
            _ if sigil::fluid_at(game, pos).is_some() => {
                spectral::contain(game, pos, area::SUPPRESS_TICKS);
            }
            _ => {}
        }
    }
}

pub(super) fn bridge_floor(game: &mut Game<'_>, holder: u128, at: [i32; 3], down: i32) -> i64 {
    let range = area::BRIDGE_RANGE;
    let mut made: i64 = 0;
    for x in at[0] - range..=at[0] + range {
        for z in at[2] - range..=at[2] + range {
            let pos = [x, at[1] + down, z];
            if spectral::create_phase(game, holder, pos, area::BRIDGE_TICKS) {
                made += 1;
            } else {
                spectral::refresh_phase(game, pos, area::BRIDGE_TICKS);
            }
        }
    }

    (made + game.game_time() % 2) / 2
}

fn harvest(game: &mut Game<'_>, at: [i32; 3]) {
    for x in at[0] - 3..=at[0] + 3 {
        for z in at[2] - 3..=at[2] + 3 {
            for y in at[1] - 1..=at[1] + 1 {
                harvest_block(game, [x, y, z]);
            }
        }
    }
}

pub(super) fn harvest_block(game: &mut Game<'_>, pos: [i32; 3]) {
    let [x, y, z] = pos;
    let block = game.native_block(pos);
    if let Some(under) = growth::broken_over(&block) {
        if (1..=under).all(|d| game.native_block([x, y - d, z]) == block) {
            let drops = game.block_drops(pos);
            if game.set_block(pos, "minecraft:air") {
                for stack in drops.into_iter().filter(|s| s.count > 0) {
                    game.pop_resource(pos, stack);
                }
            }
        }
        return;
    }
    let Some((ripe, seed)) = growth::crop(&block) else {
        return;
    };
    if game.native_block_property(pos, "age").as_deref() != Some(ripe) {
        return;
    }

    let mut drops = game.block_drops(pos);
    let Some(replant) = drops.iter_mut().find(|s| s.item == seed && s.count > 0) else {
        return;
    };
    replant.count -= 1;
    if game.set_block(pos, &block) {
        for stack in drops.into_iter().filter(|s| s.count > 0) {
            game.pop_resource(pos, stack);
        }
    }
}

fn craft(game: &mut Game<'_>, item: &str, side: u8) -> Option<Stack> {
    let one = Stack {
        item: item.into(),
        count: 1,
        damage: 0,
        extra: None,
    };
    let input = RecipeInput::Crafting {
        width: side.into(),
        height: side.into(),
        slots: vec![game.engine(&one); usize::from(side * side)],
    };
    let kind = Identifier::parse("minecraft:crafting").ok()?;
    let made = game.level.recipe_for(&*game.host, &kind, &input).ok()??;
    Some(game.stack(&made.output))
}

const PACKED: [(&str, &str, u32); 2] = [
    ("minecraft:glowstone_dust", "minecraft:glowstone", 64),
    ("minecraft:snowball", "minecraft:snow_block", 8),
];

fn take(game: &mut Game<'_>, slots: &[(usize, Stack)], item: &str, mut left: u32) {
    for (i, stack) in slots.iter().filter(|(_, s)| s.item == item) {
        let taken = left.min(stack.count);
        let mut rest = stack.clone();
        rest.count -= taken;
        game.set_slot(*i, (rest.count > 0).then_some(&rest));
        left -= taken;
        if left == 0 {
            return;
        }
    }
}

fn compress(game: &mut Game<'_>, at: [i32; 3]) {
    let slots: Vec<(usize, Stack)> = (0..36)
        .filter_map(|i| Some((i, game.slot(i)?)))
        .filter(|(_, s)| s.damage == 0 && s.extra.is_none())
        .collect();
    let mut totals: HashMap<&str, u32> = HashMap::new();
    for (_, stack) in &slots {
        *totals.entry(&stack.item).or_default() += stack.count;
    }
    for (item, block, kept) in PACKED {
        if totals.get(item).is_some_and(|total| *total >= kept + 4) {
            take(game, &slots, item, 4);
            let packed = Stack {
                item: block.into(),
                count: 1,
                damage: 0,
                extra: None,
            };
            game.pop_resource(at, packed);
            return;
        }
    }
    for (_, first) in &slots {
        let item = first.item.as_str();
        let Some(total) = totals.remove(item) else {
            continue;
        };
        let most = game
            .engine(first)
            .and_then(|s| game.host.max_stack_size(s.item()))
            .unwrap_or(64);
        let threshold = if item == "minecraft:cobblestone" {
            64
        } else {
            0
        };
        for side in [2_u8, 3] {
            let need = u32::from(side * side);
            if total < need.max(threshold + most) {
                continue;
            }
            let Some(packed) = craft(game, item, side) else {
                continue;
            };
            let unpacks = craft(game, &packed.item, 1);
            if packed.count != 1 || unpacks.is_none_or(|s| s.item != item || s.count != need) {
                continue;
            }
            take(game, &slots, item, need);
            game.pop_resource(at, packed);
            return;
        }
    }
}

struct Assassin;

#[mod_api::horizon_part]
impl ItemPart for Assassin {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let (mut game, owner, _) = bind(host, event, ASSASSIN)?;
        let [eye, look] = game.sight()?;
        let me = game
            .level
            .entity_by_uuid(&*game.host, EntityUuid(event.player))?;
        let end = std::array::from_fn(|a| eye[a] + look[a] * REACH);
        let hits = game
            .level
            .ray_trace_entities(&*game.host, eye, end, 0.3, Some(me))?;
        let target = hits
            .into_iter()
            .map(|hit| hit.entity)
            .find(|e| game.host.living(*e).is_some())?;
        let to = target.position(&*game.host)?;

        let steps = 40;
        let blocked = (1..steps).any(|i| {
            let t = f64::from(i) / f64::from(steps);
            let point: [f64; 3] = std::array::from_fn(|a| {
                let aim = to[a] + if a == 1 { 0.9 } else { 0.0 };
                eye[a] + (aim - eye[a]) * t
            });
            game.native_block(point.map(|v| v.floor() as i32)) != "minecraft:air"
        });
        if blocked {
            return None;
        }
        let dimension = game.level.dimension_id().to_string();
        network::charge(&mut game, owner, ASSASSIN_COST);
        me.teleport_to_level(&mut *game.host, &dimension, to, None);
        Some(InteractionResult::Success)
    }
}

pub(super) fn part_of(id: &str) -> Option<Box<dyn ItemPart>> {
    if id == ASSASSIN {
        return Some(Box::new(Assassin) as Box<dyn ItemPart>);
    }
    Toggle::ALL
        .into_iter()
        .find(|toggle| toggle.id() == id)
        .map(|toggle| Box::new(Switch(toggle)) as Box<dyn ItemPart>)
}

pub fn register(r: &mut dyn Registrar) {
    for toggle in Toggle::ALL {
        let key = r.item_key(toggle.id());
        r.item_part(key, Switch(toggle));
    }
    let key = r.item_key(ASSASSIN);
    r.item_part(key, Assassin);
    let key = r.item_key(INHIBITOR);
    r.item_part(key, Inhibitor);
}
