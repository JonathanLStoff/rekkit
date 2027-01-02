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

# thaumrust_3: golems do not open the lid of a hungry chest

Severity low, owner hook-engineer. Port: hooks/src/glue/entities/golems/lid.rs:9, CHESTS lists only minecraft:chest and minecraft:trapped_chest. Java: the golem AIs call l_() and f() on any inventory they use when golemChestInteract is on (AIPlaceHomeInv:61-68, AITakeSupplyInv:45-50, AIPlaceProvideInv:80-84), and TileChestHungry.l_:145 raises its viewer count, which moves its lid and sounds. Fix: for thaumrust_3:hungry_chest count the golem as a viewer in hungry_chest.rs (HEARD and the message to the clients), together with the players who look into it.

## Resolution

### 2026-12-28T21:37:14Z · @conductor

In tc3-golem-faces / tc3-review-golemlook; the straw golem's tests were corrected and pass.
