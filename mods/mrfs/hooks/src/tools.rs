use crate::fields::{self, FORCE_FIELD};
use crate::frame;
use crate::multitool;
use crate::network;
use crate::projector;
use crate::security::{self, KIND, VALIDITY};
use mod_api::*;
use mrfs::ID;
use mrfs::access::{Card, Right, Rights};
use rekkit_hooks::bridge::{custom_data_text, set_custom_data};
use rekkit_hooks::game::seen;
use rekkit_hooks::machine;
use rekkit_hooks::{Game, Stack};
use std::collections::HashMap;

const CELL: &str = "mrfs:forcicium_cell";
const FORCICIUM: &str = "mrfs:forcicium";
const CELL_MAX: u32 = 1000;
const FILL: &str = "mffs_fill";
const CHARGE: &str = "mffs_charge";
pub const FE: &str = "mffs_fe";
pub const MAX_FE: i64 = 1_000_000;
const INVENTORY: usize = 36;
const GREY: u32 = 0xFFAA_AAAA;
const MINUTE: i64 = 1200;
const BLANK_CARD: &str = "mrfs:blank_card";
const ID_CARD: &str = "mrfs:personal_id_card";
const TOOLS: [&str; 6] = [
    "mrfs:wrench",
    "mrfs:switch",
    "mrfs:debugger",
    "mrfs:personal_id_writer",
    "mrfs:field_transporter",
    "mrfs:multitool",
];
pub const ROTATE_COST: i64 = 1000;
pub const SWITCH_COST: i64 = 1000;
pub const WRITE_COST: i64 = 1000;
pub const REPAIR_COST: i64 = 10_000;
const DATA_CARD: &str = "mrfs:data_link_card";
pub const MOVE_COST: i64 = 10_000;
const MAX_FIELD: i32 = 5;
const LAVA: &str = "minecraft:lava";
const FIRE: &str = "minecraft:fire";
const SOUL_FIRE: &str = "minecraft:soul_fire";
const PROJECTOR_LINK: usize = 12;
const WRITER: &str = "mrfs:personal_id_writer";

#[derive(Clone, Copy)]
pub enum Action {
    Wrench,
    Switch,
    Debugger,
    Writer,
    Transporter,
}

pub const ACTIONS: [Action; 5] = [
    Action::Wrench,
    Action::Switch,
    Action::Debugger,
    Action::Writer,
    Action::Transporter,
];

const HELD_ACTIONS: [(&str, Action); 5] = [
    ("mrfs:wrench", Action::Wrench),
    ("mrfs:switch", Action::Switch),
    ("mrfs:debugger", Action::Debugger),
    ("mrfs:personal_id_writer", Action::Writer),
    ("mrfs:field_transporter", Action::Transporter),
];

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(&format!("{ID}:forcicium_cell"));
    r.item_part(key, CellPart);
    for (name, action) in HELD_ACTIONS {
        let key = r.item_key(name);
        r.item_part(key, Tool(action));
    }
}

pub fn action_of(game: &Game, held: &ItemStack) -> Option<Action> {
    let stack = game.stack(held);
    if stack.item == multitool::MULTITOOL {
        return Some(multitool::action(&stack));
    }
    HELD_ACTIONS
        .iter()
        .find(|(name, _)| *name == stack.item)
        .map(|(_, action)| *action)
}

fn charge(data: &HashMap<String, String>) -> u32 {
    data.get(CHARGE).and_then(|v| v.parse().ok()).unwrap_or(0)
}

pub fn fe_of(data: &HashMap<String, String>) -> i64 {
    data.get(FE).and_then(|v| v.parse().ok()).unwrap_or(0)
}

pub fn write(
    game: &mut Game,
    slot: Option<usize>,
    stack: &Stack,
    data: &HashMap<String, String>,
) -> Option<Stack> {
    let mut engine = game.engine(stack)?;
    set_custom_data(&mut engine, data, None);
    let out = game.stack(&engine);
    if let Some(slot) = slot {
        game.set_slot(slot, Some(&out));
    }
    Some(out)
}

pub fn can_spend(game: &mut Game, cost: i64) -> bool {
    game.is_creative()
        || game
            .held()
            .is_some_and(|held| fe_of(&custom_data_text(held.extra.as_deref())) >= cost)
}

pub fn spend(game: &mut Game, cost: i64) -> bool {
    if game.is_creative() {
        return true;
    }
    let Some(held) = game.held().cloned() else {
        return false;
    };
    let mut data = custom_data_text(held.extra.as_deref());
    let have = fe_of(&data);
    if have < cost {
        return false;
    }
    data.insert(FE.to_owned(), (have - cost).to_string());
    let Some(stack) = write(game, None, &held, &data) else {
        return false;
    };
    game.set_held(&stack);
    true
}

