use crate::index::ASPECTS;
use rekkit_hooks::game::Stack;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};
use tc::aspect::AspectList;
use tc::tags::{self, Recipe, TagSource};

static ITEMS: OnceLock<::serde_json::Value> = OnceLock::new();
static DERIVED: OnceLock<::serde_json::Value> = OnceLock::new();
static CACHE: Mutex<BTreeMap<String, AspectList>> = Mutex::new(BTreeMap::new());

fn text(name: &str) -> &'static str {
    ASPECTS
        .iter()
        .find(|(stem, _)| *stem == name)
        .map(|(_, body)| *body)
        .expect("thaumrust_4 aspect file")
}

fn table(cell: &'static OnceLock<::serde_json::Value>, name: &str) -> &'static ::serde_json::Value {
    cell.get_or_init(|| ::serde_json::from_str(text(name)).expect("thaumrust_4 aspect data"))
}

fn list(value: &::serde_json::Value) -> AspectList {
    let mut out = AspectList::new();
    if let Some(obj) = value.as_object() {
        for (tag, amount) in obj {
            let amount = amount
                .as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .unwrap_or(0);
            out.add(tag, amount);
        }
    }
    out
}

struct Data;

impl TagSource for Data {
    fn exact(&self, id: &str, _: u16) -> Option<AspectList> {
        let key = if id.contains(':') {
            id.to_owned()
        } else {
            format!("minecraft:{id}")
        };
        let items = table(&ITEMS, "items").as_object()?;
        if let Some(row) = items.get(&key) {
            return Some(list(row));
        }
        table(&DERIVED, "derived").as_object()?.get(&key).map(list)
    }

    fn ranged(&self, _: &str, _: u16) -> Option<AspectList> {
        None
    }

    fn recipes(&self, _: &str, _: u16) -> Vec<Recipe> {
        Vec::new()
    }
}

pub fn of(stack: &Stack) -> AspectList {
    if let Some(hit) = CACHE.lock().ok().and_then(|c| c.get(&stack.item).cloned()) {
        return hit;
    }
    let damage = u16::try_from(stack.damage).unwrap_or(0);
    let list = tags::object_tags(&Data, &stack.item, damage).unwrap_or_default();
    if let Ok(mut cache) = CACHE.lock() {
        cache.insert(stack.item.clone(), list.clone());
    }
    list
}
