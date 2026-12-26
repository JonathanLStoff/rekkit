//! The evertide and volcanite amulets, and the hyperkinetic and catalytic lenses.

use super::catalyst;
use super::charged::{self, Held, Tool};
use super::pay::{self, Coin};
use super::projectile::{self, Shot};
use super::rings;
use mod_api::*;
use rekkit_hooks::Game;

const EVERTIDE: &str = "equivalent_rust_2:evertide_amulet";
const HYPERKINETIC: &str = "equivalent_rust_2:hyperkinetic_lens";
const CATALYTIC: &str = "equivalent_rust_2:catalytic_lens";
const VOLCANITE: &str = "equivalent_rust_2:volcanite_amulet";

pub struct Evertide;
impl Tool for Evertide {
    fn release(&self, game: &mut Game, _held: &mut Held) {
        projectile::launch(game, Shot::Water);
    }
}

pub struct Volcanite;
impl Tool for Volcanite {
    fn release(&self, game: &mut Game, _held: &mut Held) {
        rings::sfx(game, "transmute", 0.6, 1.0);
        projectile::launch(game, Shot::Lava);
    }

    fn extra(&self, game: &mut Game, held: &mut Held) {
        vaporize(game, held.state.charge);
    }
}

pub struct Hyperkinetic;
impl Tool for Hyperkinetic {
    fn release(&self, game: &mut Game, held: &mut Held) {
        rings::sfx(game, "wall", 1.0, 1.0);
        projectile::launch(game, hyperkinetic(held.state.charge));
    }

    fn left_click(&self, game: &mut Game, held: &mut Held) {
        projectile::launch(game, hyperkinetic(held.state.charge));
    }
}

/// `ItemHyperkineticLens.doBreak`: the power is the charge; the fuel is 1, 2, 4 or 6 by charge.
fn hyperkinetic(charge: u8) -> Shot {
    let cost = match charge {
        0 => 1,
        1 => 2,
        2 => 4,
        _ => 6,
    };
    hyperkinesis(charge, cost)
}

/// `ItemHyperCatalyst.doBreak`: the power is half the charge, rounded up; each charge above 2, 4 and 6 adds fuel.
fn catalytic(charge: u8) -> Shot {
    let cost = 1 + u8::from(charge > 2) + u8::from(charge > 4) + u8::from(charge > 6);
    hyperkinesis(charge.div_ceil(2), cost)
}

fn hyperkinesis(power: u8, cost: u8) -> Shot {
    Shot::Hyperkinesis { power, cost }
}

/// `ItemHyperCatalyst.doRelease`: the shot, and the release key's wall sound.
pub struct Catalytic;
impl Tool for Catalytic {
    fn release(&self, game: &mut Game, held: &mut Held) {
        rings::sfx(game, "wall", 1.0, 1.0);
        projectile::launch(game, catalytic(held.state.charge));
    }
}

/// The item part of the catalytic lens: a right click on a block sweeps from the block, in air from the player.
pub struct CatalyticUse;

#[mod_api::horizon_part]
impl ItemPart for CatalyticUse {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        catalyst::Use.use_on(host, event)
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        catalyst::air_use(host, event)
    }
}

/// The item part of the evertide amulet: its right click on a block places water.
pub struct EvertideUse;

#[mod_api::horizon_part]
impl ItemPart for EvertideUse {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        // The original has no off hand, and the state goes back to the main one.
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let mut held = charged::state_of(&game, event.stack)?;
        let target = if game.native_block(event.pos) == "minecraft:snow" {
            event.pos
        } else {
            [
                event.pos[0] + event.face[0],
                event.pos[1] + event.face[1],
                event.pos[2] + event.face[2],
            ]
        };
        // A charged amulet spreads over a 3 x 3 square at the target (the original's aim 0 shape only).
        let reach = if held.state.charge > 0 { 1 } else { 0 };
        let mut placed = false;
        for dx in -reach..=reach {
            for dz in -reach..=reach {
                let cell = [target[0] + dx, target[1], target[2] + dz];
                if !matches!(
                    game.native_block(cell).as_str(),
                    "minecraft:air" | "minecraft:snow"
                ) || !may_change(&game, cell)
                {
                    continue;
                }
                placed |= game.set_block(cell, "minecraft:water");
            }
        }
        held.state.charge = 0;
        put_back(&mut game, event.stack, &held);
        Some(if placed {
            InteractionResult::Success
        } else {
            InteractionResult::Fail
        })
    }

    /// The right click in air: the block the look ray hits (liquids passed through) gets water on the
    /// face it was entered from, if that cell is air or snow.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let target = air_target(&game)?;
        if !matches!(
            game.native_block(target).as_str(),
            "minecraft:air" | "minecraft:snow"
        ) || !may_change(&game, target)
        {
            return Some(InteractionResult::Fail);
        }
        game.set_block(target, "minecraft:water");
        Some(InteractionResult::Success)
    }
}

