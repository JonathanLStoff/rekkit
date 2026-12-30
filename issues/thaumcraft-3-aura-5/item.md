---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-modules
- mod:thaumrust_3
- role:scaffolder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspect', '@thaumcraft-3-crate']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Aura, config and data modules

Declare the modules this part fills, each file empty but compiling: logic aura::{node, exchange, flux}, config, aspects::objects_mods, research::{entries_a, entries_b, entries_c, entries_d}; glue aura, aura_sync, aura_render, flux_events, config. Keep what other module tickets declared. Done: both crates build. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~40k tokens.
Read first: spec Aura node engine
Files: mods/thaumrust_3/src/lib.rs, mods/thaumrust_3/src/aura/mod.rs, mods/thaumrust_3/src/aspects/mod.rs, mods/thaumrust_3/src/research/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/mod.rs

## Comments

### 2026-12-28T01:11:24Z · @scaffolder

[scaffolder] done: Declared the aura, config and data modules as empty files in the domain and hooks crates; both crates build.
Files: mods/thaumrust_3/src/aura/mod.rs, mods/thaumrust_3/src/aura/node.rs, mods/thaumrust_3/src/aura/exchange.rs, mods/thaumrust_3/src/aura/flux.rs, mods/thaumrust_3/src/aspects/mod.rs, mods/thaumrust_3/src/aspects/objects_mods.rs, mods/thaumrust_3/src/research/mod.rs, mods/thaumrust_3/src/research/entries_a.rs, mods/thaumrust_3/src/research/entries_b.rs, mods/thaumrust_3/src/research/entries_c.rs, mods/thaumrust_3/src/research/entries_d.rs, mods/thaumrust_3/hooks/src/glue/mod.rs, mods/thaumrust_3/hooks/src/glue/aura.rs, mods/thaumrust_3/hooks/src/glue/aura_sync.rs, mods/thaumrust_3/hooks/src/glue/aura_render.rs, mods/thaumrust_3/hooks/src/glue/flux_events.rs, mods/thaumrust_3/hooks/src/glue/config.rs
CHECK: make check-mods MOD=thaumrust_3 pass; cargo test -q (domain crate) pass, 1 test; cargo build -q (hooks crate) pass, with dead_code warnings. The warnings are all about `register` functions in glue/blocks and glue/entities that earlier tickets added: hooks/src/lib.rs does not call them yet. None come from the new files. The domain `config` module was already declared and its file already existed, so src/lib.rs and hooks/src/lib.rs are unchanged. The new glue files have no `register` function; the ticket that fills each one adds it and its call.

## Resolution

### 2026-12-28T01:11:24Z · @conductor

Declared the aura, config and data modules as empty files in the domain and hooks crates; both crates build.
