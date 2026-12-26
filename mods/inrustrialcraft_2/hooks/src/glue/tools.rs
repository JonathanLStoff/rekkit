//! The hand tools that work on the mod's own blocks: the treetap, the insulation cutter and the
//! painters.

use super::{items, kit, net};
use ic2::Direction;
use ic2::energy::cable::Kind;
use mod_api::*;
use rekkit_core::frequency::DyeColor;
use rekkit_hooks::{Game, game};

const TREETAP: &str = "inrustrialcraft_2:treetap";
const ELECTRIC_TREETAP: &str = "inrustrialcraft_2:electric_treetap";
const CUTTER: &str = "inrustrialcraft_2:insulation_cutter";
const RUBBER: &str = "inrustrialcraft_2:rubber";
const RESIN: &str = "inrustrialcraft_2:sticky_resin";
const WOOD: &str = "inrustrialcraft_2:rubber_wood";
/// `ItemTreetapElectric`: EU for a hole.
const EU_PER_TAP: i32 = 50;
const REFILL: &str = "autoRefill";
const PAINTER_USES: i32 = 32;

pub fn register(r: &mut dyn Registrar) {
    for name in ["treetap", "electric_treetap", "insulation_cutter"] {
        let item = r.item_key(&format!("inrustrialcraft_2:{name}"));
        r.item_part(item, HandTool);
    }
    for dye in (0..16).map(DyeColor::from_u8) {
        let item = r.item_key(&format!("inrustrialcraft_2:{}_painter", dye.id()));
        r.item_part(item, Painter(dye.id()));
    }
    let wood = r.block_key(WOOD);
    r.block_part(wood, Wood);
}

struct HandTool;

#[mod_api::horizon_part]
impl ItemPart for HandTool {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let id = game.item_id(event.stack.item());
        let done = if id == CUTTER {
            insulate(&mut game, event.pos)
        } else {
            tap(&mut game, event.pos, event.face, &id)
        };
        done.then_some(InteractionResult::Success)
    }
}

/// `ItemTreetap#attemptExtract`. The hole's side is in the block: `wet` is full of resin
/// (metadata 2 to 5) and goes `dry` (8 to 11), which gives a last drop or closes, 1 in 5 each.
fn tap(game: &mut Game, pos: [i32; 3], face: [i32; 3], id: &str) -> bool {
    if game.native_block(pos) != WOOD {
        return false;
    }
    // The cost and the damage come on any click on rubber wood, hole or not (ItemTreetapElectric#a).
    if id == ELECTRIC_TREETAP {
        if !items::spend(game, EU_PER_TAP) {
            return false;
        }
    } else if id == TREETAP {
        game.damage_held(1);
    }
    let Some(hole) = game.native_block_property(pos, "hole") else {
        return true;
    };
    let Some((state, side)) = hole.split_once('_') else {
        return true;
    };
    let hit = Direction::ALL
        .into_iter()
        .find(|&d| game::face(d).normal() == face);
    if hit.map(super::label) != Some(side) {
        return true;
    }
    let resin = if state == "wet" {
        game.native_set_block_property(pos, "hole", &format!("dry_{side}"));
        1 + kit::roll(game, 3)
    } else {
        if kit::roll(game, 5) == 0 {
            game.native_set_block_property(pos, "hole", "none");
        }
        u32::from(kit::roll(game, 5) == 0)
    };
    if resin > 0 {
        let [x, y, z] = face;
        let front = [pos[0] + x, pos[1] + y, pos[2] + z];
        game.pop_resource(front, kit::made(RESIN, resin));
        kit::sound(game, pos, "tools.treetap");
    }
    true
}

/// `ItemToolCutter`: one rubber from the player around the cable.
fn insulate(game: &mut Game, pos: [i32; 3]) -> bool {
    let Some(kind) = Kind::from_id(&game.native_block(pos)).and_then(Kind::insulated) else {
        return false;
    };
    if !game.is_creative() && !take_one(game, RUBBER) {
        return false;
    }
    swap(game, pos, kind);
    game.damage_held(1);
    true
}

/// `cutInsulationFrom`: a left click with the cutter.
pub fn strip(host: &mut dyn ServerHost, pos: [i32; 3]) -> bool {
    let Some(player) = host.acting_player() else {
        return false;
    };
    let entity = host.living(player.entity());
    let held = entity.and_then(|living| living.equipment(&*host, EquipmentSlot::MainHand));
    let Some(game) = Game::new(host) else {
        return false;
    };
    let game = &mut game.with_player(player.uuid(), held.as_ref());
    let holds = game.held().is_some_and(|held| held.item == CUTTER);
    let kind = Kind::from_id(&game.native_block(pos)).and_then(Kind::stripped);
    let (true, Some(kind)) = (holds, kind) else {
        return false;
    };
    swap(game, pos, kind);
    game.pop_resource(pos, kit::made(RUBBER, 1));
    game.damage_held(3);
    kit::sound(game, pos, "tools.insulation_cutters");
    true
}

