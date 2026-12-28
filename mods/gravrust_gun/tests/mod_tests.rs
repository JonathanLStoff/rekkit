//! GravRust Gun's rules, tested without the engine.

#[test]
fn the_content_pack_uses_the_mods_id() {
    let manifest = include_str!("../content/horizon-mod.toml");
    let id = format!("id = \"{}\"", gravrust_gun::MOD_ID);
    assert!(manifest.lines().any(|line| line == id));
}
