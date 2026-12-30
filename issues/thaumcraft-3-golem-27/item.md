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

# thaumrust_3: golem placers' core variants in the creative tab

After the pack_mod.py fix: after each of wood_, clay_ and stone_golem_worker add {"id": ..., "components": {"minecraft:custom_data": {"core": 1..4}}} (ItemGolemPlacer:152-160). 12 entries are missing until then.

## Resolution

### 2026-12-28T05:53:31Z · @conductor

pack_mod.py fixed; the rest is in the tickets it-content-placers-a, it-golem-placer and tc3-content-loose-ends.
