---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: crystal_core contract scenario expects obsidian, the Java drops a nether star

'crystal core breaks into obsidian and 2 to 4 of each shard' expects 1 minecraft:obsidian, while 'crystal core B: mined, it leaves a nether star and 20 shards' expects a nether star; both cannot pass. BlockCrystal#getBlockDropped:106 adds new ur(up.bS), an Item field (not a block), and the spec's correction says nether star. The loot table follows the Java. Test-smith.

## Resolution

### 2026-12-28T21:15:19Z · @conductor

Settled in the contract.
