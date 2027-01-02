---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# openblocks: magnet (703) in openblocks.features.json is turtle-only; drop it or mark it left out

The base class EntityMagnet registered as Magnet (id 703) is used only by the ComputerCraft turtle adapter, which is left out. The map's features list still carries it as a crane entity, so the coverage check reports it with no ticket. The crane part registers no entity 703.

## Resolution

### 2026-12-29T23:09:30Z · @issuectl

Done.
