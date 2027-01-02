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

# thaumrust_3: world generation must place obsidian totems with their carved state

For thaumcraft-3-hilltop-2 and thaumcraft-3-aura-2, both open. Totems set from a tick with LevelRef::set_block should get their state from the block's on_place (not played). Totems placed by a feature's set_block or with UPDATE_SKIP_ON_PLACE stay plain unless the caller places host.block_state_id(&tc::obsidian_totem::Look::of(totem_above, totem_below, pos).state()).

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-wire-3.
