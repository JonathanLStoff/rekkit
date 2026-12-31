---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 hooks: clippy fails on functions nobody calls yet

cargo clippy -D warnings on mods/thaumrust_3/hooks stops with 30 errors, among them never-used items in glue/blocks/alembic.rs (add), marker.rs (around), render_arcane_bore.rs (client_tick, pipelines, resources_loaded, draw), client/particle_block.rs (smoke_spiral) and client/particle_light.rs (ARC_SIZE). Their callers are still to be wired, probably by tickets in progress.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-share-code.
