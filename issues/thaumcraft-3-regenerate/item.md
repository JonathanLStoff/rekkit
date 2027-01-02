---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: regenerate cinnabar and amber in old chunks (cinnibar_ore, amber_ore, regen_key)

The per-chunk ore_veins scenarios reload saved chunks with these switches on. A search of the mod's Rust for cinnibar_ore and amber_ore found them only in src/config.rs, so no caller was seen. It should run 15 tries a chunk with the placements of thaumrust_3:ore_cinnabar and thaumrust_3:ore_amber.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket o3-regen.
