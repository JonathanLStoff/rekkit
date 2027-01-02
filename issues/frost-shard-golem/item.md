---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# Frost shard and golem dart carrier items must not be throwable by players

Horizon requires a thrown type to name an own item and throws the type when that item is used. frost_shard and golem_dart are obtainable with /give; the item-use hook should cancel their use. The original has no such items.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket ent-golem-darts (its text names this issue).
