use mod_api::*;
use ox::base::kind;

pub const COMPONENT: &str = "minecraft:custom_model_data";

pub fn of(stack: &ItemStack) -> u32 {
    kind::read(&stack.custom_model_data_floats())
}

pub fn set(stack: &mut ItemStack, to: u32) {
    if to == 0 {
        if let Some(plain) = ItemStack::new(stack.item(), 1) {
            stack.copy_component_from(&plain, COMPONENT);
        }
        return;
    }
    let mut data = Compound::default();
    let first = Tag::Float(kind::write(to).to_bits());
    data.insert("floats".into(), Tag::List(vec![first]));
    let mut patch = Compound::default();
    patch.insert(COMPONENT.into(), Tag::Compound(data));
    if let Err(error) = stack.apply_components(&patch) {
        log::error!("the kind {to} of an item could not be written: {error:?}");
    }
}

pub fn plain(event: &mut ModifyDefaultComponentsEvent<'_>) {
    let floats = [("floats", vec![0.0])].into_iter().collect();
    event.components.insert(COMPONENT.into(), floats);
}
