---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:og-modules
- mod:thaumrust_3
- role:scaffolder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crate']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: World generation glue modules

Create the worldgen module of the hooks crate with an empty register function per file, called from worldgen/mod.rs, so later tickets each edit their own file. The mod must be scaffolded first; the glue root declares this module. Done: the hooks crate builds. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~50k tokens.
Read first: spec Engine support
Files: mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/queue.rs, mods/thaumrust_3/hooks/src/glue/worldgen/greatwood.rs, mods/thaumrust_3/hooks/src/glue/worldgen/silverwood.rs, mods/thaumrust_3/hooks/src/glue/worldgen/infused.rs, mods/thaumrust_3/hooks/src/glue/worldgen/nodes.rs

## Comments

### 2026-12-28T02:59:10Z · @scaffolder

[scaffolder] done: Worldgen glue module created: five files with an empty register function each, called from worldgen/mod.rs; the hooks crate builds.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/queue.rs, mods/thaumrust_3/hooks/src/glue/worldgen/greatwood.rs, mods/thaumrust_3/hooks/src/glue/worldgen/silverwood.rs, mods/thaumrust_3/hooks/src/glue/worldgen/infused.rs, mods/thaumrust_3/hooks/src/glue/worldgen/nodes.rs
STATUS: done. CHECK: make check-mods MOD=thaumrust_3 pass; cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml pass; cargo build -q --manifest-path mods/thaumrust_3/hooks/Cargo.toml pass, with dead-code warnings ('function register is never used') for every glue module, these six included, because lib.rs does not call the glue yet. Signature is register(&mut dyn Registrar), the same as glue/blocks and glue/items. No progress line was appended to target/fleet/progress (the shell call was refused).

## Resolution

### 2026-12-28T02:59:10Z · @conductor

Worldgen glue module created: five files with an empty register function each, called from worldgen/mod.rs; the hooks crate builds.
