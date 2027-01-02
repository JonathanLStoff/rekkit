---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# openblocks outline: how many of the drawn trades a villager gets

From my knowledge of 1.7.10, vanilla shuffled the drawn list and gave one entry at first and one more after each new level; RadioVillagerTradeManager.java 25-41 only fills the list. The ticket and the code give the whole list at once. Check against the vanilla class.

## Resolution

### 2026-12-30T02:49:03Z · @conductor

Decided from the vanilla rule: one of the drawn trades at first, one more for each new level; the code follows.
