use mod_api::*;
use rekkit_hooks::Game;
use twilight_forust::items::{POWDER, partner};

const SOUND: &str = "minecraft:entity.zombie_villager.cure";
const KEPT: [&str; 3] = ["Rotation", "CustomName", "CustomNameVisible"];

pub struct Powder;

#[mod_api::horizon_part]
impl ItemPart for Powder {
    fn item_interact_mob(
        &self,
        host: HostSide,
        event: &mut ItemInteractMobEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        interact(host, event)
    }
}

fn interact(
    host: &mut dyn ServerHost,
    event: &mut ItemInteractMobEvent<'_>,
) -> Option<InteractionResult> {
    let is_powder = Game::new(host)?.stack(event.stack).item == POWDER;
    if !is_powder {
        return None;
    }
    let to = partner(event.kind)?;
    if !host.entity_type_exists(to) {
        return None;
    }
    let player = host.acting_player()?;
    let entity = host.entity(event.entity as u32)?;
    let at = entity.position(&*host)?;
    let dimension = entity.level(host)?.dimension_id().to_string();
    let old = entity.nbt(host)?;
    let mut nbt = Compound::default();
    for key in KEPT {
        if let Some(tag) = old.get(&key.into()) {
            nbt.insert(key.into(), tag.clone());
        }
    }
    host.summon(&dimension, to, at, nbt)?;
    entity.discard(host);
    let consume = player.is_creative(host) == Some(false);
    let mut game = Game::new(host)?.with_player(player.uuid(), Some(event.stack));
    game.play_sound(SOUND, at, 1.0, 1.0);
    if consume {
        game.consume_held();
    }
    Some(InteractionResult::Success)
}
