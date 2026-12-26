//! `runtime.rs` is what the game compiles: it must match the domain sources.

use std::process::Command;

#[test]
fn flattened_runtime_is_up_to_date() {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/native/gen_runtime.py");
    let python = if cfg!(windows) { "python" } else { "python3" };
    let out = Command::new(python)
        .args([script, "--check"])
        .output()
        .expect("python runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
