use mod_api::*;
use tc::recipes::bonus::others_first;

pub fn named_item(host: &dyn Host, name: &str) -> Option<ItemKey> {
    let item = |id: &str| host.item_key(&Identifier::parse(id).ok()?);
    resolve(name, item, |tag| first_of(host, tag))
}

pub fn first_of(host: &dyn Host, tag: &str) -> Option<ItemKey> {
    let tags = host.tags();
    let items = tags.items(tags.key(&Identifier::parse(tag).ok()?)?)?;
    others_first(&items, |item: ItemKey| item.id(host).to_string())
}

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
