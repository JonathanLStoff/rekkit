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

# thaumrust_3: hooks crate fails clippy -D warnings in files outside the bore

cargo clippy --manifest-path mods/thaumrust_3/hooks/Cargo.toml --all-targets -- -D warnings has findings in entities/mobs/{firebat,wisp,zombies}.rs, entities/{projectiles,special_items}.rs, items/casting_wand.rs, research.rs, blocks/{alembic,crucible,marker}.rs, client/particle_block.rs, derived_aspects.rs and worldgen/villager.rs. At least four are functions or variants nothing uses (Target::Point, spend_quietly, has_requirements, client_has_requirements, spawn_wizard), which may mean a caller is not wired.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-share-code.
