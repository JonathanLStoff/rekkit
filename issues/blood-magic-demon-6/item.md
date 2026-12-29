---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-chest
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-demon-5', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Demon chest and the village loot pool

The chest is a chest that notifies its portal on open (ITilePortalNode). populateChest(tier) uses one pool: the vanilla dungeon and desert pyramid chest items plus life shard and soul shard (base items 28 and 29, 1 to 2 each, weight 5). Done: make contract-check clean for demon_chest; its level 1, 3 and 4 scenarios pass.

Size: ~120k tokens.
Covers: demon_chest
Read first: spec Demon village and portal (common/demonVillage)
Java: BlockDemonChest, TEDemonChest, DemonVillageLootRegistry
Files: mods/blood_magic/src/demon/chest.rs, mods/blood_magic/hooks/src/glue/village.rs
