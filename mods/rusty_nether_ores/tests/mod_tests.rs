//! Headless tests of the mod's rules.

#[test]
fn namespace_matches_the_content_manifest() {
    let manifest = include_str!("../content/horizon-mod.toml");
    assert!(manifest.contains(&format!("id = \"{}\"", rusty_nether_ores::MOD_ID)));
}
