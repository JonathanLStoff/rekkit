use mod_api::*;
use rekkit_hooks::Game;
use std::sync::atomic::{AtomicBool, Ordering};

const NAMESPACE: &str = "thermal_foundation:";
const PLANT_TAGS: [&str; 3] = ["minecraft:leaves", "minecraft:crops", "minecraft:flowers"];
const PLANT_BLOCKS: [&str; 5] = [
    "minecraft:short_grass",
    "minecraft:tall_grass",
    "minecraft:fern",
    "minecraft:large_fern",
    "minecraft:web",
];

static ACTIVE: AtomicBool = AtomicBool::new(false);

fn is_sickle(host: &dyn Host, held: &ItemStack) -> bool {
    held.item()
        .id(host)
        .strip_prefix(NAMESPACE)
        .is_some_and(|kind| kind.ends_with("_sickle"))
}

fn is_plant(game: &Game<'_>, pos: [i32; 3]) -> bool {
    if !game.is_loaded(pos) {
        return false;
    }
    if PLANT_BLOCKS.contains(&game.native_block(pos).as_str()) {
        return true;
    }
    let Some(block) = game.level.block(&*game.host, pos) else {
        return false;
    };
    PLANT_TAGS
        .iter()
        .any(|tag| game.host.block_in_tag(block, tag) == Some(true))
}

pub fn break_block(host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) {
    if event.cancelled || ACTIVE.load(Ordering::Relaxed) {
        return;
    }
    let Some(player) = host.acting_player() else {
        return;
    };
    let uuid = player.uuid();
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let Some(held) = living.equipment(&*host, EquipmentSlot::MainHand) else {
        return;
    };
    if !is_sickle(&*host, &held) {
        return;
    }
    let origin = event.pos;
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(uuid, Some(&held));
    if !is_plant(&game, origin) {
        return;
    }
    ACTIVE.store(true, Ordering::Relaxed);
    let mut broke = false;
    for pos in tf::tools::sickle_area(origin) {
        if pos == origin || !is_plant(&game, pos) {
            continue;
        }
        let _ = player.destroy_block(game.host, pos, true);
        broke = true;
    }
    ACTIVE.store(false, Ordering::Relaxed);
    if broke {
        game.damage_held(1);
    }
}
