---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-modules
- mod:thaumrust_3
- role:scaffolder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crate']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Entity glue modules

Create the entities module of the hooks crate with an empty register function per file, called from entities/mod.rs, so later tickets each edit their own file. The mod must be scaffolded first; the glue root declares this module. Done: the hooks crate builds. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~50k tokens.
Read first: spec Engine support
Files: mods/thaumrust_3/hooks/src/glue/entities/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs, mods/thaumrust_3/hooks/src/glue/entities/special_items.rs, mods/thaumrust_3/hooks/src/glue/entities/falling_goo.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs

## Comments

### 2026-12-28T01:07:52Z · @scaffolder

[scaffolder] done: Entities module of the hooks crate: an empty register per file, called from entities/mod.rs. The hooks crate builds, with 5 dead-code warnings until lib.rs calls it.
Files: mods/thaumrust_3/hooks/src/glue/entities/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs, mods/thaumrust_3/hooks/src/glue/entities/special_items.rs, mods/thaumrust_3/hooks/src/glue/entities/falling_goo.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs
STATUS: done. CHECK: cargo build --manifest-path mods/thaumrust_3/hooks/Cargo.toml pass (5 'function register is never used' warnings); make check-mods MOD=thaumrust_3 pass; cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml pass. Each file has register(&mut dyn Registrar, &RegistrationContext). Nothing calls glue::entities::register yet: hooks/src/lib.rs is not in this ticket's files.

## Resolution

### 2026-12-28T01:07:52Z · @conductor

Entities module of the hooks crate: an empty register per file, called from entities/mod.rs. The hooks crate builds, with 5 dead-code warnings until lib.rs calls it.
