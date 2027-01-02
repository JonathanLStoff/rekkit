use super::{felling, tool_kind, wear};
use crate::tool_data;
use ex::modifiers;
use ex::tools::block;
use mod_api::*;
use rekkit_hooks::Game;
use std::sync::atomic::{AtomicBool, Ordering};

const AIR: &str = "minecraft:air";
const HARDNESS_LIMIT: f32 = 10.0;
const FASTER: f32 = 1.0;
const BLUE_SLIME: &str = "tconstruct:blue_slime";

pub(super) static ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn break_block(host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) {
    if event.cancelled || ACTIVE.load(Ordering::Relaxed) {
        return;
    }
    let Some(player) = host.acting_player() else {
        return;
    };
    let uuid = player.uuid();
    let entity = player.entity();
    let Some(living) = host.living(entity) else {
        return;
    };
    let Some(held) = living.equipment(&*host, EquipmentSlot::MainHand) else {
        return;
    };
    bacon(host, &held);
    slimify(host, &held, event.pos);
    let Some(kind) = tool_kind(&*host, &held) else {
        return;
    };
    bump_lapis(host, uuid, &held, &kind);
    let tool = tool_data::of(&held, &kind);
    let Some(spec) = ex::tools::find(&kind) else {
        return;
    };
    let is_scythe = kind == "scythe";
    if tool.broken || (spec.area == [0, 0] && !is_scythe) {
        return;
    }
    if kind == "lumber_axe" && felling::fell(host, event, uuid, &held) {
        return;
    }
    let Some(look) = entity.rotation(&*host) else {
        return;
    };
    let origin = event.pos;
    let offsets = if is_scythe {
        block::cube(1)
    } else {
        let sneaking = host
            .player(uuid)
            .and_then(|p| p.is_secondary_use_active(&*host))
            == Some(true);
        let height = if sneaking { 1.27 } else { 1.62 };
        let mut normal = [0.0; 3];
        normal[struck_axis(entity.position(&*host), look_vector(look), origin, height)] = 1.0;
        block::plane(normal, i32::from(spec.area[0]), i32::from(spec.area[1]))
    };
    let Some(game) = Game::new(host) else {
        return;
    };
    let game = game.with_player(uuid, Some(&held));
    let level = game.level;
    let Some(struck) = level
        .block_state(&*game.host, origin)
        .and_then(|state| game.host.block_states().destroy_speed(state))
    else {
        return;
    };
    ACTIVE.store(true, Ordering::Relaxed);
    for offset in offsets {
        let Some(now) = living.equipment(&*game.host, EquipmentSlot::MainHand) else {
            break;
        };
        let current = tool_data::of(&now, &kind);
        if current.broken || current.damage >= current.durability() {
            break;
        }
        let pos = [
            origin[0] + offset[0],
            origin[1] + offset[1],
            origin[2] + offset[2],
        ];
        if !game.is_loaded(pos) || game.native_block(pos) == AIR {
            continue;
        }
        if is_scythe && !felling::tagged(&*game.host, level, pos, &felling::PLANTS) {
            continue;
        }
        if !may_break(&*game.host, level, pos, &now, struck) {
            continue;
        }
        let _ = player.destroy_block(game.host, pos, true);
    }
    ACTIVE.store(false, Ordering::Relaxed);
}

pub fn extra_running() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

pub(super) fn bump_lapis(host: &mut dyn ServerHost, player: u128, held: &ItemStack, kind: &str) {
    let mut tool = tool_data::of(held, kind);
    let before = tool.clone();
    let Some(entry) = tool.modifiers.iter_mut().find(|(id, _)| id == "luck") else {
        return;
    };
    entry.1 = modifiers::lapis_next(entry.1, wear::roll(modifiers::LAPIS_ROLL));
    if let Some((level, chance)) = modifiers::lapis_reached(entry.1)
        && wear::roll(chance) == 0
    {
        tool.luck_level = tool.luck_level.max(level);
    }
    if tool == before {
        return;
    }
    let mut updated = held.clone();
    tool_data::write(&mut updated, &tool);
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(player, None);
    let stack = game.stack(&updated);
    game.set_held(&stack);
}

pub(super) fn bacon(host: &mut dyn ServerHost, held: &ItemStack) {
    let Some(kind) = tool_kind(&*host, held) else {
        return;
    };
    let tool = tool_data::of(held, &kind);
    let roll = wear::roll(modifiers::bacon_chance(tool.materials.len()));
    if !modifiers::bacon_drops(&tool.materials, roll) {
        return;
    }
    let Some(player) = host.acting_player() else {
        return;
    };
    let uuid = player.uuid();
    let Some(game) = Game::new(host) else {
        return;
    };
    let bacon = rekkit_hooks::game::Stack {
        item: modifiers::BACON_ITEM.to_owned(),
        count: 1,
        damage: 0,
        extra: None,
    };
    game.with_player(uuid, None).give(&bacon);
}

fn slimify(host: &mut dyn ServerHost, held: &ItemStack, pos: [i32; 3]) {
    let Some(kind) = tool_kind(&*host, held) else {
        return;
    };
    let tool = tool_data::of(held, &kind);
    let chance = modifiers::bacon_chance(tool.materials.len());
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]),
        f64::from(pos[2]) + 0.5,
    ];
    for (material, mob) in [("slime", "minecraft:slime"), ("blue_slime", BLUE_SLIME)] {
        let count = tool
            .materials
            .iter()
            .filter(|m| m.as_str() == material)
            .count() as u32;
        if count == 0 || wear::roll(chance) >= count {
            continue;
        }
        let Some(game) = Game::new(host) else {
            return;
        };
        let _ = game
            .host
            .summon(game.level.dimension_id(), mob, at, Compound::default());
    }
}

fn may_break(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    struck: f32,
) -> bool {
    let Some(state) = level.block_state(host, pos) else {
        return false;
    };
    let states = host.block_states();
    let Some(hardness) = states.destroy_speed(state) else {
        return false;
    };
    if hardness < 0.0 || struck > hardness * HARDNESS_LIMIT {
        return false;
    }
    states.is_correct_tool_for_drops(state, held) == Some(true)
        && level
            .block_break_speed(host, pos, Some(held))
            .is_some_and(|speed| speed > FASTER)
}

fn struck_axis(eye: Option<[f64; 3]>, dir: [f32; 3], origin: [i32; 3], height: f64) -> usize {
    let eye = eye.unwrap_or([0.0; 3]);
    let mut axis = 1;
    let mut entered = f64::NEG_INFINITY;
    for (i, &d) in dir.iter().enumerate() {
        let d = f64::from(d);
        if d == 0.0 {
            continue;
        }
        let face = f64::from(origin[i]) + if d < 0.0 { 1.0 } else { 0.0 };
        let eye_at = eye[i] + if i == 1 { height } else { 0.0 };
        let t = (face - eye_at) / d;
        if t > entered {
            entered = t;
            axis = i;
        }
    }
    axis
}

fn look_vector(rotation: [f32; 2]) -> [f32; 3] {
    let yaw = rotation[0].to_radians();
    let pitch = rotation[1].to_radians();
    [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]
}
