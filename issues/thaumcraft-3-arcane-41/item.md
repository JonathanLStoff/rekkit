---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: arcane door glue must override the iron door template's redstone, support and piston behaviour

For thaumcraft-3-arcane-21. The iron_door template is expected to open on redstone, fall when the block below goes and break under a piston (not tested in game). BlockArcaneDoor:250-315 ignores redstone and the block below, and :330 (q_ returns 2) blocks pistons. If a hook cannot suppress these, the template must change to a plain one with state_properties and shapes, and placement moves into code.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

In the ticket be2-door.
