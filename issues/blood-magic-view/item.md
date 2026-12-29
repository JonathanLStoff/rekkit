---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: View needs redstone power and a block-entity rune query

run_stone takes powered as a parameter, so the glue can supply it, but the view has no way to read it. ITileRitualStone matching in the layout check also needs a View query, since Cell only has a block_entity flag. Owner: the world.rs worker.
