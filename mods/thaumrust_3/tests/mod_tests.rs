//! The skeleton's own check: every manifest names this mod and its version.

use std::path::Path;
use thaumrust_3::MOD_ID;

fn read(path: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

#[test]
fn manifests_agree_on_id_and_version() {
    let version = env!("CARGO_PKG_VERSION");

    let native: serde_json::Value =
        serde_json::from_str(&read("native/horizon-native.json")).unwrap();
    assert_eq!(native["id"], MOD_ID);
    assert_eq!(native["version"], version);

    let mixin = format!("native/mixins/{MOD_ID}/horizon-mixin.toml");
    for path in ["content/horizon-mod.toml", mixin.as_str()] {
        let text = read(path);
        assert!(text.contains(&format!("id = \"{MOD_ID}\"")), "{path}: id");
        assert!(
            text.contains(&format!("version = \"{version}\"")),
            "{path}: version"
        );
    }
}
