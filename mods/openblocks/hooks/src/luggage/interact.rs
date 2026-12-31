//! A click on a luggage: its screen, or sneaking the item again (`EntityLuggage.interact`).

use mod_api::*;
use ox::luggage::container::usable;
use ox::luggage::interact::{Click, Held, Leash, SPARKS, click, pitch, spark};
use std::sync::{Arc, OnceLock};

use super::footstep::roll;
use super::item::pack;
use super::mob::{KIND, LOOK};
use super::screen;

const POP: &str = "minecraft:entity.item.pickup";
const OPENS: &str = "minecraft:block.chest.open";
const VOLUME: f32 = 0.5;
const SIZE: [f64; 2] = [0.5, 0.5];
/// The player's own slots an item can go to.
const SLOTS: u32 = 36;

static PORTAL: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let _ = PORTAL.set(r.particle_key("minecraft:portal"));
    listen(r);
}

pub fn entity_interact(
    host: &mut HostSide<'_>,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    if event.kind != KIND {
        return None;
    }
    let (reads, player): (&dyn Host, _) = match host {
        HostSide::Server(host) => (&**host, host.acting_player()?),
        HostSide::Client(host) => (&**host, host.local_player()?),
    };
    let entity = reads.entity(event.entity as u32)?;
    if player.is_spectator(reads) == Some(true) {
        return None;
    }
    // The off hand is asked only when the main one did nothing.
    if event.hand == Hand::Off {
        return Some(InteractionResult::Consume);
    }
    let held = held(reads, event.stack);
    let sneaks = player.entity().is_shift_key_down(reads) == Some(true);
    let leash = match entity.leash_holder(reads) {
        None | Some(LeashHolder::Unleashed) => Leash::None,
        Some(LeashHolder::Entity(by)) if by == player.entity() => Leash::Mine,
        Some(_) => Leash::Other,
    };
    match click(held, sneaks, leash, owns(reads, player, entity)) {
        Click::Game => return None,
        Click::Nothing => return Some(InteractionResult::Consume),
        what => match host {
            HostSide::Server(host) => {
                serve(&mut **host, entity, player, what);
            }
            HostSide::Client(host) => {
                if what == Click::PickUp {
                    sparks(&mut **host, entity);
                }
            }
        },
    }
    Some(InteractionResult::Success)
}

/// Both sides go by what the clients are told: only the server knows the owner itself.
fn owns(host: &dyn Host, player: PlayerRef, luggage: EntityRef) -> bool {
    let told = host.query(&LOOK).ok();
    let look = told.and_then(|told| told.get(AttachmentHolder::Entity(luggage)).ok().flatten());
    look.is_some_and(|look| look.owner == Some(player.uuid()))
}

fn held(host: &dyn Host, stack: Option<&ItemStack>) -> Held {
    let Some(stack) = stack else {
        return Held::Other;
    };
    match stack.item().id(host).as_str() {
        "minecraft:lead" => Held::Lead,
        "minecraft:name_tag" => {
            let named = stack.components().is_some_and(|patch| {
                let patch = patch.as_nbt();
                patch.get(&"minecraft:custom_name".into()).is_some()
            });
            if named { Held::Name } else { Held::BlankTag }
        }
        _ => Held::Other,
    }
}

fn serve(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    player: PlayerRef,
    what: Click,
) -> Option<()> {
    let (level, at) = (entity.level(&*host)?, entity.position(&*host)?);
    let pitch = pitch(roll(host, level));
    let sound = if what == Click::PickUp { POP } else { OPENS };
    level.play_sound(host, sound, at, SoundSource::Neutral, VOLUME, pitch);
    if what == Click::PickUp {
        pick_up(host, entity, player)
    } else {
        screen::open(host, entity, player)
    }
}

