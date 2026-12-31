//! The pranks with the place a player is in: snow, a pearl that takes them along, a box of dirt,
//! and ice high over the ground. They only fill air.

use mod_api::*;
use ox::enchant::pranks::places::{
    PEARL_OVER, SNOW_OVER, SNOWBALLS, TORCH_FACES, encased, ice, over, pearl, platform, snowball,
    torch,
};

use crate::enchant::registry::Actions;

pub const PRANKS: Actions = &[
    ("snowballs", snowballs),
    ("teleport", teleport),
    ("encase", encase),
    ("skyblock", skyblock),
];

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// Something thrown from so far over the player's feet.
fn throw(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    kind: &str,
    up: f64,
    motion: fn([f64; 2]) -> [f64; 3],
) -> Option<EntityRef> {
    let level = player.level(&*host)?;
    let [x, y, z] = player.entity().position(&*host)?;
    let sideways = level.with_random(host, |random| {
        [random.next_gaussian(), random.next_gaussian()]
    });
    let way = motion(sideways.unwrap_or_default()).map(|part| Tag::Double(part.to_bits()));
    let mut nbt = Compound::default();
    nbt.insert("Motion".into(), Tag::List(way.into_iter().collect()));
    let id = host.summon(level.dimension_id(), kind, [x, y + up, z], nbt)?;
    host.entity(id)
}

/// They are nobody's.
fn snowballs(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let mut thrown = 0;
    for _ in 0..SNOWBALLS {
        thrown +=
            u32::from(throw(host, player, "minecraft:snowball", SNOW_OVER, snowball).is_some());
    }
    if thrown < SNOWBALLS {
        log::debug!("{thrown} snowballs of {SNOWBALLS} were thrown");
    }
    true
}

/// The pearl is the player's: it takes them to where it lands.
fn teleport(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let Some(thrown) = throw(host, player, "minecraft:ender_pearl", PEARL_OVER, pearl) else {
        return false;
    };
    let owned = host
        .projectile(thrown)
        .is_some_and(|thrown| thrown.set_owner(host, Some(player.entity())));
    if !owned {
        log::warn!("the pearl of a prank is nobody's");
        thrown.discard(host);
    }
    owned
}

/// The cell the player's feet are in.
fn feet(host: &dyn ServerHost, player: PlayerRef) -> Option<[i32; 3]> {
    let at = player.entity().position(host)?;
    Some(at.map(|c| c.floor() as i32))
}

fn is_air(host: &dyn ServerHost, level: LevelRef, cell: [i32; 3]) -> bool {
    let state = level.block_state(host, cell);
    state.and_then(|state| host.block_states().is_air(state)) == Some(true)
}

fn block(host: &dyn ServerHost, name: &str) -> Option<BlockState> {
    BlockState::of(&host.block_states(), host.block_key(name)?, &[]).ok()
}

fn set(host: &mut dyn ServerHost, level: LevelRef, cell: [i32; 3], state: BlockState) -> bool {
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    level.set_block(host, cell, state, flags) == Ok(true)
}

fn encase(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    build_box(host, player).is_some()
}

fn build_box(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let level = player.level(&*host)?;
    let feet = feet(&*host, player)?;
    let dirt = block(&*host, "minecraft:dirt")?;
    for cell in encased(feet) {
        if is_air(&*host, level, cell) {
            set(host, level, cell, dirt);
        }
    }
    let cell = torch(feet);
    if is_air(&*host, level, cell)
        && let Some(light) = light(&*host, level, cell)
    {
        set(host, level, cell, light);
    }
    Some(())
}

/// The torch as it can be in the cell: on a wall, else on the ground.
fn light(host: &dyn ServerHost, level: LevelRef, cell: [i32; 3]) -> Option<BlockState> {
    let on_wall = block(host, "minecraft:wall_torch")?;
    let states = host.block_states();
    let on_walls = TORCH_FACES
        .iter()
        .filter_map(|face| on_wall.with(&states, "facing", face).ok());
    let mut ways = on_walls.chain(block(host, "minecraft:torch"));
    ways.find(|&way| level.can_survive(host, cell, way) == Ok(true))
}

fn skyblock(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    lift(host, player).is_some()
}

fn lift(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let level = player.level(&*host)?;
    let kind = level.dimension_type(&*host)?;
    // The End of today has light from its sky, the original's has none.
    if !kind.has_skylight || kind.has_ceiling || kind.skybox == "end" {
        return None;
    }
    let (bottom, height) = level.height(&*host)?;
    let middle = platform(feet(&*host, player)?, bottom + height);
    let cells = ice(middle);
    if !cells.iter().all(|&cell| is_air(&*host, level, cell)) {
        return None;
    }
    let (frozen, air) = (
        block(&*host, "minecraft:ice")?,
        block(&*host, "minecraft:air")?,
    );
    let set_all = |host: &mut dyn ServerHost, state| {
        cells
            .iter()
            .filter(|&&cell| set(host, level, cell, state))
            .count()
    };
    if set_all(host, frozen) == cells.len() && player.entity().teleport_to(host, over(middle), None)
    {
        return Some(());
    }
    log::warn!("nobody can stand at {middle:?}");
    set_all(host, air);
    None
}
