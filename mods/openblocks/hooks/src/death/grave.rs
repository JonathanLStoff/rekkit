//! The grave in the world (`BlockGrave`, `TileEntityGrave`).

use mod_api::*;
use ox::base::config;
use ox::base::facing::towards_player;
use ox::death::grave::{
    GUARDED, GUARDS, Guard, Light, MESSAGE, NAME, ON_SOIL, SLOTS, STORM, WEAR, is_dark, is_soil,
};
use rekkit_hooks::game::Game;

pub const GRAVE: &str = "openblocks:grave";

const FACING: &str = "facing";
const SHOVELS: &str = "minecraft:shovels";
/// Ticks before what falls out of a robbed grave can be picked up.
const PICKUP_DELAY: u32 = 10;
const ARMS: [EquipmentSlot; 6] = [
    EquipmentSlot::MainHand,
    EquipmentSlot::OffHand,
    EquipmentSlot::Feet,
    EquipmentSlot::Legs,
    EquipmentSlot::Chest,
    EquipmentSlot::Head,
];

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let entity = r.block_entity_type("grave").blocks(&["grave"]).build();
    if let Err(error) = r.block_entity_part(&entity, Grave) {
        log::error!("{GRAVE}: {error:?}");
    }
    // No side takes or gives: a hopper does not rob a grave.
    let block = r.block_key(GRAVE);
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: None,
            faces: std::array::from_fn(|_| Vec::new()),
            inputs: Vec::new(),
            outputs: Vec::new(),
        },
    );
}

/// The longest name that is drawn: a command can write any.
const LONGEST: usize = 256;

pub fn name_of(data: &Compound) -> String {
    match data.get(&NAME.into()) {
        Some(Tag::String(name)) => name.to_string_lossy().chars().take(LONGEST).collect(),
        _ => String::new(),
    }
}

/// A grave that does not say it stands on soil, as the original's new one.
pub fn is_on_soil(data: &Compound) -> bool {
    !matches!(data.get(&ON_SOIL.into()), Some(Tag::Byte(0)))
}

fn write_soil(data: &mut Compound, on_soil: bool) {
    data.insert(ON_SOIL.into(), Tag::Byte(on_soil.into()));
}

fn soil_below(game: &Game, [x, y, z]: [i32; 3]) -> bool {
    is_soil(&game.native_block([x, y - 1, z]))
}

/// Writes on the grave at `pos` whose it is. False if there is no grave.
pub fn inscribe(game: &mut Game, pos: [i32; 3], name: &str, message: Option<&str>) -> bool {
    let on_soil = soil_below(game, pos);
    let written = game.native_with_mod_block_entity(pos, |entity| {
        entity.nbt.insert(NAME.into(), Tag::String(name.into()));
        write_soil(&mut entity.nbt, on_soil);
        if let Some(message) = message {
            let message = Tag::String(message.into());
            entity.nbt.insert(MESSAGE.into(), message);
        }
    });
    game.sync(pos);
    written.is_some()
}

struct Grave;

#[mod_api::horizon_part]
impl BlockPart for Grave {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = towards_player(event.context.yaw);
        Some(event.state.with(&level.block_states(), FACING, facing).ok())
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let placer = event
            .placer
            .and_then(|placer| host.living(placer)?.player(&*host))
            .filter(|player| player.is_fake(&*host) != Some(true));
        let Some(player) = placer else {
            return;
        };
        let given = event.stack.and_then(given_name);
        let name = given.or_else(|| player.name(&*host)).unwrap_or_default();
        // As in the original, it gets a copy of what its maker carries; who has no creative mode
        // would double his things.
        let creative = player.is_creative(&*host) == Some(true);
        let carried = creative.then(|| player.inventory_slots(&*host)).flatten();
        let mut game = Game::at(host, event.level);
        if !inscribe(&mut game, event.pos, &name, None) {
            return;
        }
        for (slot, stack) in carried.unwrap_or_default() {
            game.set_item_slot(event.pos, slot, Some(stack));
        }
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // The original has no off hand.
        if event.click.hand != Hand::Main {
            return None;
        }
        let player = host.player(event.click.player)?;
        let is_shovel = event
            .click
            .stack
            .is_some_and(|held| is_shovel(&*host, held.item()));
        let mut game = Game::new(host)?;
        if is_shovel {
            rob(&mut game, event.click.pos, player);
        } else {
            tell(&mut game, event.click.pos, player);
        }
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        tell(&mut Game::new(host)?, event.click.pos, player);
        Some(InteractionResult::Success)
    }

    fn can_entity_destroy(&self, _: &dyn Host, _: &mut CanEntityDestroyEvent) -> Option<bool> {
        Some(false)
    }
}

