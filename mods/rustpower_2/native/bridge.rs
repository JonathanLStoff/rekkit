// Converts between Horizon's block entity and item types (two modules up, in native_hooks.rs)
// and the domain crate's mirrors of them. Inlined into runtime.rs by gen_runtime.py.

use super::rp2;
use horizon_client::item_data;
use horizon_world::nbt::{JavaString, Tag, parse_snbt};
use horizon_world::snbt_text::to_snbt;
use std::collections::HashMap;

type Entity = super::super::ModBlockEntity;
type Stack = super::super::ItemStack;

fn text(s: &JavaString) -> String {
    String::from_utf16_lossy(&s.0)
}

/// Scalar tags as text; lists and compounds stay with the engine's entity.
fn scalar(tag: &Tag) -> Option<String> {
    Some(match tag {
        Tag::String(s) => text(s),
        Tag::Byte(v) => v.to_string(),
        Tag::Short(v) => v.to_string(),
        Tag::Int(v) => v.to_string(),
        Tag::Long(v) => v.to_string(),
        _ => return None,
    })
}

/// `value` in the type `old` had, so a number stays a number.
fn retag(old: Option<&Tag>, value: &str) -> Tag {
    let typed = match old {
        Some(Tag::Byte(_)) => value.parse().ok().map(Tag::Byte),
        Some(Tag::Short(_)) => value.parse().ok().map(Tag::Short),
        Some(Tag::Int(_)) => value.parse().ok().map(Tag::Int),
        Some(Tag::Long(_)) => value.parse().ok().map(Tag::Long),
        _ => None,
    };
    typed.unwrap_or_else(|| Tag::String(value.into()))
}

pub fn stack(s: &Stack) -> rp2::ItemStack {
    let mut out = rp2::ItemStack::new(s.item.to_string(), s.count);
    out.damage = s.damage.min(u16::MAX as u32) as u16;
    let components = item_data::components_tag(0, s.extra.as_deref());
    out.extra = components.as_ref().map(to_snbt);
    out
}

/// The engine stack for `s`.
pub fn engine_stack(s: &rp2::ItemStack) -> Stack {
    let extra = s.extra.as_deref().and_then(|text| parse_snbt(text).ok());
    Stack {
        item: s.item_id.as_str().into(),
        count: s.count,
        damage: u32::from(s.damage),
        extra: extra.and_then(|(tag, _)| item_data::decode_components(Some(&tag)).1),
    }
}

pub fn entity(e: &Entity) -> rp2::ModBlockEntity {
    rp2::ModBlockEntity {
        id: e.id.clone(),
        nbt: e
            .nbt
            .iter()
            .filter_map(|(k, v)| Some((text(k), scalar(v)?)))
            .collect::<HashMap<_, _>>(),
        items: e.items.iter().map(|s| s.as_ref().map(stack)).collect(),
        data: e.data.clone(),
    }
}

/// Writes what changed between `before` and `after` onto the engine's entity. An untouched
/// entity is not borrowed mutably, so it keeps its revision.
pub fn store(before: &rp2::ModBlockEntity, after: &rp2::ModBlockEntity, e: &mut Entity) {
    for (k, v) in &after.nbt {
        if before.nbt.get(k) != Some(v) {
            let key: JavaString = k.as_str().into();
            let tag = retag(e.nbt.get(&key), v);
            e.nbt.insert(key, tag);
        }
    }
    for k in before.nbt.keys().filter(|k| !after.nbt.contains_key(*k)) {
        e.nbt.remove(&JavaString::from(k.as_str()));
    }
    if before.data != after.data {
        e.data = after.data.clone();
    }
    if before.items != after.items {
        // The engine keeps as many slots as the block's container has.
        for i in 0..e.items.len() {
            let new = after.items.get(i).and_then(Option::as_ref);
            if before.items.get(i).and_then(Option::as_ref) == new {
                continue;
            }
            e.items[i] = new.filter(|s| s.count > 0).map(engine_stack);
        }
    }
}

/// The block entity at `pos`, unless it is the one being ticked.
pub fn copy(game: &mut super::super::Game, pos: [i32; 3]) -> Option<rp2::ModBlockEntity> {
    game.native_with_mod_block_entity(pos, |e| entity(e))
}

/// Writes what changed since `copy` back to `pos`.
pub fn save(
    game: &mut super::super::Game,
    pos: [i32; 3],
    before: &rp2::ModBlockEntity,
    after: &rp2::ModBlockEntity,
) {
    game.native_with_mod_block_entity(pos, |e| store(before, after, e));
}

/// Runs a domain tick on the engine's block entity.
pub fn with_domain(e: &mut Entity, tick: impl FnOnce(&mut rp2::ModBlockEntity)) {
    let before = entity(e);
    let mut after = before.clone();
    tick(&mut after);
    store(&before, &after, e);
}

pub fn string(s: &str) -> Tag {
    Tag::String(s.into())
}

/// The text entries of `s`'s `minecraft:custom_data`.
pub fn custom_data(s: &Stack) -> Vec<(String, String)> {
    let Some(Tag::Compound(data)) = s.data().and_then(|d| d.other("minecraft:custom_data")) else {
        return Vec::new();
    };
    data.iter()
        .filter_map(|(k, v)| Some((text(k), scalar(v)?)))
        .collect()
}

/// Sets entries of `s`'s `minecraft:custom_data`, keeping what else is there.
pub fn set_custom_data<'a>(s: &mut Stack, entries: impl Iterator<Item = (&'a String, &'a String)>) {
    let mut data = match s.data().and_then(|d| d.other("minecraft:custom_data")) {
        Some(Tag::Compound(data)) => data.clone(),
        _ => Default::default(),
    };
    for (k, v) in entries {
        data.insert(k.as_str().into(), string(v));
    }
    s.data_mut()
        .set_other("minecraft:custom_data", Some(Tag::Compound(data)));
}

/// Names a stack, as an anvil does; an empty name takes it off.
pub fn set_name(s: &mut Stack, name: &str) {
    let name = (!name.is_empty()).then(|| string(name));
    s.data_mut().set_other("minecraft:custom_name", name);
}
