<<<<<<< HEAD
=======
use rustbm::explosive::Kind;
use rustbm::grenade::{Grenade, has_grenade};
use rustbm::protection::Carrier;
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::Game;
use rustbm::explosive::Kind;
use rustbm::grenade::{Grenade, has_grenade};
use rustbm::protection::Carrier;

use super::blast;
use super::fragment::Engine;
use super::movers::{self, Look, Mover, MoverData};
use super::protection;

const ITEMS: [&str; 7] = [
    "rustbm:condensed_grenade",
    "rustbm:shrapnel_grenade",
    "rustbm:incendiary_grenade",
    "rustbm:chemical_grenade",
    "rustbm:anvil_grenade",
    "rustbm:repulsive_grenade",
    "rustbm:attractive_grenade",
];

const FUSE: &str = "minecraft:entity.tnt.primed";

const BANNED: &str = "Grenades are banned in this region.";

const CLICK: i32 = 1000;

const GRAIN: u32 = 1 << 24;

pub fn register(r: &mut dyn Registrar) {
    for name in ITEMS {
        let item = r.item_key(name);
        r.item_part(item, Part);
    }
}

fn kind_of(game: &Game, stack: &ItemStack) -> Option<Kind> {
    let id = game.item_id(stack.item());
    let index = ITEMS.iter().position(|item| *item == id)?;
    let kind = Kind::from_id(u8::try_from(index).ok()?)?;
    has_grenade(kind).then_some(kind)
}

pub(super) fn banned(host: &dyn ServerHost, dimension: &str, pos: [f64; 3], kind: Kind) -> bool {
    let cell = pos.map(|c| c.floor() as i32);
    protection::banned_carrier(host, dimension, cell, Carrier::Grenade)
        || protection::banned_kind(host, dimension, cell, kind)
}

fn fuse_sound(game: &mut Game, at: [f64; 3]) {
    let roll = f64::from(blast::roll(game, GRAIN)) / f64::from(GRAIN);
    game.play_sound(FUSE, at, 0.5, (0.4 / (roll * 0.4 + 0.8)) as f32);
}

fn fly(host: &mut dyn ServerHost, level: LevelRef, item: String, grenade: Grenade) {
    let rot = [grenade.yaw as f32, grenade.pitch as f32];
    let mover = Mover::new(
        Look::Item(item),
        grenade.pos,
        grenade.motion,
        rot,
        MoverData::Grenade(grenade),
    );
    movers::spawn(host, level, mover);
}

fn throw(host: &mut dyn ServerHost, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
    let kind = kind_of(&game, event.stack)?;
    let (feet, sight) = (game.feet(), game.sight());
    let Some([eye, _]) = sight else {
        return Some(InteractionResult::Success);
    };
    let (Some(feet), Some([yaw, pitch])) = (feet, game.look()) else {
        return Some(InteractionResult::Success);
    };
    if banned(&*game.host, game.level.dimension_id(), feet, kind) {
        game.native_chat(BANNED);
        return Some(InteractionResult::Success);
    }
    let item = game.item_id(event.stack.item());
    if !game.consume_held() {
        return Some(InteractionResult::Success);
    }
    fuse_sound(&mut game, feet);
    let grenade = {
        let mut scene = Engine::new(&mut game, &[]);
        Grenade::thrown(&mut scene, kind, eye, f64::from(yaw), f64::from(pitch))
    };
    let level = game.level;
    fly(game.host, level, item, grenade);
    Some(InteractionResult::Success)
}

struct Part;

#[mod_api::horizon_part]
impl ItemPart for Part {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        throw(host, event)
    }

    fn dispense_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut DispenseItemEvent<'_>,
    ) -> Option<Dispensed> {
        let level = host.level(event.dimension)?;
        let mut game = Game::at(host, level);
        let kind = kind_of(&game, event.stack)?;
        let item = game.item_id(event.stack.item());
        let [nx, ny, nz] = event.facing.normal();
        let [x, y, z] = event.pos;
        let front = [x + nx, y + ny, z + nz].map(|c| f64::from(c) + 0.5);
        let grenade = {
            let mut scene = Engine::new(&mut game, &[]);
            Grenade::dispensed(&mut scene, kind, front, [f64::from(nx), f64::from(nz)])
        };
        fuse_sound(&mut game, front);
        fly(game.host, level, item, grenade);
        Some((event.stack.clone().shrink(1), CLICK))
    }
}
