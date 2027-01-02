---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# outline: duplicate attribute lines for mounted_block and crane_magnet_pick_drop

planning/mods/openblocks.features.json lists the block pick cell and release twice in crane_magnet_pick_drop (one says the block is carried as an entity, one says taken out of the world, answer 7) and mounted_block keeps the older 'stores the block's id and meta' line next to 'stores the whole block state'; EntityBlock.java 116-138 keeps name and meta, so the older line is outdated: one line each should remain.

## Resolution

### 2026-12-30T02:13:23Z · @conductor

Corrected in 0685148a: every statement the group files had replaced (50, and 5 of these two entries) is out of the attribute list.
