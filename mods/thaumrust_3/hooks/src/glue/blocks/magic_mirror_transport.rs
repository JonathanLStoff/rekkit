use std::sync::{Mutex, OnceLock};

use mod_api::text::TextStyle;
use mod_api::*;
use rekkit_hooks::{Game, bridge};
use tc::crystal_cluster::{FACING, centre, facing_from_name};
use tc::magic_mirror::transport::{
    self, BROKEN, BROKEN_SOUND, EXIT_DELAY, MOTES, SOUND, Sent, exit, hand_price, mote,
};
use tc::magic_mirror::{BLOCK, Found, Mirrors, Place};

use super::hand_mirror_calls as calls;
use super::held::{self, Queue};
use super::magic_mirror::Worlds;
use super::magic_mirror_errands::{self as errands, Kind, Trusting};
use crate::glue::aura::draw_vis;
use crate::glue::lying_item;

static MOTE: OnceLock<ParticleKey> = OnceLock::new();

static TOUCHED: Mutex<Queue<u32>> = Mutex::new(Queue::new());

pub fn stopped() {
    held::lock(&TOUCHED).clear();
    calls::stopped();
}

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    r.block_part(block, Touch);
    MOTE.get_or_init(|| r.particle_key("minecraft:entity_effect"));
}

struct Touch;

