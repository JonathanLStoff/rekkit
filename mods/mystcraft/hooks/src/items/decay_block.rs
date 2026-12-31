use ex::blocks::unstable;
use mod_api::*;
use rekkit_hooks::bridge;

pub const ID: &str = "mystcraft:decay_block";
const KIND: &str = "mystcraft_kind";

pub fn with_kind(stack: &mut ItemStack, kind: u8) {
    let mut data = bridge::custom_data(stack);
    data.insert(KIND.to_owned(), kind.to_string());
    bridge::set_custom_data(stack, &data, None);
}

pub fn kind(stack: &ItemStack) -> u8 {
    bridge::custom_data(stack)
        .remove(KIND)
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

struct Named;

#[mod_api::horizon_part]
impl ItemPart for Named {
    fn item_name(&self, _: &dyn Host, event: &mut ItemNameEvent<'_>) {
        let label = unstable::kind_name(kind(event.stack));
        *event.name = Some(Text::literal(format!("Decay Block ({label})")));
    }
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(ID);
    r.item_part(item, Named);
}
