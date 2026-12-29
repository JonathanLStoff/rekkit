---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: wire block drops and pick for ritual_stone (Hooks block_drops and client_pick in lib.rs)

Java RitualStone keeps meta on drop and pick (default block item with meta). BlockPart has no drops or pick hook; the Hooks-level block_drops and client_pick in mods/blood_magic/hooks/src/lib.rs are not owned by this lane. An item stack cannot yet carry the rune into placement.