pub fn act(game: &mut Game, action: Action, pos: [i32; 3], normal: [i32; 3], player: u128) -> bool {
    match action {
        Action::Wrench => wrench(game, pos, normal, player),
        Action::Switch => switch(game, pos, player),
        Action::Debugger => debug(game, pos),
        Action::Writer => writer(game, pos, player),
        Action::Transporter => transport(game, pos, normal, player),
    }
}

fn wrench(game: &mut Game, pos: [i32; 3], normal: [i32; 3], player: u128) -> bool {
    let block = game.native_block(pos);
    if !frame::MACHINES.contains(&block.as_str())
        || frame::locked(game, pos)
        || !frame::allowed(game, pos, player)
    {
        return false;
    }
    if game.native_with_mod_block_entity(pos, |o| machine::get::<bool>(&o.nbt, projector::BURNT))
        == Some(Some(true))
    {
        return repair(game, pos);
    }
    let pick =
        game.native_block_property(pos, "facing").as_deref() == Some(frame::face_name(normal));
    if !can_spend(game, ROTATE_COST) {
        return false;
    }
    if pick {
        frame::take(game, pos, &block);
    } else if !frame::rotate(game, pos, normal) {
        return false;
    }
    spend(game, ROTATE_COST)
}

fn repair(game: &mut Game, pos: [i32; 3]) -> bool {
    if !can_spend(game, REPAIR_COST) {
        return false;
    }
    game.native_with_mod_block_entity(pos, |o| machine::put(&mut o.nbt, projector::BURNT, &false));
    spend(game, REPAIR_COST)
}

fn writer(game: &mut Game, pos: [i32; 3], player: u128) -> bool {
    if frame::MACHINES.contains(&game.native_block(pos).as_str()) {
        data_card(game, pos, player)
    } else {
        write_id(game, player)
    }
}

fn data_card(game: &mut Game, pos: [i32; 3], player: u128) -> bool {
    let block = game.native_block(pos);
    let Some(device) = game
        .native_with_mod_block_entity(pos, |o| machine::get::<i32>(&o.nbt, network::ID))
        .flatten()
        .filter(|id| *id != 0)
    else {
        return false;
    };
    if !security::may_at(game, pos, device, player, Right::Ucs) || !can_spend(game, WRITE_COST) {
        return false;
    }
    let Some(slot) = (0..INVENTORY).find(|&i| game.slot(i).is_some_and(|s| s.item == BLANK_CARD))
    else {
        return false;
    };
    let Some(blank) = game.slot(slot) else {
        return false;
    };
    let mut data = HashMap::new();
    data.insert("mffs_name".to_owned(), block);
    data.insert("mffs_device".to_owned(), device.to_string());
    data.insert(
        "mffs_pos".to_owned(),
        format!("{},{},{}", pos[0], pos[1], pos[2]),
    );
    let blank_card = Stack {
        item: DATA_CARD.to_owned(),
        count: 1,
        damage: 0,
        extra: None,
    };
    let Some(card) = write(game, None, &blank_card, &data) else {
        return false;
    };
    if blank.count > 1 {
        if !game.give_whole(&card) {
            return false;
        }
        let mut rest = blank;
        rest.count -= 1;
        game.set_slot(slot, Some(&rest));
    } else {
        game.set_slot(slot, Some(&card));
    }
    spend(game, WRITE_COST)
}

fn switch(game: &mut Game, pos: [i32; 3], player: u128) -> bool {
    let block = game.native_block(pos);
    if !frame::MACHINES.contains(&block.as_str())
        || !frame::allowed(game, pos, player)
        || !can_spend(game, SWITCH_COST)
    {
        return false;
    }
    if block == "mrfs:capacitor" {
        let manual = game
            .native_with_mod_block_entity(pos, |o| crate::capacitor::is_manual(&o.nbt))
            .unwrap_or(false);
        if !manual {
            game.native_chat("[Switch] not in switch enable mode");
            return false;
        }
        let on = game
            .native_with_mod_block_entity(pos, |o| {
                network::int(&o.nbt, crate::capacitor::SWITCH_VALUE) != 1
            })
            .unwrap_or(true);
        game.native_with_mod_block_entity(pos, |o| {
            machine::put(&mut o.nbt, crate::capacitor::SWITCH_VALUE, &i32::from(on))
        });
    } else {
        frame::set_active(game, pos, !frame::running(game, pos));
    }
    spend(game, SWITCH_COST)
}

