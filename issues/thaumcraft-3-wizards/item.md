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

# thaumrust_3: the wizard's shard offer only ever gives 2 air shards

villager_trade/wizard/buy_shards.json (an earlier ticket's) gives a fixed 2 air shards; VillageManager.java:19 gives 2 + nextInt(2) shards of kind nextInt(5) (air, fire, water, earth, vis). The engine cannot roll a given item or count, so it needs ten offers (five kinds, 2 or 3 each) and trade_set/wizard.json reweighted: each shard offer 1, each wand offer 5, nuggets 20, every other 10. The scenarios do not catch it: they accept any one kind.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-trades-2.
