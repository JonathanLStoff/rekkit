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

# thaumrust_3: a clay golem goes for the fuel in a furnace marked from below, which it cannot take

Severity medium, owner hook-engineer. Port: hooks/src/glue/entities/golems/supply.rs, plan()/offer and take(). Java: AITakeSupplyInv.a:37-58 with Utils.getMarkedSlots, and Utils.getContainersWithGoods:281, read only the slots of the marked side; Forge 1.4.7's bottom side is the output slot alone (from memory). The engine shows slots [output, fuel] on the bottom face (horizon-client machines/mod.rs:168), and can_take refuses everything but buckets from the fuel slot. So a golem that wants coal or charcoal is offered the burning furnace's fuel, walks there, native_extract_item gives 0, and it tries again at every look; a chest further away that has the item is never chosen. provide.rs take() already skips a slot that gives nothing. Fix: offer only slots that an extraction in a rolled back transaction gives something from, and use the same view for the home container's count. Test: marker under a furnace with charcoal as fuel and no output, plus a marked chest with charcoal further away.

## Resolution

### 2026-12-28T21:37:14Z · @conductor

In tc3-golem-faces / tc3-review-golemlook; the straw golem's tests were corrected and pass.
