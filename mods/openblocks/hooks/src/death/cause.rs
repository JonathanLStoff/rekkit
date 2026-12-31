//! What a player died of, in the words the chat would have had for it (`ox::death::cause`).

use mod_api::*;
use ox::death::cause::{By, text};

/// For the death of `dead`, whose name is `name`, by the blow `source`.
pub fn words(host: &dyn ServerHost, dead: EntityRef, name: Text, source: &HurtSource<'_>) -> Text {
    let entity = |id: i32| host.entity(u32::try_from(id).ok().filter(|id| *id != 0)?);
    let killer = entity(source.causing);
    // A thing that flew by itself, or that hit him, when nobody is behind it.
    let one = killer.or_else(|| entity(source.direct));
    let one = one.and_then(|one| name_of(host, one));
    let hunter = host.living(dead).and_then(|dead| dead.kill_credit(host));
    let hunter = hunter.and_then(|hunter| name_of(host, hunter));
    let item = killer
        .and_then(|killer| host.living(killer)?.hand_item(host, Hand::Main))
        .and_then(|held| held.display_name(host));
    let mut told = vec![name];
    let by = match (one, hunter) {
        (Some(one), _) => {
            told.push(one);
            match item {
                Some(item) => {
                    told.push(Text::translate("chat.square_brackets", vec![item]));
                    By::Armed
                }
                None => By::Killer,
            }
        }
        (None, Some(hunter)) => {
            told.push(hunter);
            By::Hunter
        }
        (None, None) => By::Nobody,
    };
    Text::translate(text(source.damage_type, by), told)
}

fn name_of(host: &dyn ServerHost, entity: EntityRef) -> Option<Text> {
    let player = host.living(entity).and_then(|living| living.player(host));
    if let Some(name) = player.and_then(|player| player.name(host)) {
        return Some(Text::literal(name));
    }
    if let Ok(Some(name)) = entity.custom_name(host) {
        return Some(name);
    }
    let kind = entity.kind(host)?.id(host).replace(':', ".");
    Some(Text::translate(format!("entity.{kind}"), vec![]))
}
