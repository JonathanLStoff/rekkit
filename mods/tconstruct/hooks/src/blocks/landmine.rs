use mod_api::*;
use rekkit_hooks::Game;

const MINE: &str = "tconstruct:landmine";
const AIR: &str = "minecraft:air";
const POWER: f32 = 2.0;
const CLICK: &str = "minecraft:block.stone_pressure_plate.click_on";

#[derive(Clone, Copy)]
struct Mine;

#[mod_api::horizon_part]
impl BlockPart for Mine {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let name = match event.context.face.opposite() {
            Direction::Down => "down",
            Direction::Up => "up",
            Direction::North => "north",
            Direction::South => "south",
            Direction::East => "east",
            Direction::West => "west",
        };
        Some(event.state.with(&states, "facing", name).ok())
    }
}

#[derive(Clone, Copy)]
struct Placer {
    item: &'static str,
    trigger: &'static str,
}

#[mod_api::horizon_part]
impl ItemPart for Placer {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.item_id(event.stack.item()) != self.item {
            return None;
        }
        let at: [i32; 3] = std::array::from_fn(|i| event.pos[i] + event.face[i]);
        if game.native_block(event.pos) == AIR || game.native_block(at) != AIR {
            return None;
        }
        let facing = match event.face {
            [0, 1, 0] => "down",
            [0, -1, 0] => "up",
            [0, 0, -1] => "south",
            [0, 0, 1] => "north",
            [1, 0, 0] => "west",
            _ => "east",
        };
        let quarter = game
            .look()
            .map_or(0, |[yaw, _]| (yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3);
        let rotation = ["0", "1", "2", "3"][quarter as usize];
        if !game.set_block_with(
            at,
            MINE,
            &[
                ("facing", facing),
                ("rotation", rotation),
                ("trigger", self.trigger),
            ],
        ) {
            return None;
        }
        game.consume_held();
        game.answer()
    }
}

pub(crate) fn entity_tick(host: &mut dyn ServerHost, entity: u32) {
    let Some(handle) = host.entity(entity) else {
        return;
    };
    let Some([x, y, z]) = handle.position(&*host) else {
        return;
    };
    let player = handle
        .kind(&*host)
        .is_some_and(|kind| kind.id(&*host) == "minecraft:player");
    let feet = [x.floor() as i32, y.floor() as i32, z.floor() as i32];
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.host.living(handle).is_none() {
        return;
    }
    let below = [feet[0], feet[1] - 1, feet[2]];
    let Some(pos) = [feet, below]
        .into_iter()
        .find(|at| game.native_block(*at) == MINE)
    else {
        return;
    };
    let fires = match game.native_block_property(pos, "trigger").as_deref() {
        Some("players") => player,
        Some("mobs") => !player,
        Some("redstone") => false,
        _ => true,
    };
    if fires {
        detonate(&mut game, pos);
    }
}

pub(crate) fn block_tick(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_block(pos) != MINE {
        return;
    }
    let facing = game
        .native_block_property(pos, "facing")
        .unwrap_or_default();
    let delta = offset(&facing);
    let support = [pos[0] + delta[0], pos[1] + delta[1], pos[2] + delta[2]];
    if game.native_block(support) == AIR {
        let drops = game.block_drops(pos);
        spill(&mut game, pos);
        game.set_block(pos, AIR);
        for stack in drops {
            game.pop_resource(pos, stack);
        }
        return;
    }
    if game.level.has_neighbor_signal(&*game.host, pos) {
        detonate(&mut game, pos);
    }
}

fn offset(facing: &str) -> [i32; 3] {
    match facing {
        "up" => [0, 1, 0],
        "north" => [0, 0, -1],
        "south" => [0, 0, 1],
        "east" => [1, 0, 0],
        "west" => [-1, 0, 0],
        _ => [0, -1, 0],
    }
}

fn detonate(game: &mut Game<'_>, pos: [i32; 3]) {
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ];
    game.play_sound(CLICK, at, 0.3, 0.6);
    spill(game, pos);
    game.set_block(pos, AIR);
    let level = game.level;
    let center = [at[0], at[1] + 0.5, at[2]];
    let _ = level.explode(
        game.host,
        None,
        center,
        POWER,
        false,
        ExplosionInteraction::None,
        ExplosionSettings::default(),
    );
}

pub(crate) fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    if game.native_block(pos) != MINE {
        return;
    }
    spill(&mut game, pos);
    let item = match game.native_block_property(pos, "trigger").as_deref() {
        Some("mobs") => "tconstruct:landmine_mobs",
        Some("players") => "tconstruct:landmine_players",
        Some("redstone") => "tconstruct:landmine_redstone",
        _ => "tconstruct:landmine",
    };
    if let Some(key) = game.key(item) {
        let drop = game.stack(&ItemStack::of(key));
        game.pop_resource(pos, drop);
    }
}

fn spill(game: &mut Game<'_>, pos: [i32; 3]) {
    for (slot, item) in game.item_slots(pos).into_iter().enumerate() {
        let Some(item) = item else {
            continue;
        };
        let stack = game.stack(&item);
        game.set_item_slot(pos, slot as u32, None);
        game.pop_resource(pos, stack);
    }
}

pub(crate) fn register(registrar: &mut dyn Registrar) {
    let block = registrar.block_key(MINE);
    registrar.block_part(block, Mine);
    for (item, trigger) in [
        ("tconstruct:landmine_mobs", "mobs"),
        ("tconstruct:landmine_players", "players"),
        ("tconstruct:landmine_redstone", "redstone"),
    ] {
        let key = registrar.item_key(item);
        registrar.item_part(key, Placer { item, trigger });
    }
    super::landmine_menu::register(registrar);
}