/// Another cable in the same place, in the same colour if it takes one.
fn swap(game: &mut Game, pos: [i32; 3], kind: Kind) {
    let color = game.native_block_property(pos, "color");
    game.set_block(pos, &format!("inrustrialcraft_2:{}", kind.name()));
    if let Some(color) = color.filter(|_| kind.takes_paint()) {
        game.native_set_block_property(pos, "color", &color);
    }
    net::changed();
}

/// Takes one `item` out of the player's inventory.
fn take_one(game: &mut Game, item: &str) -> bool {
    for slot in 0..36 {
        if let Some(mut stack) = game.slot(slot).filter(|stack| stack.item == item) {
            stack.count -= 1;
            game.set_slot(slot, Some(&stack).filter(|stack| stack.count > 0));
            return true;
        }
    }
    false
}

/// `ItemToolPainter`, by the name of its dye.
struct Painter(&'static str);

/// The one vanilla block it colours is wool.
fn repainted(id: &str, color: &str) -> Option<String> {
    let new = format!("minecraft:{color}_wool");
    (id.starts_with("minecraft:") && id.ends_with("_wool") && new != id).then_some(new)
}

#[mod_api::horizon_part]
impl ItemPart for Painter {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let pos = event.pos;
        let id = game.native_block(pos);
        if let Some(new) = repainted(&id, self.0) {
            game.set_block(pos, &new);
        } else {
            let ours = id.starts_with("inrustrialcraft_2:");
            let cable = Kind::from_id(&id);
            let takes = cable.map_or(id.ends_with("_wall"), Kind::takes_paint);
            let color = game.native_block_property(pos, "color")?;
            if !ours || !takes || color == self.0 {
                return None;
            }
            game.native_set_block_property(pos, "color", self.0);
            net::changed();
        }
        kit::sound(&mut game, pos, "tools.painter");
        self.wear(&mut game, items::flag(event.stack, REFILL));
        game.answer()
    }

    /// The original asks for its mode key; here the player sneaks.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.answered() {
            return Some(InteractionResult::Success);
        }
        if !game.is_sneaking() {
            return None;
        }
        let on = !items::flag(event.stack, REFILL);
        items::change_held(&mut game, |item| items::set_flag(item, REFILL, on));
        let state = if on { "enabled" } else { "disabled" };
        game.native_chat(&format!("Painter automatic refill mode {state}"));
        Some(InteractionResult::Success)
    }
}

/// The colours by a sheep's `Color`.
const WOOLS: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];

/// `onEntityInteract`: a painter colours a sheep.
pub fn paint_sheep(
    host: &mut dyn ServerHost,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    if event.kind != "minecraft:sheep" {
        return None;
    }
    let held = event.stack?;
    let id = held.item().id(&*host).to_string();
    let name = id.strip_prefix("inrustrialcraft_2:")?;
    let color = name.strip_suffix("_painter")?;
    let index = WOOLS.iter().position(|&wool| wool == color)?;
    let sheep = host.entity(event.entity as u32)?;
    let key = "Color";
    let new = Tag::Byte(index as i8);
    if sheep.nbt(host)?.get(&key.into()) == Some(&new) {
        return None;
    }
    let mut paint = Compound::default();
    paint.insert(key.into(), new);
    if !sheep.merge_nbt(host, paint) {
        return None;
    }
    let player = host.acting_player()?.uuid();
    let mut game = Game::new(host)?.with_player(player, Some(held));
    Painter(WOOLS[index]).wear(&mut game, items::flag(held, REFILL));
    Some(InteractionResult::Success)
}

impl Painter {
    /// `damagePainter`: the last use takes a dye of its colour, or leaves a painter without one.
    fn wear(&self, game: &mut Game, refill: bool) {
        if game.is_creative() {
            return;
        }
        let Some(mut held) = game.held().cloned() else {
            return;
        };
        if (held.damage as i32) < PAINTER_USES - 1 {
            game.damage_held(1);
        } else if refill && take_one(game, &format!("minecraft:{}_dye", self.0)) {
            held.damage = 0;
            game.set_held(&held);
        } else {
            game.set_held(&kit::made("inrustrialcraft_2:painter", 1));
        }
    }
}

/// The rubber tree's trunk.
struct Wood;

#[mod_api::horizon_part]
impl BlockPart for Wood {
    /// An empty hole fills again (`BlockRubWood#b`).
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let hole = level.state_property(event.state, "hole");
        let Some(side) = hole.and_then(|hole| hole.strip_prefix("dry_")) else {
            return Flow::Continue;
        };
        let full = format!("wet_{side}");
        let Some(mut random) = level.random() else {
            return Flow::Continue;
        };
        let roll = random.next_int_bound(200).unwrap_or(1);
        level.set_random(random);
        if roll == 0 {
            level.set_block_property([event.pos.x, event.pos.y, event.pos.z], "hole", &full, 3);
        }
        Flow::Continue
    }
}
