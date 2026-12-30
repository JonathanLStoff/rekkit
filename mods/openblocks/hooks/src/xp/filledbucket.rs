//! The bucket of XP juice. A tank empties it (`tank::pour`); elsewhere it does nothing, for the
//! juice has no block.

use mod_api::*;
use ox::xp::filledbucket::ID;
use ox::xp::xpjuice;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let item = r.item_key(ID);
    let fluid = r.fluid_key(xpjuice::ID);
    r.item_part(item, Bucket(fluid));
}

struct Bucket(FluidKey);

#[mod_api::horizon_part]
impl ItemPart for Bucket {
    fn use_on(&self, _: HostSide, _: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        Some(InteractionResult::Fail)
    }

    fn use_item(&self, _: HostSide, _: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        Some(InteractionResult::Fail)
    }

    fn contained_fluid(&self, _: &dyn ClientHost, event: &mut ContainedFluidEvent<'_>) {
        *event.fluid = Some(self.0);
    }
}
