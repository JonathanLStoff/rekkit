use crate::{network, security, tools};
use mod_api::*;
use mrfs::access::{Card, Right};
use rekkit_hooks::{Game, Stack, machine};

pub const MACHINES: [&str; 10] = [
    "mrfs:capacitor",
    "mrfs:extractor",
    "mrfs:converter",
    "mrfs:projector",
    "mrfs:security_station",
    "mrfs:security_storage",
    "mrfs:defence_station",
    "mrfs:control_system",
    "mrfs:reactor_cooler",
    "mrfs:reactor_monitor",
];
const ACTIVE: &str = "active";
const SAVED: &str = "mrfs:active";
const WRENCH: &str = "mrfs:wrench";
const ON: &str = "true";
const OFF: &str = "false";
const LOCKED: [&str; 3] = [
    "mrfs:projector",
    "mrfs:security_station",
    "mrfs:defence_station",
];

pub fn register(r: &mut dyn Registrar) {
    for name in MACHINES {
        let block = r.block_key(name);
        r.block_part(block, Frame);
    }
}

pub fn set_active(game: &mut Game, pos: [i32; 3], active: bool) {
    let value = if active { ON } else { OFF };
    game.native_set_block_property(pos, ACTIVE, value);
}

pub fn sync_active(game: &mut Game, pos: [i32; 3], nbt: &Compound) {
    if let Some(active) = machine::get::<bool>(nbt, SAVED) {
        set_active(game, pos, active);
    }
}

pub fn allowed(game: &mut Game, pos: [i32; 3], player: u128) -> bool {
    let slots = game.item_slots(pos);
    let id = game
        .native_with_mod_block_entity(pos, |entity| machine::get::<i32>(&entity.nbt, network::ID))
        .flatten()
        .unwrap_or(0);
    allowed_with(game, pos, &slots, id, player)
}

pub fn allowed_with(
    game: &mut Game,
    pos: [i32; 3],
    slots: &[Option<ItemStack>],
    id: i32,
    player: u128,
) -> bool {
    let linked = slots
        .iter()
        .flatten()
        .find_map(|stack| match security::card(stack) {
            Some(Card::SecurityLink { station_id }) => i32::try_from(station_id).ok(),
            _ => None,
        });
    if let Some(station) = linked {
        return security::may(game, station, player, Right::Eb);
    }
    security::may_at(game, pos, id, player, Right::Eb)
}

fn is_wrench(id: &str) -> bool {
    id == WRENCH || rekkit_core::materials::is_wrench(id)
}

pub(crate) fn horizontal(yaw: f32) -> &'static str {
    match (yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
        0 => "north",
        1 => "east",
        2 => "south",
        _ => "west",
    }
}

pub fn running(game: &Game, pos: [i32; 3]) -> bool {
    game.native_block_property(pos, ACTIVE).as_deref() == Some(ON)
}

pub fn locked(game: &Game, pos: [i32; 3]) -> bool {
    LOCKED.contains(&game.native_block(pos).as_str()) && running(game, pos)
}

pub fn rotate(game: &mut Game, pos: [i32; 3], normal: [i32; 3]) -> bool {
    if locked(game, pos) {
        return false;
    }
    game.native_set_block_property(pos, "facing", face_name(normal));
    true
}

pub fn face_name(normal: [i32; 3]) -> &'static str {
    match normal {
        [0, 0, -1] => "north",
        [0, 0, 1] => "south",
        [-1, 0, 0] => "west",
        [1, 0, 0] => "east",
        [0, 1, 0] => "up",
        _ => "down",
    }
}

pub fn take(game: &mut Game, pos: [i32; 3], block: &str) {
    let own = Stack {
        item: block.to_string(),
        count: 1,
        damage: 0,
        extra: None,
    };
    let mut drops = game.block_drops(pos);
    match drops.first_mut() {
        Some(first) => *first = own,
        None => drops.push(own),
    }
    game.set_block(pos, "minecraft:air");
    for drop in drops {
        game.pop_resource(pos, drop);
    }
}

struct Frame;

#[mod_api::horizon_part]
impl BlockPart for Frame {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let pitch = event.context.pitch;
        let facing = if pitch > 45.0 {
            "up"
        } else if pitch < -45.0 {
            "down"
        } else {
            horizontal(event.context.yaw)
        };
        Some(
            event
                .state
                .with(&level.block_states(), "facing", facing)
                .ok(),
        )
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let game = Game::new(host)?;
        let id = game.item_id(held.item());
        let pos = event.click.pos;
        if let Some(action) = tools::action_of(&game, held) {
            let player = event.click.player;
            let mut game = game.with_player(player, Some(held));
            return tools::act(&mut game, action, pos, event.click.hit.face, player)
                .then(|| game.answer())
                .flatten();
        }
        if !is_wrench(&id) {
            return None;
        }
        let block = game.native_block(pos);
        if !MACHINES.contains(&block.as_str()) {
            return None;
        }
        let player = event.click.player;
        let mut game = game.with_player(player, Some(held));
        if !allowed(&mut game, pos, player) {
            return Some(InteractionResult::Success);
        }
        if game.is_sneaking() {
            if !running(&game, pos) {
                take(&mut game, pos, &block);
            }
        } else {
            rotate(&mut game, pos, event.click.hit.face);
        }
        Some(InteractionResult::Success)
    }
}
