---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: scenario 'portable_hole stops recharging when the node's few vis are used up [b]' fails: 15 recharges where at most 10 are expected

planning/mods/thaumrust_3.contract/portable_hole.json:6607. Held 60 ticks at wear 305 beside a node added with 5 vis (base 100), the item ends at 155; the scenario wants 205..255. It fails the same way when played alone, so no other scenario causes it, and tc3-fix-ward did not touch the recharge. Not established: whether the node regains vis too fast, another node is in reach, or the scenario's bounds are wrong. Settle it from ItemPortableHole#a:20-24 and AuraManager (decreaseClosestAura:259 and the node's regeneration).

## Resolution

### 2026-12-29T09:33:21Z · @conductor

tc3-fix-small
