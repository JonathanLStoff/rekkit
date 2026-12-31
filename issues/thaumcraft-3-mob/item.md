---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-modules-mobs
- mod:thaumrust_3
- role:scaffolder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-entity']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Mob glue modules

Add the mobs submodule with an empty register function per file, called from entities/mod.rs. Done: the hooks crate builds. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~40k tokens.
Read first: spec Engine support
Files: mods/thaumrust_3/hooks/src/glue/entities/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/wisp.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/firebat.rs

## Comments

### 2026-12-28T01:39:12Z · @scaffolder

[scaffolder] done: Added the entities/mobs submodule with empty register functions for zombies, wisp and firebat, called from entities/mod.rs; the hooks crate builds.
Files: mods/thaumrust_3/hooks/src/glue/entities/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/wisp.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/firebat.rs
STATUS: done. CHECK: make check-mods MOD=thaumrust_3 pass; cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml pass; cargo build -q --manifest-path mods/thaumrust_3/hooks/Cargo.toml pass, with dead_code warnings (see follow_up). The three mob files are empty stubs: no mob behaviour yet.

## Resolution

### 2026-12-28T01:39:12Z · @conductor

Added the entities/mobs submodule with empty register functions for zombies, wisp and firebat, called from entities/mod.rs; the hooks crate builds.
