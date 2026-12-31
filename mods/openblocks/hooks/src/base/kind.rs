//! The kind of an item (`ox::base::kind`) on its stacks. A new item with kinds calls [`plain`] from
//! `modify_default_components`, and its model chooses with `range_dispatch`.

use mod_api::*;
use ox::base::kind;

pub const COMPONENT: &str = "minecraft:custom_model_data";

/// The kind of a stack; 0 for a plain one.
pub fn of(stack: &ItemStack) -> u32 {
    kind::read(&stack.custom_model_data_floats())
}

/// Makes a stack another kind. Kind 0 leaves the item's default, so that it stacks with a plain one.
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

/// Makes kind 0 an item's default, so that one with 0 written down stacks with a plain one.
pub fn plain(event: &mut ModifyDefaultComponentsEvent<'_>) {
    let floats = [("floats", vec![0.0])].into_iter().collect();
    event.components.insert(COMPONENT.into(), floats);
}
