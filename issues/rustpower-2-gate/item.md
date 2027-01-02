---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: redpower-2-3
---

# rustpower_2: gate_looks.json is stale, the_models_know_every_look fails

On main at b40ab0fd, `cargo test --manifest-path mods/rustpower_2/Cargo.toml --lib`: 560 pass, 1 fails.

`looks::tests::the_models_know_every_look` (src/looks.rs:451): "gate_looks.json is old: REGEN=1 cargo test the_models_know, then gen_content.py".

It makes `./setup.sh` report `mod tests: failed`. Found while setting up the thaumrust_3 run, which did not touch this mod.
