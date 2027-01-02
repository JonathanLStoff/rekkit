use std::sync::OnceLock;
use tc::arcane::Recipe;

static ARCANE: OnceLock<Vec<Recipe>> = OnceLock::new();

pub fn arcane() -> &'static [Recipe] {
    ARCANE.get_or_init(|| {
        crate::index::ARCANE
            .iter()
            .map(|(_, text)| ::serde_json::from_str(text).expect("thaumrust_4 arcane recipe"))
            .collect()
    })
}
