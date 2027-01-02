---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-modules-b
- mod:thaumrust_3
- role:scaffolder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-item-91']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Item glue modules: the rest

The same for the other glue files, and the items module of the domain crate. Done: both crates build. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~50k tokens.
Files: mods/thaumrust_3/hooks/src/glue/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/essentia.rs, mods/thaumrust_3/hooks/src/glue/items/use_items.rs, mods/thaumrust_3/hooks/src/glue/items/wand_draw.rs, mods/thaumrust_3/src/items/mod.rs

## Comments

### 2026-12-28T01:19:12Z · @scaffolder

[scaffolder] done: Added the empty essentia, use_items and wand_draw item glue modules and wired them into glue/items/mod.rs; both crates build.
Files: mods/thaumrust_3/hooks/src/glue/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/essentia.rs, mods/thaumrust_3/hooks/src/glue/items/use_items.rs, mods/thaumrust_3/hooks/src/glue/items/wand_draw.rs
STATUS: done. CHECK: make check-mods MOD=thaumrust_3 pass; cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml pass (1 test); cargo check -q --manifest-path mods/thaumrust_3/hooks/Cargo.toml pass, with dead_code warnings on the glue register functions (see follow_up). The domain items module mods/thaumrust_3/src/items/mod.rs was already there as an empty placeholder and declared in src/lib.rs, so it was left unchanged; the ticket names no submodules for it. The new modules are empty stubs: no item behaviour is implemented.

## Resolution

### 2026-12-28T01:19:12Z · @conductor

Added the empty essentia, use_items and wand_draw item glue modules and wired them into glue/items/mod.rs; both crates build.