/// The mob goes only when the whole item has a slot. The original's creative players lose a
/// luggage and all in it when they have none.
fn pick_up(host: &mut dyn ServerHost, entity: EntityRef, player: PlayerRef) -> Option<()> {
    let carried = player.inventory_slots(&*host)?;
    let full = carried.iter().filter(|(slot, _)| *slot < SLOTS).count();
    if full >= SLOTS as usize {
        return None;
    }
    let item = pack(host, entity)?;
    let done = host.transaction(|host, _| {
        let given = player.give_stack(host, item).is_ok();
        if given && entity.discard(host) {
            Ok(())
        } else {
            Err(())
        }
    });
    if done.is_err() {
        log::warn!("{KIND} was not picked up");
    }
    None
}

fn sparks(host: &mut dyn ClientHost, entity: EntityRef) -> Option<()> {
    let portal = ParticleOptions::simple(*PORTAL.get()?);
    let feet = entity.position(&*host)?;
    let mut random = LegacyRandom::new(feet[0].to_bits() as i64 ^ entity.id() as i64);
    for _ in 0..SPARKS {
        let drift = [(); 2].map(|()| random.next_gaussian() * 0.02);
        let rolls = [(); 2].map(|()| f64::from(random.next_float()));
        host.add_particle(
            &portal,
            spark(feet, SIZE, rolls),
            [drift[0], -1.0, drift[1]],
        );
    }
    None
}

// ---- the creative middle click ---------------------------------------------

const CHANNEL: &str = "openblocks:pick_luggage";
/// Slots of the hotbar.
const HOTBAR: u32 = 9;

fn listen(r: &mut dyn Registrar) {
    r.add_payload(
        PayloadDeclaration::new(
            PayloadId(CHANNEL.into()),
            "1".into(),
            PayloadProtocol::Play,
            PayloadDirection::ToServer,
            true,
            HandlerThread::Main,
        ),
        Some(Arc::new(Picks)),
        None,
    );
}

/// The game itself picks only what has a spawn egg, and only the server knows the contents: it is
/// asked for the copy.
pub fn client_pick(host: &dyn ClientHost, event: &ClientPickEvent) -> Flow {
    let Some(mob) = event.entity.filter(|mob| is_luggage(host, *mob)) else {
        return Flow::Continue;
    };
    let asked = PayloadBytes(mob.id().to_be_bytes().to_vec());
    if let Err(error) = host.queue_payload_to_server(&PayloadId(CHANNEL.into()), asked) {
        log::debug!("{CHANNEL}: {error:?}");
    }
    Flow::Cancel
}

fn is_luggage(host: &dyn Host, entity: EntityRef) -> bool {
    let kind = entity.kind(host).map(|kind| kind.id(host));
    kind.as_deref() == Some(KIND)
}

struct Picks;

impl IPayloadHandler for Picks {
    fn handle(
        &self,
        payload: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        // A client may send anything, and the player may be gone by now: neither is an error.
        if let (Ok(id), Ok(player)) = (<[u8; 4]>::try_from(&payload.0[..]), context.player())
            && let Ok(host) = context.server_host()
        {
            pick(host, player, u32::from_be_bytes(id));
        }
        Ok(())
    }
}

/// A copy with everything in it, in the hotbar as the game's own picks. The mob stays.
fn pick(host: &mut dyn ServerHost, player: PlayerRef, id: u32) -> Option<()> {
    let mob = host.entity(id).filter(|mob| is_luggage(&*host, *mob))?;
    let here = player.entity().level(&*host)?.dimension() == mob.level(&*host)?.dimension();
    let (from, at) = (player.entity().position(&*host)?, mob.position(&*host)?);
    if !here || !usable(at, from) || player.is_creative(&*host) != Some(true) {
        return None;
    }
    let taken = player.inventory_slots(&*host)?;
    let free = (0..HOTBAR).find(|slot| taken.iter().all(|(at, _)| at != slot));
    let slot = free.or_else(|| u32::try_from(player.selected_slot(&*host)?).ok())?;
    let copy = pack(host, mob)?;
    if let Err(error) = player.set_inventory_slot(host, slot, Some(copy)) {
        log::warn!("{KIND}: no copy was given: {error:?}");
        return None;
    }
    player.set_selected_slot(host, slot as usize);
    None
}