#[mod_api::horizon_part]
impl BlockPart for Touch {
    fn entity_inside(&self, level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if level.is_client_side() || event.kind != "minecraft:item" {
            return;
        }
        let BlockPos { x, y, z } = event.pos;
        let entity = event.entity.cast_unsigned();
        held::lock(&TOUCHED).push_new(event.dimension, [x, y, z], entity);
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let dimension = host.dimension();
    let Some(level) = host.level(dimension) else {
        return;
    };
    for (pos, entity) in held::take(host, level, &TOUCHED) {
        send(host, &Place::new(dimension, pos), entity);
    }
    errands::tick(host);
    calls::tick(host);
}

fn send(host: &mut dyn ServerHost, here: &Place, entity: u32) -> Option<()> {
    let entity = host.entity(entity)?;
    let item = host.item_entity(entity)?;
    if item.pickup_delay(&*host) != Some(0) {
        return None;
    }
    let stack = item.stack(&*host)?;
    let count = i32::try_from(stack.count()).ok()?;
    let corner = here.pos.map(f64::from);

    let saved = stack.to_nbt(&*host)?;
    let mut worlds = Trusting::new(host);
    let link = transport::send(&mut worlds, here, count, |worlds, amount, doit| {
        draw_vis(worlds.worlds.0, corner, amount, doit)
    })?;
    if worlds.trusted {
        if !lying_item::remove(host, item) {
            log::error!("an item could not enter the mirror at {here:?}");
            return None;
        }
        errands::post(&link, Kind::Arrive, here.clone(), Some(saved));
        effects(host, here);
        return Some(());
    }
    let sent = emerge(host, &link, stack)?;
    if !lying_item::remove(host, item) {
        log::error!("an item could not enter the mirror at {here:?}");
        sent.discard(host);
        return None;
    }
    effects(host, here);
    effects(host, &link);
    Some(())
}

fn facing(host: &dyn Host, at: &Place) -> Option<rekkit_core::side::Direction> {
    let level = host.level(&at.dimension)?;
    facing_from_name(&level.block_property(host, at.pos, FACING)?)
}

pub(super) fn emerge(
    host: &mut dyn ServerHost,
    link: &Place,
    stack: ItemStack,
) -> Option<EntityRef> {
    let start = exit(link.pos, facing(&*host, link)?);
    let level = host.level(&link.dimension)?;
    let [x, y, z] = start.at;
    match level.spawn_item_with_motion(host, x, y, z, stack, start.motion, EXIT_DELAY) {
        Ok(entity) => entity,
        Err(error) => {
            log::error!("nothing came out of the mirror at {link:?}: {error:?}");
            None
        }
    }
}

pub(super) fn effects(host: &mut dyn ServerHost, at: &Place) -> Option<()> {
    let facing = facing(&*host, at)?;
    let level = host.level(&at.dimension)?;
    let (sound, volume, pitch) = SOUND;
    let middle = centre(at.pos);
    level.play_sound(host, sound, middle, SoundSource::Blocks, volume, pitch);
    let mut dark = ParticleOptions::simple(*MOTE.get()?);
    dark.color = [0.0, 0.0, 0.0, 1.0];
    for _ in 0..MOTES {
        let draws = level.with_random(host, |random| [(); 3].map(|()| random.next_float()))?;
        let mote = mote(at.pos, facing, draws);

        level.send_particles(host, &dark, None, mote.at, mote.motion, 1.0, 0);
    }
    Some(())
}

pub fn tell(host: &mut dyn ServerHost, player: PlayerRef, message: &'static str) {
    let mut style = TextStyle::default();
    style.color = Some("dark_purple".into());
    style.italic = Some(true);
    if let Err(error) = player.tell(host, Text::literal(message).with_style(style)) {
        log::error!("{message}: {error:?}");
    }
}

pub fn break_link(host: &mut dyn ServerHost, player: PlayerRef, mirror: &mut ItemStack) {
    if let Some(link) = Place::from_item(&bridge::custom_data(mirror)) {
        for entry in link.to_item().keys() {
            bridge::remove_custom_data(mirror, entry);
        }
    }
    mirror.set_glint_override(host, None);
    tell(host, player, BROKEN);
    let level = player.entity().level(&*host);
    if let Some((level, at)) = level.zip(player.entity().position(&*host)) {
        let (sound, volume, pitch) = BROKEN_SOUND;
        level.play_sound(host, sound, at, SoundSource::Players, volume, pitch);
    }
}

pub fn send_by_hand(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    mirror: &mut ItemStack,
    items: &ItemStack,
) -> Sent {
    let link = Place::from_item(&bridge::custom_data(mirror));
    let at = player.entity().position(&*host);
    let count = i32::try_from(items.count());
    let (Some(link), Some(at), Ok(count)) = (link, at, count) else {
        return Sent::Kept;
    };

    if errands::is_away(host, &link) && Worlds(host).get(&link) != Found::Nothing {
        return send_away(host, player, &link, items, (at, count)).unwrap_or(Sent::Kept);
    }
    let pay = |worlds: &mut Worlds<'_>, amount, doit| draw_vis(worlds.0, at, amount, doit);
    let sent = transport::send_by_hand(&mut Worlds(host), &link, count, pay);
    let (sound, volume, pitch) = match sent {
        Sent::Kept => return sent,
        Sent::Gone => {
            if emerge(host, &link, items.clone()).is_none() {
                return Sent::Kept;
            }
            effects(host, &link);
            SOUND
        }
        Sent::Broken => {
            break_link(host, player, mirror);
            return sent;
        }
    };
    if let Some(Game { host, level, .. }) = Game::new(host) {
        level.play_sound(host, sound, at, SoundSource::Players, volume, pitch);
    }
    sent
}

fn send_away(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    link: &Place,
    items: &ItemStack,
    (at, count): ([f64; 3], i32),
) -> Option<Sent> {
    let from = calls::place_of(host, player)?;
    let level = host.level(&from.dimension)?;

    let saved = items.to_nbt(&*host)?;
    if !draw_vis(host, at, hand_price(count), true) {
        return None;
    }
    errands::post(link, Kind::HandArrive(player.uuid()), from, Some(saved));
    let (sound, volume, pitch) = SOUND;
    level.play_sound(host, sound, at, SoundSource::Players, volume, pitch);
    Some(Sent::Gone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_item_waits_for_the_part_that_holds_the_mirror() {
        held::tests::each_part_works_its_own(&TOUCHED, || 7);
    }
}
