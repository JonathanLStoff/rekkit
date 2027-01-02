pub mod dummy;
pub mod falling_block;
pub mod lightning_bolt;
pub mod linkbook_entity;
pub mod meteor;

use mod_api::*;

pub fn tick(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    if event.kind == meteor::KIND {
        meteor::tick(host, entity);
    }
}
