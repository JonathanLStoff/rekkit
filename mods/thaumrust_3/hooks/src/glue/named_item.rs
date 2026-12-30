//! The item a recipe's result or a bonus names: an id, or a `#tag` for a metal's nugget, another mod's
//! before ours.

use mod_api::*;
use tc::recipes::bonus::others_first;

/// The item of that id; of a `#tag` its first. None when no mod has it.
pub fn named_item(host: &dyn Host, name: &str) -> Option<ItemKey> {
    let item = |id: &str| host.item_key(&Identifier::parse(id).ok()?);
    resolve(name, item, |tag| first_of(host, tag))
}

/// The first item of a tag, given without its `#`; ours only when no other is in it.
pub fn first_of(host: &dyn Host, tag: &str) -> Option<ItemKey> {
    let tags = host.tags();
    let items = tags.items(tags.key(&Identifier::parse(tag).ok()?)?)?;
    others_first(&items, |item: ItemKey| item.id(host).to_string())
}

/// [`named_item`] with the game's two look-ups given.
pub(super) fn resolve<T>(
    name: &str,
    item: impl FnOnce(&str) -> Option<T>,
    first_of: impl FnOnce(&str) -> Option<T>,
) -> Option<T> {
    match name.strip_prefix('#') {
        Some(tag) => first_of(tag),
        None => item(name),
    }
}
