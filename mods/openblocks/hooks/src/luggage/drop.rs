use mod_api::*;

use super::item::LUGGAGE;

const FOREVER: i16 = -32768;

pub fn entity_join_level(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    if event.kind != "minecraft:item" {
        return;
    }
    if let Some(entity) = host.entity(event.entity) {
        protect(host, entity);
    }
}

pub fn is_picture(host: &dyn Host, item: ItemEntityRef) -> bool {
    item.age(host) == Some(5999) && item.pickup_delay(host) == Some(32767)
}

fn protect(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let item = host.item_entity(entity)?;
    if is_picture(&*host, item) {
        return None;
    }
    let stack = item.stack(&*host)?;
    let carries = stack
        .components()
        .is_some_and(|patch| !patch.as_nbt().is_empty());
    if stack.item().id(&*host) != LUGGAGE || !carries || item.age(&*host) == Some(FOREVER.into()) {
        return None;
    }
    let mut data = Compound::new();
    data.insert("Age".into(), Tag::Short(FOREVER));
    data.insert("Invulnerable".into(), Tag::Byte(1));
    if !entity.merge_nbt(host, data) {
        log::warn!("a dropped {LUGGAGE} is not protected");
    }
    None
}
