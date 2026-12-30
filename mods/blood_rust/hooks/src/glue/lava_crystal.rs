use mod_api::*;

use super::{network, ritual_items};

const LAVA_CRYSTAL: &str = "blood_rust:lava_crystal";

const BURN_LP: i32 = 25;

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(LAVA_CRYSTAL);
    r.item_part(key, LavaCrystal);
}

struct LavaCrystal;

#[mod_api::horizon_part]
impl ItemPart for LavaCrystal {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        ritual_items::Crystal.use_item(host, event)
    }

    fn crafting_remainder(&self, _host: &dyn Host, event: &mut CraftingRemainderEvent<'_>) {
        if let Some(owner) = network::owner_of(event.stack).map(|binding| binding.owner) {
            network::update(|net| net.syphon(owner, BURN_LP));
        }
        let mut kept = event.stack.clone();
        let _ = kept.set_count(1);
        *event.remainder = Some(kept);
    }
}
