---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-modules-a
- mod:thaumrust_3
- role:scaffolder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crate']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Item glue modules: wands and tools

Create the items module of the hooks crate with an empty register function per file, called from items/mod.rs, so later tickets each edit their own file. The mod must be scaffolded first; the glue root declares this module. Done: the hooks crate builds. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~50k tokens.
Files: mods/thaumrust_3/hooks/src/glue/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, mods/thaumrust_3/hooks/src/glue/items/attack_wands.rs, mods/thaumrust_3/hooks/src/glue/items/world_wands.rs, mods/thaumrust_3/hooks/src/glue/items/tools.rs, mods/thaumrust_3/hooks/src/glue/items/worn.rs

## Comments

### 2026-12-28T01:18:20Z · @scaffolder

[scaffolder] done: Items glue module created: five files with an empty register each, called from items/mod.rs; the hooks crate builds.
Files: mods/thaumrust_3/hooks/src/glue/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, mods/thaumrust_3/hooks/src/glue/items/attack_wands.rs, mods/thaumrust_3/hooks/src/glue/items/world_wands.rs, mods/thaumrust_3/hooks/src/glue/items/tools.rs, mods/thaumrust_3/hooks/src/glue/items/worn.rs
STATUS: done. CHECK: make check-mods MOD=thaumrust_3 pass; cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml pass (1 test); cargo build -q --manifest-path mods/thaumrust_3/hooks/Cargo.toml pass, with dead_code warnings because lib.rs does not call the glue's register functions yet (see the follow_up). Signature is register(r: &mut dyn Registrar), as in glue/blocks.

## Resolution

### 2026-12-28T01:18:20Z · @conductor

Items glue module created: five files with an empty register each, called from items/mod.rs; the hooks crate builds.