fn debug(game: &mut Game, pos: [i32; 3]) -> bool {
    let block = game.native_block(pos);
    let state = if frame::running(game, pos) {
        "on"
    } else {
        "off"
    };
    let facing = game
        .native_block_property(pos, "facing")
        .unwrap_or_else(|| "none".to_owned());
    game.native_chat(&format!("[Debugger] {block}: {state}, facing {facing}"));
    true
}

fn write_id(game: &mut Game, uuid: u128) -> bool {
    if !can_spend(game, WRITE_COST) {
        return false;
    }
    let Some(name) = game
        .host
        .player(uuid)
        .and_then(|found| found.name(&*game.host))
    else {
        return false;
    };
    let Some(slot) = (0..INVENTORY).find(|&i| game.slot(i).is_some_and(|s| s.item == BLANK_CARD))
    else {
        return false;
    };
    let Some(blank) = game.slot(slot) else {
        return false;
    };
    let Some(mut engine) = game.engine(&Stack {
        item: ID_CARD.to_owned(),
        count: 1,
        damage: 0,
        extra: None,
    }) else {
        return false;
    };
    security::write(
        &mut engine,
        &Card::PersonalId {
            owner: uuid,
            name,
            rights: security::full(),
        },
    );
    let card = game.stack(&engine);
    if blank.count > 1 {
        if !game.give_whole(&card) {
            return false;
        }
        let mut rest = blank;
        rest.count -= 1;
        game.set_slot(slot, Some(&rest));
    } else {
        game.set_slot(slot, Some(&card));
    }
    spend(game, WRITE_COST)
}

fn step(from: [i32; 3], dir: [i32; 3], n: i32) -> [i32; 3] {
    [
        from[0] + dir[0] * n,
        from[1] + dir[1] * n,
        from[2] + dir[2] * n,
    ]
}

fn collides(game: &Game, at: [i32; 3]) -> bool {
    let [x, y, z] = at.map(f64::from);
    game.level
        .has_collisions(&*game.host, [x, y, z, x + 1.0, y + 1.0, z + 1.0])
        .unwrap_or(true)
}

fn free(game: &Game, at: [i32; 3]) -> bool {
    let below = step(at, [0, 1, 0], -1);
    let above = step(at, [0, 1, 0], 1);
    at[1] > 0
        && game.is_loaded(at)
        && !matches!(
            game.native_block(at).as_str(),
            FORCE_FIELD | LAVA | FIRE | SOUL_FIRE
        )
        && !collides(game, at)
        && !collides(game, above)
        && collides(game, below)
        && !matches!(game.native_block(below).as_str(), FORCE_FIELD | LAVA)
}

fn bypass(game: &mut Game, cell: [i32; 3], player: u128) -> bool {
    let Some(projector) = fields::owner(game, cell) else {
        return true;
    };
    let Some(at) = network::find(game, projector) else {
        return false;
    };
    let station = game
        .item_slots(at)
        .get(PROJECTOR_LINK)
        .cloned()
        .flatten()
        .and_then(|stack| security::card(&stack));
    match station {
        Some(Card::SecurityLink { station_id }) => {
            i32::try_from(station_id).is_ok_and(|id| security::may(game, id, player, Right::Ffb))
        }
        _ => security::may_at(game, at, projector, player, Right::Ffb),
    }
}

fn transport(game: &mut Game, pos: [i32; 3], normal: [i32; 3], player: u128) -> bool {
    if game.native_block(pos) != FORCE_FIELD || !bypass(game, pos, player) {
        return false;
    }
    let dir = normal.map(|n| -n);
    let mut cur = pos;
    let mut steps = 0;
    while game.native_block(cur) == FORCE_FIELD {
        steps += 1;
        if steps > MAX_FIELD {
            return false;
        }
        cur = step(cur, dir, 1);
    }
    let landing = cur;
    if !free(game, landing) {
        return false;
    }
    if !can_spend(game, MOVE_COST) {
        return false;
    }
    let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return false;
    };
    entity.teleport_to(
        &mut *game.host,
        [
            f64::from(landing[0]) + 0.5,
            f64::from(landing[1]),
            f64::from(landing[2]) + 0.5,
        ],
        None,
    );
    spend(game, MOVE_COST)
}

pub fn interact(host: HostSide, event: &mut EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let HostSide::Server(host) = host else {
        return None;
    };
    if event.hand != Hand::Main {
        return None;
    }
    let held = event.stack?;
    let id = Game::new(host)?.item_id(held.item());
    if id != WRITER {
        return None;
    }
    let target = host.entity(event.entity as u32)?.uuid(&mut *host)?;
    let me = host.acting_player()?.uuid();
    let mut game = Game::new(host)?.with_player(me, Some(held));
    write_id(&mut game, target).then_some(InteractionResult::Success)
}

