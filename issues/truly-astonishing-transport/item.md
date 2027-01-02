---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:lk-modules-src
- mod:thaumrust_3
- role:scaffolder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crate']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Block logic submodules

Declare these submodules, each file empty but compiling: infusion_altar::{sources, structure}; magic_mirror::{transport}; render::{arcane_bore, crystals, devices, essentia, flux_goo, infusion_altar, starfield}; research_table::{bonus, structure}. Done: the crate builds. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~40k tokens.
Files: mods/thaumrust_3/src/infusion_altar/mod.rs, mods/thaumrust_3/src/magic_mirror/mod.rs, mods/thaumrust_3/src/render/mod.rs, mods/thaumrust_3/src/research_table/mod.rs

## Comments

### 2026-12-28T03:01:58Z · @scaffolder

[scaffolder] done: Declared the 12 empty submodules of infusion_altar, magic_mirror, render and research_table; the crate builds.
Files: mods/thaumrust_3/src/infusion_altar/mod.rs, mods/thaumrust_3/src/infusion_altar/sources.rs, mods/thaumrust_3/src/infusion_altar/structure.rs, mods/thaumrust_3/src/magic_mirror/mod.rs, mods/thaumrust_3/src/magic_mirror/transport.rs, mods/thaumrust_3/src/render/mod.rs, mods/thaumrust_3/src/render/arcane_bore.rs, mods/thaumrust_3/src/render/crystals.rs, mods/thaumrust_3/src/render/devices.rs, mods/thaumrust_3/src/render/essentia.rs, mods/thaumrust_3/src/render/flux_goo.rs, mods/thaumrust_3/src/render/infusion_altar.rs, mods/thaumrust_3/src/render/starfield.rs, mods/thaumrust_3/src/research_table/mod.rs, mods/thaumrust_3/src/research_table/bonus.rs, mods/thaumrust_3/src/research_table/structure.rs
STATUS: done. CHECK: make check-mods MOD=thaumrust_3 pass; cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml pass (1 test). Each submodule holds only a doc comment.

## Resolution

### 2026-12-28T03:01:58Z · @conductor

Declared the 12 empty submodules of infusion_altar, magic_mirror, render and research_table; the crate builds.
