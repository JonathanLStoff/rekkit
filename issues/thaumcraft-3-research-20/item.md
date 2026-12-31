---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-modules
- mod:thaumrust_3
- role:scaffolder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspect', '@thaumcraft-3-aura-5', '@thaumcraft-3-world-4']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Research, network and leftovers: modules

Declare the modules this part fills, each file empty but compiling: logic research::{notes, known, book}, aspects::{derive, bonus}, recipes::{crucible_choice, bonus}, net; glue net, net_effects, research, derived_aspects, crucible_wand, owner_rules, smelting_bonus, worldgen::regen. Keep what other module tickets declared. Done: both crates build. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~30k tokens.
Files: mods/thaumrust_3/src/research/mod.rs, mods/thaumrust_3/src/aspects/mod.rs, mods/thaumrust_3/src/recipes/mod.rs, mods/thaumrust_3/src/lib.rs, mods/thaumrust_3/hooks/src/glue/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs

## Comments

### 2026-12-28T03:00:07Z · @scaffolder

[scaffolder] done: Declared the 16 research, network and leftover modules, each an empty file with a doc comment; both crates build.
Files: mods/thaumrust_3/src/lib.rs, mods/thaumrust_3/src/net.rs, mods/thaumrust_3/src/research/mod.rs, mods/thaumrust_3/src/research/notes.rs, mods/thaumrust_3/src/research/known.rs, mods/thaumrust_3/src/research/book.rs, mods/thaumrust_3/src/aspects/mod.rs, mods/thaumrust_3/src/aspects/derive.rs, mods/thaumrust_3/src/aspects/bonus.rs, mods/thaumrust_3/src/recipes/mod.rs, mods/thaumrust_3/src/recipes/crucible_choice.rs, mods/thaumrust_3/src/recipes/bonus.rs, mods/thaumrust_3/hooks/src/glue/mod.rs, mods/thaumrust_3/hooks/src/glue/net.rs, mods/thaumrust_3/hooks/src/glue/net_effects.rs, mods/thaumrust_3/hooks/src/glue/research.rs, mods/thaumrust_3/hooks/src/glue/derived_aspects.rs, mods/thaumrust_3/hooks/src/glue/crucible_wand.rs, mods/thaumrust_3/hooks/src/glue/owner_rules.rs, mods/thaumrust_3/hooks/src/glue/smelting_bonus.rs, mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/regen.rs
STATUS: done. CHECK: make check-mods MOD=thaumrust_3 pass; cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml pass (1 test); cargo check -q --manifest-path mods/thaumrust_3/hooks/Cargo.toml pass, with dead_code warnings for the existing glue register functions (none from the new files). Existing module declarations kept. The new glue files have no register function, and worldgen::register does not call regen: the ticket that fills each file adds its own. The mod's files are not tracked by git yet, so git diff shows nothing for them.

## Resolution

### 2026-12-28T03:00:07Z · @conductor

Declared the 16 research, network and leftover modules, each an empty file with a doc comment; both crates build.
