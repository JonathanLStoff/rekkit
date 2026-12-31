//! The item in the hand: not drawn while its player's glider is out.

use mod_api::*;
use ox::glider::item::ITEM;

use super::render::has_out;

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn register_item_models(event: &mut RegisterItemModelsEvent<'_>) {
    event.models.push(ITEM.into());
}

/// The original holds its flat item where a block goes, half a block aside; the model's `display` has that place.
pub fn item_model_update(event: &mut ItemModelUpdateEvent<'_>) {
    if event.kind != ITEM {
        return;
    }
    let in_hand = matches!(
        event.display,
        ItemDisplayContext::FirstPersonLeftHand
            | ItemDisplayContext::FirstPersonRightHand
            | ItemDisplayContext::ThirdPersonLeftHand
            | ItemDisplayContext::ThirdPersonRightHand
    );
    if in_hand && event.owner.is_some_and(has_out) {
        return;
    }
    event.models.push("glider".into());
}
