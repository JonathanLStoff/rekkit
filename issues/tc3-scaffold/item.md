---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:2
- mod:thaumrust_3
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: scaffold the mod skeleton

## Description

mods/thaumrust_3 from mods/example_mod's layout: domain crate, hooks crate, native bundle, content mod. Builds, passes check-mods, does nothing yet.

## Comments

### 2026-12-27T23:08:49Z · @scaffolder

[scaffolder] done: mods/thaumrust_3 skeleton (ThaumRust 3): domain crate, hooks crate, native bundle and content mod build and pass check-mods; no blocks or items.
Files: mods/thaumrust_3/Cargo.toml, mods/thaumrust_3/Cargo.lock, mods/thaumrust_3/README.md, mods/thaumrust_3/asset-map.json, mods/thaumrust_3/horizon-registry.toml, mods/thaumrust_3/src/lib.rs, mods/thaumrust_3/tests/mod_tests.rs, mods/thaumrust_3/hooks/Cargo.toml, mods/thaumrust_3/hooks/Cargo.lock, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/horizon-mod.toml, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json, mods/thaumrust_3/native/horizon-native.json, mods/thaumrust_3/native/mixins/thaumrust_3/horizon-mixin.toml, mods/thaumrust_3/native/mixins/thaumrust_3/list_mod.rs
CHECK: make check-mods MOD=thaumrust_3 pass (content files 1, native sources 3, hooks API 40); cargo test domain crate pass (1 test); cargo build hooks crate pass, no warnings. NOT RUN: rustfmt (not installed on this machine); the native mixin was not compiled into Horizon and the game was not started. LAYOUT: example_mod has no hooks/src/glue/, so it was not created; lk-modules-roots or the first glue ticket must make it. content/data/thaumrust_3/ exists on disk but is empty, so git will not track it until a ticket adds a file. The hooks crate imports the domain crate as `tc`. The only behaviour is the Options > Mods entry, as in example_mod. Left out of the copy: the block_entity/container mixins, the unreferenced hooks.rs and the stray top-level assets/ folder.

## Resolution

### 2026-12-27T23:08:49Z · @conductor

mods/thaumrust_3 skeleton (ThaumRust 3): domain crate, hooks crate, native bundle and content mod build and pass check-mods; no blocks or items.
