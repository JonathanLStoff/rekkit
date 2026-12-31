//! The golden eye in a player's hand (`ItemGoldenEye`). Sneaking it learns the nearest structure,
//! otherwise it flies ahead to the one it knows.

use mod_api::*;
use ox::base::config::settings;
use ox::eye::golden_eye::*;

use super::golden_eye_entity::{KIND, launch};
use crate::luggage::footstep::roll;
use crate::maps::items::{data_of, with_data};

const EYE: &str = KIND;
const SHOT: &str = "minecraft:entity.arrow.shoot";
const GREY: u32 = 0xFFAA_AAAA;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let item = r.item_key(EYE);
    r.item_part(item, GoldenEye);
}

struct GoldenEye;

#[mod_api::horizon_part]
impl ItemPart for GoldenEye {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let (uuid, hand) = (event.player, event.hand);
        let sneaks = match &host {
            HostSide::Server(host) => host
                .player(uuid)
                .and_then(|player| player.entity().is_shift_key_down(&**host)),
            HostSide::Client(host) => host
                .local_player()
                .and_then(|player| player.entity().is_shift_key_down(&**host)),
        };
        let sneaks = sneaks == Some(true);
        if !sneaks && !may_fly(event.stack.damage(), &structure(event.stack)) {
            // The other hand may do something.
            return None;
        }
        if let HostSide::Server(host) = host {
            if sneaks {
                learn(host, uuid, hand);
            } else {
                fly(host, uuid, hand);
            }
        }
        // The original's click moves no hand.
        Some(InteractionResult::Consume)
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if data_of(event.stack).contains_key(&STRUCTURE.into()) {
            let line = Text::translate("openblocks.misc.locked", vec![]);
            event.lines.push((line, GREY));
        }
    }
}

/// The entry of the list an eye has learned, or nothing.
fn structure(stack: &ItemStack) -> String {
    match data_of(stack).get(&STRUCTURE.into()) {
        Some(Tag::String(name)) => name.to_string_lossy(),
        _ => String::new(),
    }
}

/// Who clicked with the eye in `hand`, and from now on it rests; None while it still does.
fn begin(host: &mut dyn ServerHost, uuid: u128, hand: Hand) -> Option<(PlayerRef, ItemStack)> {
    let player = host.player(uuid)?;
    let stack = host.living(player.entity())?.hand_item(&*host, hand)?;
    if stack.item().id(&*host) != EYE || player.has_item_cooldown(&*host, EYE) == Some(true) {
        return None;
    }
    player.set_item_cooldown(host, EYE, REST);
    Some((player, stack))
}

/// The nearest of the structures `entry` names. The game may need long for this.
fn search(host: &dyn ServerHost, player: PlayerRef, entry: &str) -> Option<[i32; 3]> {
    let body = player.entity();
    let feet = body.position(host)?;
    let from = feet.map(|at| at.floor() as i32);
    let level = body.level(host)?;
    let ask = |search| Some(level.find_nearest_structure(host, entry, search)?.position);
    let first = ask(StructureSearch::new(from, RADIUS));
    let near = around(from).filter_map(|place| ask(StructureSearch::new(place, 0)));
    let found: Vec<_> = first.into_iter().chain(near).collect();
    Some(found[nearest(feet, &found)?])
}

/// The debug line of a structure that was found, if the setting asks for it.
fn tell(host: &mut dyn ServerHost, player: PlayerRef, entry: &str, at: [i32; 3]) {
    if !settings().debug.golden_eye_debug {
        return;
    }
    let mut words = vec![Text::literal(entry)];
    words.extend(at.map(|at| Text::literal(at.to_string())));
    let line = Text::translate("openblocks.misc.structure_pos", words);
    let _ = player.tell(host, line);
}

/// It learns the nearest structure of the list (`tryLearnStructure`).
fn learn(host: &mut dyn ServerHost, uuid: u128, hand: Hand) -> Option<()> {
    let (player, stack) = begin(host, uuid, hand)?;
    let mut entries = settings().golden_eye.structures.clone();
    entries.truncate(SEARCHES);
    let mut places = Vec::new();
    entries.retain(|entry| {
        let place = search(&*host, player, entry);
        if let Some(at) = place {
            tell(host, player, entry, at);
            places.push(at);
        }
        place.is_some()
    });
    let from = player.entity().position(&*host)?;
    let entry = entries.swap_remove(nearest(from, &places)?);
    let mut data = data_of(&stack);
    data.insert(STRUCTURE.into(), Tag::String(entry.as_str().into()));
    let learned = with_data(stack, data)?;
    let living = host.living(player.entity())?;
    if let Err(error) = living.set_hand_item(host, hand, Some(learned)) {
        log::warn!("{EYE} learns nothing: {error:?}");
    }
    Some(())
}

/// It flies off, if its structure is still found (`trySpawnEntity`).
fn fly(host: &mut dyn ServerHost, uuid: u128, hand: Hand) -> Option<()> {
    let (player, stack) = begin(host, uuid, hand)?;
    let entry = structure(&stack);
    if !may_fly(stack.damage(), &entry) {
        return None;
    }
    let at = search(&*host, player, &entry)?;
    tell(host, player, &entry, at);
    let body = player.entity();
    let mut thrown = stack.clone();
    thrown.set_damage(stack.damage() + 1);
    let creative = player.is_creative(&*host) == Some(true);
    let place = ItemPlace::PlayerHand { player: uuid, hand };
    // Both or neither: it flies, and the hand is empty. In creative the hand keeps it, as the
    // game does with all that is used up.
    let done = host.transaction(|host, tx| {
        let all = stack.count();
        if !creative && place.extract(host, tx, &ItemResource::of(&stack), all) != all {
            return Err("the hand does not hold it any more");
        }
        launch(host, body, at, &thrown).ok_or("it does not appear")
    });
    if let Err(why) = done {
        log::warn!("{EYE} is not thrown: {why}");
        return None;
    }
    let level = body.level(&*host)?;
    let feet = body.position(&*host)?;
    let pitch = pitch(roll(host, level));
    level.play_sound(host, SHOT, feet, SoundSource::Players, VOLUME, pitch);
    Some(())
}
