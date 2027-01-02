use mod_api::*;
use rekkit_hooks::bridge;
use serde::Serialize;
use serde::de::DeserializeOwned;

const KEY: &str = tc::ID;

fn entries(stack: &ItemStack) -> ::serde_json::Map<String, ::serde_json::Value> {
    bridge::custom_data(stack)
        .remove(KEY)
        .and_then(|text| ::serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn read<T: DeserializeOwned>(stack: &ItemStack, key: &str) -> Option<T> {
    let value = entries(stack).remove(key)?;
    ::serde_json::from_value(value).ok()
}

pub fn write<T: Serialize>(stack: &mut ItemStack, key: &str, value: &T) {
    let Ok(value) = ::serde_json::to_value(value) else {
        return;
    };
    let mut data = entries(stack);
    data.insert(key.to_owned(), value);
    let text = ::serde_json::Value::Object(data).to_string();
    bridge::set_custom_data(stack, &[(KEY.to_owned(), text)].into(), None);
}
