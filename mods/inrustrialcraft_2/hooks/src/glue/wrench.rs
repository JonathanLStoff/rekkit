//! The wrench and the electric wrench (`ItemToolWrench`, `ItemToolWrenchElectric`) on the mod's
//! own machines.

use super::{fields, items, kit, label, net};
use ic2::Direction;
use mod_api::*;
use rekkit_hooks::{Game, game};

const WRENCH: &str = "inrustrialcraft_2:wrench";
const ELECTRIC: &str = "inrustrialcraft_2:electric_wrench";
/// EU for one point of wear.
const EU_PER_POINT: i32 = 50;
/// The wear of taking a machine down, and of doing so with nothing lost.
const REMOVE: i32 = 10;
const LOSSLESS: i32 = 200;
const MODE: &str = "losslessMode";

/// The blocks a wrench works on, with the chance of getting the block itself (`getWrenchDropRate`).
pub const BLOCKS: [(&str, f64); 33] = [
    ("generator", 0.9),
    ("geothermal_generator", 0.9),
    ("water_mill", 0.9),
    ("solar_panel", 0.9),
    ("wind_mill", 0.9),
    ("nuclear_reactor", 0.8),
    ("reactor_chamber", 0.8),
    ("batbox", 1.0),
    ("mfe", 1.0),
    ("mfsu", 1.0),
    ("lv_transformer", 1.0),
    ("mv_transformer", 1.0),
    ("hv_transformer", 1.0),
    ("iron_furnace", 1.0),
    ("electric_furnace", 1.0),
    ("macerator", 0.85),
    ("extractor", 0.85),
    ("compressor", 0.85),
    ("canning_machine", 0.85),
    ("recycler", 0.85),
    ("induction_furnace", 0.8),
    ("mass_fabricator", 0.7),
    ("electrolyzer", 1.0),
    ("miner", 1.0),
    ("pump", 1.0),
    ("magnetizer", 1.0),
    ("terraformer", 1.0),
    ("teleporter", 1.0),
    ("tesla_coil", 1.0),
    ("crop_matron", 1.0),
    ("personal_safe", 1.0),
    ("trade_o_mat", 1.0),
    ("energy_o_mat", 1.0),
];

pub fn register(r: &mut dyn Registrar) {
    for (name, rate) in BLOCKS {
        let block = r.block_key(&format!("inrustrialcraft_2:{name}"));
        r.block_part(block, Wrenched { name, rate });
    }
    let electric = r.item_key(ELECTRIC);
    r.item_part(electric, ElectricWrench);
}

struct Wrenched {
    name: &'static str,
    rate: f64,
}

#[mod_api::horizon_part]
impl BlockPart for Wrenched {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let game = Game::new(host)?;
        let id = game.item_id(held.item());
        if !is_wrench(&id) {
            return None;
        }
        let lossless = id == ELECTRIC && items::flag(held, MODE);
        let mut game = game.with_player(event.click.player, Some(held));
        // ItemToolWrenchElectric.onItemUseFirst: the mode key (sneak here) makes it no wrench on a block.
        if id == ELECTRIC && game.is_sneaking() {
            return None;
        }
        let pos = event.click.pos;
        if !super::personal::may_take(&mut game, pos, event.click.player) {
            game.native_chat("This block belongs to someone else.");
            return Some(InteractionResult::Success);
        }
        if self.name == "personal_safe" && game.item_slots(pos).iter().any(Option::is_some) {
            game.native_chat("Can't wrench non-empty safe");
            return Some(InteractionResult::Success);
        }
        let mut sides = Direction::ALL.into_iter();
        let side = sides.find(|&side| game::face(side).normal() == event.click.hit.face)?;
        if self.name == "terraformer" && fields::eject(&mut game, pos) {
            wear(&mut game, &id, 1);
            kit::sound(&mut game, pos, "tools.wrench");
            return Some(InteractionResult::Success);
        }
        if self.turn(&mut game, pos, side, &id) || self.take(&mut game, pos, &id, lossless) {
            kit::sound(&mut game, pos, "tools.wrench");
        }
        Some(InteractionResult::Success)
    }
}

pub fn is_wrench(id: &str) -> bool {
    id == WRENCH || id == ELECTRIC
}

/// Wears the wrench by `points`; false if the electric one has not the charge.
pub fn wear(game: &mut Game, id: &str, points: i32) -> bool {
    if id == ELECTRIC {
        return items::spend(game, points * EU_PER_POINT);
    }
    game.damage_held(points);
    true
}

impl Wrenched {
    /// Only what gives and takes energy by certain sides turns (`wrenchCanSetFacing`). A sneaking
    /// player turns the front to the far side.
    fn turn(&self, game: &mut Game, pos: [i32; 3], side: Direction, id: &str) -> bool {
        let turns = matches!(self.name, "batbox" | "mfe" | "mfsu" | "energy_o_mat")
            || self.name.ends_with("transformer");
        let side = if game.is_sneaking() {
            side.opposite()
        } else {
            side
        };
        if !turns || kit::facing(game, pos) == side || !wear(game, id, 1) {
            return false;
        }
        game.native_set_block_property(pos, "facing", label(side));
        net::changed();
        true
    }

    fn take(&self, game: &mut Game, pos: [i32; 3], id: &str, lossless: bool) -> bool {
        let sure = lossless && self.rate < 1.0;
        if !wear(game, id, if sure { LOSSLESS } else { REMOVE }) {
            if sure {
                game.native_chat("Not enough energy for lossless wrench operation");
            }
            return false;
        }
        let whole = sure || f64::from(kit::roll(game, 1000)) < self.rate * 1000.0;
        let mut drops = game.block_drops(pos);
        if whole {
            let own = kit::made(&format!("inrustrialcraft_2:{}", self.name), 1);
            match drops.first_mut() {
                Some(first) => *first = own,
                None => drops.push(own),
            }
        }
        game.set_block(pos, "minecraft:air");
        for drop in drops {
            game.pop_resource(pos, drop);
        }
        net::changed();
        true
    }
}

struct ElectricWrench;

#[mod_api::horizon_part]
impl ItemPart for ElectricWrench {
    /// The original asks for its mode key; here the player sneaks.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if !game.is_sneaking() {
            return None;
        }
        let on = !items::flag(event.stack, MODE);
        items::change_held(&mut game, |item| items::set_flag(item, MODE, on));
        let state = if on { "enabled" } else { "disabled" };
        game.native_chat(&format!("Lossless wrench mode {state}"));
        Some(InteractionResult::Success)
    }
}