const RIGHT_NAMES: [&str; 8] = [
    "Ignore Field Bypass",
    "Edit MFFS Block",
    "Config Security Rights",
    "Stay in Area",
    "Open Secure Storage",
    "Change Protected Block",
    "Allow have all Items",
    "Use Control System",
];

fn rights_line(rights: Rights) -> String {
    let names = Right::ALL
        .iter()
        .zip(RIGHT_NAMES)
        .filter(|(right, _)| rights.contains(**right))
        .map(|(_, name)| name)
        .collect::<Vec<_>>();
    if names.is_empty() {
        "Rights: none".to_owned()
    } else {
        format!("Rights: {}", names.join(", "))
    }
}

pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let id = seen(host, event.stack).item;
    if id == CELL {
        let data = rekkit_hooks::bridge::custom_data(event.stack);
        let text = format!("{} / {CELL_MAX} Forcicum", charge(&data));
        event.lines.push((Text::literal(text), GREY));
    } else if id == network::POWER_CARD {
        let data = rekkit_hooks::bridge::custom_data(event.stack);
        let text = format!("{} / {} FE", fe_of(&data), multitool::CARD_MAX);
        event.lines.push((Text::literal(text), GREY));
    } else if id == network::INFINITE_CARD {
        event
            .lines
            .push((Text::literal("10,000,000 / 10,000,000 FE".to_owned()), GREY));
    } else if id == ID_CARD {
        if let Some(Card::PersonalId { name, rights, .. }) = security::card(event.stack) {
            event
                .lines
                .push((Text::literal(format!("Owner: {name}")), GREY));
            event.lines.push((Text::literal(rights_line(rights)), GREY));
        }
    } else if TOOLS.contains(&id.as_str()) {
        let data = rekkit_hooks::bridge::custom_data(event.stack);
        let text = format!("{} / {MAX_FE} FE", fe_of(&data));
        event.lines.push((Text::literal(text), GREY));
    }
}

pub fn player_tick(host: &mut dyn ServerHost, player: u128) {
    if let Some(mut game) = Game::new(host).map(|g| g.with_player(player, None)) {
        fill(&mut game);
        validity(&mut game);
    }
}

fn fill(game: &mut Game) {
    for slot in 0..INVENTORY {
        let Some(cell) = game.slot(slot) else {
            continue;
        };
        if cell.item != CELL {
            continue;
        }
        let mut data = custom_data_text(cell.extra.as_deref());
        if data.get(FILL).map(String::as_str) != Some("1") || charge(&data) >= CELL_MAX {
            continue;
        }
        let Some(source) =
            (0..INVENTORY).find(|&i| game.slot(i).is_some_and(|s| s.item == FORCICIUM))
        else {
            return;
        };
        let Some(mut taken) = game.slot(source) else {
            continue;
        };
        taken.count -= 1;
        game.set_slot(source, (taken.count > 0).then_some(&taken));
        data.insert(CHARGE.to_owned(), (charge(&data) + 1).to_string());
        let _ = write(game, Some(slot), &cell, &data);
    }
}

fn validity(game: &mut Game) {
    if game.game_time() % MINUTE != 0 {
        return;
    }
    for slot in 0..INVENTORY {
        let Some(card) = game.slot(slot) else {
            continue;
        };
        let mut data = custom_data_text(card.extra.as_deref());
        if data.get(KIND).map(String::as_str) != Some("access") {
            continue;
        }
        let left = data
            .get(VALIDITY)
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0)
            .saturating_sub(1);
        if left > 0 {
            data.insert(VALIDITY.to_owned(), left.to_string());
            let _ = write(game, Some(slot), &card, &data);
        } else {
            let blank = Stack {
                item: BLANK_CARD.to_owned(),
                count: card.count,
                damage: 0,
                extra: None,
            };
            game.set_slot(slot, Some(&blank));
            game.native_chat("[Field Security] Access card expired");
        }
    }
}

struct Tool(Action);

#[mod_api::horizon_part]
impl ItemPart for Tool {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        act(&mut game, self.0, event.pos, event.face, event.player)
            .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl ItemPart for CellPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let held = game.held()?.clone();
        let mut data = custom_data_text(held.extra.as_deref());
        let on = data.get(FILL).map(String::as_str) == Some("1");
        data.insert(FILL.to_owned(), if on { "0" } else { "1" }.to_owned());
        data.entry(CHARGE.to_owned())
            .or_insert_with(|| "0".to_owned());
        let stack = write(&mut game, None, &held, &data)?;
        game.set_held(&stack);
        Some(InteractionResult::Success)
    }
}

struct CellPart;
