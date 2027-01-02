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

# thaumrust_3: hooks crate has unused functions that fail clippy -D warnings

cargo clippy --all-targets -- -D warnings gives 83 errors for the lib; those seen are dead code waiting for callers in other tickets (aspect_table.rs, aura.rs, particle_block.rs, casting_wand.rs, recipe_types.rs, shoot_frost_shard in projectiles.rs, placer_data in use_items.rs and more). Check again once the mod is wired up.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-wire-2.
