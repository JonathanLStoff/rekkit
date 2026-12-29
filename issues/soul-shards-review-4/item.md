---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: review and add the e2e_actions.json entries make e2e-gen drafts

make e2e-gen MOD=soul_shards adds 46 draft stage_3_interactions and the custom recipe type soul_shards:soul_forge that the committed file lacks. The committed file also still holds 24 entries marked draft. Each needs checking; many of the new ones list minecraft:air as a target block, which looks wrong for an item-on-block interaction. They were not kept in this ticket.

## Resolution

### 2026-12-28T17:54:09Z · @conductor

Same work as soul-shards-review; its details were moved there.
