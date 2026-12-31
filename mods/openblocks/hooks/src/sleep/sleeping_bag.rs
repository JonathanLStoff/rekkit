use mod_api::*;
use ox::sleep::sleeping_bag::{
    ITEM, Place, Refusal, Turn, has_surface, is_monster, is_solid, may_sleep, near, sleeps_on, turn,
};

use super::sleeping_bag_return::{self, BED, Bag, Bed};

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let item = r.item_key(ITEM);
    r.item_part(item, SleepingBag);
}

pub fn is_bag(host: &dyn Host, stack: &ItemStack) -> bool {
    stack.item().id(host) == ITEM
}

pub fn worn(host: &dyn Host, body: EntityRef) -> Option<ItemStack> {
    let chest = host.living(body)?.equipment(host, EquipmentSlot::Chest)?;
    is_bag(host, &chest).then_some(chest)
}

struct SleepingBag;

#[mod_api::horizon_part]
impl ItemPart for SleepingBag {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            sleeping_bag_return::put_on(host, event.player, event.hand, event.stack);
        }
        Some(InteractionResult::Consume)
    }
}

pub fn player_tick_pre(host: &mut dyn ServerHost, player: PlayerRef) {
    let body = player.entity();
    let holder = Holder::Player(player.uuid());
    let sleeping = host.living(body).and_then(|it| it.is_sleeping(&*host));
    let Some(sleeping) = sleeping else {
        return;
    };
    let Some(bag) = worn(&*host, body) else {
        if !sleeping && matches!(BED.get_existing(host, holder), Ok(Some(_))) {
            forget(host, holder);
        }
        return;
    };
    let alive = body.is_alive(&*host) == Some(true);
    match turn(alive, sleeping, Bag::of(&bag).slept_in) {
        Turn::Nothing => {}
        Turn::GetUp => {
            get_up(host, player);
            sleeping_bag_return::take_off(host, player);
        }
        Turn::LieDown => {
            if lie_down(host, player, bag).is_none() {
                sleeping_bag_return::take_off(host, player);
            }
        }
    }
}

fn forget(host: &mut dyn ServerHost, holder: Holder) {
    if let Err(error) = BED.remove(host, holder) {
        log::warn!("where a sleeper lay down is still kept: {error:?}");
    }
}

fn lie_down(host: &mut dyn ServerHost, player: PlayerRef, mut bag: ItemStack) -> Option<()> {
    let body = player.entity();
    if let Err(refusal) = may_sleep(place(&*host, body)?) {
        refuse(host, player, refusal);
        return None;
    }
    if body.stop_riding(host)
        && let Err(refusal) = may_sleep(place(&*host, body)?)
    {
        refuse(host, player, refusal);
        return None;
    }
    let at = body.position(&*host)?;
    let level = body.level(&*host)?;
    let dimension = level.dimension().id(&*host)?.to_string();
    let living = host.living(body)?;

    let mut state = Bag::of(&bag);
    state.slept_in = true;
    state.write(&mut bag);
    let holder = Holder::Player(player.uuid());
    if let Err(error) = BED.set(host, holder, Bed { dimension, at }) {
        log::error!("nobody sleeps in a bag: {error:?}");
        return None;
    }
    body.teleport_to(host, at, None);
    body.set_velocity(host, [0.0; 3]);
    let feet = at.map(|c| c.floor() as i32);
    if !matches!(
        living.set_equipment(host, EquipmentSlot::Chest, Some(bag)),
        Ok(true)
    ) || !living.set_sleeping_pos(host, feet)
    {
        log::error!("the game lets a player not sleep in a bag");
        forget(host, holder);
        return None;
    }
    player.set_sleep_timer(host, 0);
    player.reset_stat(host, StatType::Custom, "minecraft:time_since_rest");
    Some(())
}

fn refuse(host: &mut dyn ServerHost, player: PlayerRef, refusal: Refusal) {
    if let Some(line) = refusal.line() {
        let _ = player.tell(host, Text::translate(line, vec![]));
    }
}

fn place(host: &dyn Host, body: EntityRef) -> Option<Place> {
    let level = body.level(host)?;
    let feet = body.position(host)?.map(|c| c.floor() as i32);
    let land = level.dimension_type(host)?;
    let [low, high] = near(feet);
    let around = level.entities_in(host, low, high)?;
    Some(Place {
        free: boxes(host, level, feet)?.is_empty(),
        ground: is_ground(host, level, feet)?,
        sky: has_surface(&land.skybox, land.has_ceiling),
        sky_darken: level.get_sky_darken(host)?,
        monsters: around.into_iter().any(|entity| {
            entity.kind(host).is_some_and(|kind| {
                let kind = kind.id(host).to_string();
                is_monster(&kind, host.entity_type_is_enemy(&kind))
            })
        }),
    })
}

fn boxes(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Vec<[f64; 6]>> {
    let state = level.block_state(host, pos)?;
    level.block_shape(host, state, pos, BlockShapeKind::Collision)
}

fn is_ground(host: &dyn Host, level: LevelRef, [x, y, z]: [i32; 3]) -> Option<bool> {
    Some(is_solid(&boxes(host, level, [x, y - 1, z])?))
}

pub fn can_continue_sleeping(
    host: &mut dyn ServerHost,
    event: &CanContinueSleepingEvent<'_>,
) -> Option<bool> {
    let body = host.player(event.entity)?.entity();
    let bag = worn(&*host, body)?;
    if !Bag::of(&bag).slept_in {
        return None;
    }
    let level = body.level(&*host)?;
    let bed = BED
        .get_existing(host, Holder::Player(event.entity))
        .ok()??;
    if level.dimension().id(&*host)? != bed.dimension {
        return Some(false);
    }
    let ground = is_ground(&*host, level, event.pos)?;
    Some(sleeps_on(ground, level.get_sky_darken(&*host)?))
}

fn get_up(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let holder = Holder::Player(player.uuid());
    let bed = BED.get_existing(host, holder).ok().flatten();
    forget(host, holder);
    let bed = bed?;
    let body = player.entity();
    let level = body.level(&*host)?;
    if level.dimension().id(&*host)? != bed.dimension {
        return None;
    }
    let at = sleeping_bag_return::wakes(&*host, level, bed.at);
    body.teleport_to(host, at, None);
    Some(())
}