/// The name an anvil gave the item.
fn given_name(stack: &ItemStack) -> Option<String> {
    let name = stack.components()?.as_nbt().get(&NAMED.into())?;
    Some(words(name)).filter(|name| !name.is_empty())
}

const NAMED: &str = "minecraft:custom_name";

/// The words of a saved text.
fn words(text: &Tag) -> String {
    match text {
        Tag::String(line) => line.to_string_lossy(),
        Tag::List(texts) => texts.iter().map(words).collect(),
        Tag::Compound(text) => ["text", "extra"]
            .into_iter()
            .filter_map(|key| text.get(&key.into()))
            .map(words)
            .collect(),
        _ => String::new(),
    }
}

fn is_shovel(host: &dyn Host, item: ItemKey) -> bool {
    let tags = host.tags();
    let tag = Identifier::parse(SHOVELS).ok();
    let tag = tag.and_then(|tag| tags.key(&tag));
    tag.and_then(|tag| tags.is_in_tag(item, tag)) == Some(true)
}

fn tell(game: &mut Game, pos: [i32; 3], player: PlayerRef) -> Option<()> {
    let entity = game.host.block_entity(game.level, pos)?;
    let message = match entity.data(&*game.host)?.get(&MESSAGE.into())? {
        Tag::String(message) => message.to_string_lossy(),
        _ => return None,
    };
    let text = game.host.text_from_json(&message).ok().flatten()?;
    player.tell(game.host, text).ok();
    None
}

fn rob(game: &mut Game, pos: [i32; 3], player: PlayerRef) -> Option<()> {
    let level = game.level;
    let mut robbed = false;
    for (slot, stack) in (0..).zip(game.item_slots(pos)) {
        let Some(stack) = stack else {
            continue;
        };
        if !game.set_item_slot(pos, slot, None) {
            log::warn!("slot {slot} of the grave at {pos:?} does not give its stack");
            continue;
        }
        robbed = true;
        drop_near(game, pos, stack);
    }
    if !robbed {
        return None;
    }
    if let Some(dirt) = game.host.block_state_id("minecraft:dirt") {
        let _ = level.block_break_effect(game.host, pos, dirt);
    }
    let chance = config::settings().graves.special_action_frequency;
    let roll = level.with_random(game.host, |random| random.next_double())?;
    if roll < chance {
        storm(game, player);
    }
    let robber = game.host.living(player.entity())?;
    robber.hurt_and_break(game.host, EquipmentSlot::MainHand, WEAR);
    None
}

/// `BlockUtils.dropItemStackInWorld`: somewhere within the block. A stack that does not start there
/// pops out as a block's own drop.
pub fn drop_near(game: &mut Game, pos: [i32; 3], stack: ItemStack) {
    let level = game.level;
    let near = level.with_random(game.host, |random| {
        pos.map(|at| f64::from(at) + f64::from(random.next_float()) * 0.7 + 0.15)
    });
    let [x, y, z] = near.unwrap_or_else(|| pos.map(|at| f64::from(at) + 0.5));
    let dropped = level.spawn_item(game.host, x, y, z, stack.clone(), PICKUP_DELAY);
    if !matches!(dropped, Ok(Some(_))) {
        log::warn!("a stack did not start at {x} {y} {z}: {dropped:?}");
        if let Err(error) = level.pop_resource(game.host, pos, stack) {
            log::error!("a stack is lost at {pos:?}: {error:?}");
        }
    }
}

/// The dead do not like it.
fn storm(game: &mut Game, player: PlayerRef) {
    let level = game.level;
    if let Some(at) = player.entity().position(&*game.host) {
        level.play_sound(
            game.host,
            "openblocks:grave.rob",
            at,
            SoundSource::Players,
            1.0,
            1.0,
        );
    }
    level.set_weather(game.host, 0, STORM, true, true);
}

