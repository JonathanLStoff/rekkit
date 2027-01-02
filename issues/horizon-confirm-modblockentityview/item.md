---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# horizon: confirm ModBlockEntityView write-back (DerefMut) and ModBlockEntity accessors for block entity tick edits

The altar must write LP and Progress from block_entity_tick; the doc comments say the whole entity may not be replaced, so the field write path needs confirming from horizon-mod-vocab block/types.rs.
