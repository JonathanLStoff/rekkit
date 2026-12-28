//! The content manifest and the rules crate name the same mod.

use oxidized_pressure_plates::MOD_ID;

#[test]
fn manifest_id_is_the_crates_mod_id() {
    let manifest = include_str!("../content/horizon-mod.toml");
    let id = format!("id = \"{MOD_ID}\"");
    assert!(manifest.lines().any(|line| line == id));
}