#[mod_api::horizon_part]
impl BlockEntityPart for Grave {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut data = Compound::default();
        data.insert(NAME.into(), Tag::String("".into()));
        write_soil(&mut data, true);
        Some(data)
    }

    /// A client sees whose it is and what it stands on, not what lies in it.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        let name = name_of(&event.entity.nbt);
        sent.insert(NAME.into(), Tag::String(name.as_str().into()));
        write_soil(&mut sent, is_on_soil(&event.entity.nbt));
        Some(sent)
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let was = is_on_soil(&event.entity.nbt);
        let Some(mut game) = Game::new(host) else {
            return;
        };
        call_guard(&mut game, event.pos);
        let on_soil = soil_below(&game, event.pos);
        if on_soil == was && event.entity.nbt.contains_key(&ON_SOIL.into()) {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        write_soil(&mut event.entity.nbt, on_soil);
        game.sync(event.pos);
    }
}

/// Now and then something stands up from a grave in the dark.
fn call_guard(game: &mut Game, pos: [i32; 3]) -> Option<()> {
    let settings = config::settings();
    let graves = &settings.graves;
    let level = game.level;
    if !graves.spawn_skeletons || level.difficulty(&*game.host) == Some("peaceful") {
        return None;
    }
    let roll = level.with_random(game.host, |random| random.next_double())?;
    if roll >= graves.skeleton_spawn_rate || guards(game, pos)? >= GUARDS {
        return None;
    }
    let guard = Guard::rolled(level.with_random(game.host, |random| random.next_double())?);
    let at = pos.map(|v| f64::from(v) + 0.5);
    if !stands_up(game, guard, pos, at)? {
        return None;
    }
    let mob = level.spawn_mob(game.host, guard.kind(), at, SpawnReason::Event)?;
    // The original's come without the bow and armour a mob of the night gets.
    let living = game.host.living(mob)?;
    for slot in ARMS {
        if living.equipment(&*game.host, slot).is_some() {
            living.set_equipment(game.host, slot, None).ok();
        }
    }
    None
}

/// Bats count here: in the original they gather without end.
fn guards(game: &Game, pos: [i32; 3]) -> Option<usize> {
    let host = &*game.host;
    let min = pos.map(|v| f64::from(v) - GUARDED);
    let max = pos.map(|v| f64::from(v) + 1.0 + GUARDED);
    let around = game.level.entities_in(host, min, max)?;
    let counts = |entity: &EntityRef| {
        let kind = entity.kind(host).map(|kind| kind.id(host));
        kind.is_some_and(|kind| {
            let kind: &str = kind.as_ref();
            kind == Guard::Bat.kind() || host.entity_type_is_enemy(kind)
        })
    };
    Some(around.iter().filter(|entity| counts(entity)).count())
}

/// `getCanSpawnHere` of the mob: dark, and nothing in its way.
fn stands_up(game: &mut Game, guard: Guard, pos: [i32; 3], at: [f64; 3]) -> Option<bool> {
    let level = game.level;
    let host = &*game.host;
    let sky = level.brightness(host, LightLayer::Sky, pos)?;
    let (_, thunder) = level.weather(host)?;
    let is_thundering = thunder > 0.9;
    let darker = if is_thundering {
        10
    } else {
        level.get_sky_darken(host)?
    };
    let light = Light {
        block: level.brightness(host, LightLayer::Block, pos)?,
        sky,
        sky_now: (sky - darker).max(0),
    };
    let [width, height] = guard.size();
    let [x, y, z] = at;
    let min = [x - width / 2.0, y, z - width / 2.0];
    let max = [x + width / 2.0, y + height, z + width / 2.0];
    let entities = level.entities_in(host, min, max)?;
    let in_the_way = entities.iter().any(|&entity| host.living(entity).is_some());
    let [low, high] = [min, max].map(|corner| corner.map(|v| v.floor() as i32));
    let is_wet = (low[1]..=high[1]).any(|y| {
        let there = level.fluid_state(host, [pos[0], y, pos[2]]);
        there.is_some_and(|fluid| fluid.amount > 0)
    });
    let box_ = [min[0], min[1], min[2], max[0], max[1], max[2]];
    if in_the_way || is_wet || level.has_collisions(host, box_)? {
        return Some(false);
    }
    level.with_random(game.host, |random| {
        is_dark(guard, pos[1], light, |below| {
            random.next_int_bound(below).unwrap_or(0)
        })
    })
}
