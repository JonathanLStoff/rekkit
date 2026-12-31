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

# thaumrust_3: confirm a piston breaks nitor in 1.4.7

nitor got POPPED for its circuits material, as the ticket asks, but BlockNitor extends akb (BlockContainer) and 1.4.7 pistons may refuse any block with a tile entity whatever its material. No vanilla 1.4.7 source was at hand. If they do, nitor needs IMMOVEABLE.

## Resolution

### 2026-12-28T22:36:46Z · @conductor

Taken into the contract, or in tc3-piston-flags.
