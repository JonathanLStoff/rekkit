---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: angry zombie lacks the zombie's rare drop (content-author)

Severity medium. Port: content/data/thaumrust_3/loot_table/entities/angry_zombie.json has only the rotten flesh and brain pools. Java: EntityBrainyZombie extends qr (EntityZombie) and does not override the rare drop method l(int), as EntityGiantBrainyZombie does, so it inherits the zombie's: one of iron ingot, carrot or potato. The three items are from knowledge of 1.4.7 vanilla, whose code is not in the archive; the giant's own list keeps carrot and potato. Fix: add a third pool like the giant's (killed_by_player, 0.025 plus 0.005 per Looting level) with those three, and a line in the outline and the contract.

## Resolution

### 2026-12-28T21:27:42Z · @conductor

In tc3-mob-tags, the split reviews, or corrected in the contracts.
