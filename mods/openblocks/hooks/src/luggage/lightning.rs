//! A lightning strike makes a luggage special and does nothing else to it
//! (`EntityLuggage.onStruckByLightning`).

use mod_api::*;

use super::mob::{KIND, edit};

pub fn entity_struck_by_lightning(
    host: &mut dyn ServerHost,
    event: &EntityStruckByLightningEvent,
) -> Flow {
    let kind = event.entity.kind(&*host).map(|kind| kind.id(&*host));
    if kind.as_deref() != Some(KIND) {
        return Flow::Continue;
    }
    edit(host, event.entity, |contents| contents.special = true);
    Flow::Cancel
}
