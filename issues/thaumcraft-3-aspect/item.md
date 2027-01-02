---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o1-modules
- mod:thaumrust_3
- role:scaffolder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crate']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Aspect, recipe, research and client modules

Declare the empty modules the o1 tickets fill. Done: the crate builds. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~40k tokens.
Files: mods/thaumrust_3/src/aspects/mod.rs, mods/thaumrust_3/src/recipes/mod.rs, mods/thaumrust_3/src/research/mod.rs, mods/thaumrust_3/src/client/mod.rs, mods/thaumrust_3/hooks/src/glue/client/mod.rs

## Comments

### 2026-12-28T01:10:09Z · @scaffolder

[scaffolder] done: Declared the 27 empty modules the o1 tickets fill (16 domain, 11 client glue); both crates build.
Files: mods/thaumrust_3/src/aspects/mod.rs, mods/thaumrust_3/src/aspects/aspect.rs, mods/thaumrust_3/src/aspects/list.rs, mods/thaumrust_3/src/aspects/table.rs, mods/thaumrust_3/src/recipes/mod.rs, mods/thaumrust_3/src/recipes/arcane.rs, mods/thaumrust_3/src/recipes/book.rs, mods/thaumrust_3/src/recipes/crucible.rs, mods/thaumrust_3/src/recipes/grid.rs, mods/thaumrust_3/src/recipes/infusion.rs, mods/thaumrust_3/src/research/mod.rs, mods/thaumrust_3/src/research/entry.rs, mods/thaumrust_3/src/research/list.rs, mods/thaumrust_3/src/client/mod.rs, mods/thaumrust_3/src/client/goggles_hud.rs, mods/thaumrust_3/src/client/needle.rs, mods/thaumrust_3/src/client/nodes.rs, mods/thaumrust_3/src/client/notes_view.rs, mods/thaumrust_3/src/client/screen_aspects.rs, mods/thaumrust_3/src/client/wand_hud.rs, mods/thaumrust_3/hooks/src/glue/client/mod.rs, mods/thaumrust_3/hooks/src/glue/client/goggles_hud.rs, mods/thaumrust_3/hooks/src/glue/client/held_items.rs, mods/thaumrust_3/hooks/src/glue/client/held_notes.rs, mods/thaumrust_3/hooks/src/glue/client/held_thaumometer.rs, mods/thaumrust_3/hooks/src/glue/client/node_sparks.rs, mods/thaumrust_3/hooks/src/glue/client/particle_block.rs, mods/thaumrust_3/hooks/src/glue/client/particle_bore.rs, mods/thaumrust_3/hooks/src/glue/client/particle_light.rs, mods/thaumrust_3/hooks/src/glue/client/particles.rs, mods/thaumrust_3/hooks/src/glue/client/screen_aspects.rs, mods/thaumrust_3/hooks/src/glue/client/wand_hud.rs
STATUS: done. CHECK: make check-mods MOD=thaumrust_3 pass; cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml pass (1 test); cargo check of mods/thaumrust_3/hooks/Cargo.toml pass, with only dead-code warnings for the existing unused register stubs in glue/blocks and glue/entities. The brief did not name the modules, so the list comes from the Files lines of the tickets labelled key:o1-*. Modules of the o2 and o3 module tickets (aura-5, research-20) and aspect_icon (aspect-2, which edits glue/client/mod.rs itself) were left to those tickets. Every module file holds only a doc comment; the client glue has no register functions and nothing calls it yet.

## Resolution

### 2026-12-28T01:10:09Z · @conductor

Declared the 27 empty modules the o1 tickets fill (16 domain, 11 client glue); both crates build.
