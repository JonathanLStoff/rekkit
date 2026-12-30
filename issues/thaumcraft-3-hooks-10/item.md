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

# thaumrust_3 hooks crate: clippy with -D warnings fails in 19 files

cargo clippy --manifest-path mods/thaumrust_3/hooks/Cargo.toml --all-targets -- -D warnings reports 76 errors for the lib. Those I saw are unused functions and fields (client_has_requirements in research.rs, cluster_aspects in smelting_bonus.rs, tint_index in client/particle_bore.rs) and a collapsible if in entities/special_items.rs:780. Files named most often: client/particle_bore.rs, items/research_items.rs, client/particle_block.rs, entities/mobs/zombies.rs. Some may go once other tickets call the unused code. None is in warded_glass.rs.

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