/// The cell in front of the first solid block the look ray meets within 5 blocks, or None.
fn air_target(game: &Game) -> Option<[i32; 3]> {
    let [eye, look] = game.sight()?;
    let cell_at =
        |t: f64| std::array::from_fn::<i32, 3, _>(|k| (eye[k] + look[k] * t).floor() as i32);
    let mut from = cell_at(0.0);
    for i in 1..=50 {
        let cell = cell_at(f64::from(i) * 0.1);
        if !matches!(
            game.native_block(cell).as_str(),
            "minecraft:air" | "minecraft:water" | "minecraft:lava"
        ) {
            return Some(from);
        }
        from = cell;
    }
    None
}

/// The item part of the volcanite amulet: its right click in air places lava on the face it hits.
pub struct VolcaniteUse;

#[mod_api::horizon_part]
impl ItemPart for VolcaniteUse {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let target = air_target(&game)?;
        if !matches!(
            game.native_block(target).as_str(),
            "minecraft:air" | "minecraft:snow"
        ) || !may_change(&game, target)
            || !pay::pay(
                &mut game,
                &[
                    Coin::Klein(64),
                    Coin::Items("minecraft:redstone", 1),
                    Coin::Items("minecraft:charcoal", 2),
                ],
            )
        {
            return Some(InteractionResult::Fail);
        }
        game.set_block(target, "minecraft:lava");
        Some(InteractionResult::Success)
    }
}

/// The item part of the hyperkinetic lens: its right click throws the shot.
pub struct HyperkineticUse;

#[mod_api::horizon_part]
impl ItemPart for HyperkineticUse {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        // The original has no off hand, and the state goes back to the main one.
        if event.hand != Hand::Main {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let held = charged::state_of(&game, event.stack)?;
        rings::sfx(&mut game, "wall", 1.0, 1.0);
        projectile::launch(&mut game, hyperkinetic(held.state.charge));
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let evertide = r.item_key(EVERTIDE);
    r.item_part(evertide, EvertideUse);
    let volcanite = r.item_key(VOLCANITE);
    r.item_part(volcanite, VolcaniteUse);
    let lens = r.item_key(HYPERKINETIC);
    r.item_part(lens, HyperkineticUse);
    let catalytic = r.item_key(CATALYTIC);
    r.item_part(catalytic, CatalyticUse);
}

/// The extra key: every water block in the cube of radius 1 + charge around the player becomes air.
fn vaporize(game: &mut Game, charge: u8) {
    let Some(feet) = game.feet() else {
        return;
    };
    let centre = [
        feet[0].floor() as i32,
        feet[1].floor() as i32,
        feet[2].floor() as i32,
    ];
    let reach = i32::from(charge) + 1;
    for dx in -reach..=reach {
        for dy in -reach..=reach {
            for dz in -reach..=reach {
                let pos = [centre[0] + dx, centre[1] + dy, centre[2] + dz];
                if game.native_block(pos) == "minecraft:water" && may_change(game, pos) {
                    game.set_block(pos, "minecraft:air");
                }
            }
        }
    }
}

/// Whether the acting player may change `pos`: spawn protection, the world border and adventure mode.
fn may_change(game: &Game, pos: [i32; 3]) -> bool {
    let Some(player) = game.player().and_then(|id| game.host.player(id)) else {
        return false;
    };
    player.may_interact(&*game.host, pos).unwrap_or(false)
        && player.may_build(&*game.host).unwrap_or(false)
}

/// Puts the stack back in the main hand with its charge state written.
fn put_back(game: &mut Game, stack: &ItemStack, held: &Held) {
    let mut next = stack.clone();
    charged::save(game, &mut next, held);
    let copy = game.stack(&next);
    game.set_held(&copy);
}
