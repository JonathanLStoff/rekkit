use mod_api::*;

const PICKUP_DELAY: u32 = 40;
const NEVER_DESPAWN_AGE: i16 = -32768;

pub fn drop_book(host: &mut dyn ServerHost, player: PlayerRef, stack: ItemStack) {
    let entity = player.entity();
    let (Some(pos), Some(level)) = (entity.position(&*host), entity.level(&*host)) else {
        return;
    };
    let Ok(Some(item)) = level.spawn_item_with_motion(
        host,
        pos[0],
        pos[1] + 0.5,
        pos[2],
        stack,
        [0.0; 3],
        PICKUP_DELAY,
    ) else {
        return;
    };
    let mut nbt = Compound::default();
    nbt.insert("Age".into(), Tag::Short(NEVER_DESPAWN_AGE));
    item.merge_nbt(host, nbt);
}
