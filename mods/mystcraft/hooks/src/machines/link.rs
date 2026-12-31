use super::{LINK_BASE, LINK_BUTTONS, rect};
use crate::items::linking::LINK;
use rekkit_hooks::Entity;
use rekkit_hooks::bridge;
use rekkit_hooks::page::{LABEL, Page};
use serde_json::Value;

pub(super) const OPTIONS: [(&str, &str); 5] = [
    ("Intra", "intra_linking"),
    ("Platform", "generate_platform"),
    ("Momentum", "maintain_momentum"),
    ("Disarm", "disarm"),
    ("Op tp", "op_tp"),
];

fn link(entity: &Entity) -> Option<Value> {
    let stack = entity.items.first()?.as_ref()?;
    let text = bridge::custom_data(stack).remove(LINK)?;
    serde_json::from_str(&text).ok()
}

fn flag(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub(super) fn data(entity: &Entity) -> Vec<i32> {
    match link(entity) {
        Some(value) => std::iter::once(1)
            .chain(OPTIONS.iter().map(|(_, key)| i32::from(flag(&value, key))))
            .collect(),
        None => vec![0],
    }
}

pub(super) fn draw(page: &mut Page, values: &[i64]) {
    let disarmed =
        values.first().copied().unwrap_or(0) != 0 && values.get(4).copied().unwrap_or(0) == 1;
    crate::book_screen::DISARM.store(disarmed, std::sync::atomic::Ordering::Relaxed);
    if values.first().copied().unwrap_or(0) == 0 {
        page.text("insert a link book", [8.0, 40.0], LABEL);
        return;
    }
    for (row, (name, _)) in OPTIONS.iter().enumerate() {
        let on = values.get(row + 1).copied().unwrap_or(0) == 1;
        let (_, at, size) = LINK_BUTTONS[row];
        let label = format!("{name}: {}", if on { "on" } else { "off" });
        page.button(rect(at, size), &label);
    }
}

pub(super) fn menu(entity: &mut Entity, button: i32) -> Option<()> {
    let (_, key) = *OPTIONS.get(usize::try_from(button.checked_sub(LINK_BASE)?).ok()?)?;
    let mut stack = entity.items.first()?.clone()?;
    let mut data = bridge::custom_data(&stack);
    let mut value: Value = serde_json::from_str(data.get(LINK)?).ok()?;
    let next = !flag(&value, key);
    value
        .as_object_mut()?
        .insert(key.to_owned(), Value::Bool(next));
    data.insert(LINK.to_owned(), serde_json::to_string(&value).ok()?);
    bridge::set_custom_data(&mut stack, &data, None);
    *entity.items.get_mut(0)? = Some(stack);
    Some(())
}
