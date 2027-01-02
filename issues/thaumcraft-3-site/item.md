---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:og-modules-sites
- mod:thaumrust_3
- role:scaffolder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-research-20', '@thaumcraft-3-world-4']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Site and villager glue modules

Add these five files to the worldgen glue module the same way, each with an empty register function. Done: the hooks crate builds. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~40k tokens.
Read first: spec Engine support
Files: mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/hilltop.rs, mods/thaumrust_3/hooks/src/glue/worldgen/mound.rs, mods/thaumrust_3/hooks/src/glue/worldgen/tower.rs, mods/thaumrust_3/hooks/src/glue/worldgen/villager.rs, mods/thaumrust_3/hooks/src/glue/worldgen/villager_look.rs

## Comments

### 2026-12-28T03:00:57Z · @scaffolder

[scaffolder] done: Added the empty worldgen glue modules hilltop, mound, tower, villager and villager_look, declared and called in worldgen/mod.rs; the hooks crate builds.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/hilltop.rs, mods/thaumrust_3/hooks/src/glue/worldgen/mound.rs, mods/thaumrust_3/hooks/src/glue/worldgen/tower.rs, mods/thaumrust_3/hooks/src/glue/worldgen/villager.rs, mods/thaumrust_3/hooks/src/glue/worldgen/villager_look.rs
STATUS: done. CHECK: make check-mods MOD=thaumrust_3 pass; cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml pass; cargo build -q --manifest-path mods/thaumrust_3/hooks/Cargo.toml pass, with dead_code warnings for every glue register function (see follow_up). worldgen/regen.rs has no register function, so mod.rs does not call one; left as it was.

## Resolution

### 2026-12-28T03:00:57Z · @conductor

Added the empty worldgen glue modules hilltop, mound, tower, villager and villager_look, declared and called in worldgen/mod.rs; the hooks crate builds.
