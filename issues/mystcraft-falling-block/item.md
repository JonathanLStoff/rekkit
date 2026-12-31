---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:entities-falling-block
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-entity-contracts', '@mystcraft-entity-contracts-2']
---

# mystcraft: Falling block: gravity, landing and cascade

Build the falling block: gravity, landing as its block with tile data, drop as item when it cannot place, cascade of the column on its first tick, removal below y -10. Done: make contract-check clean for falling_block; its level 4 scenarios pass.

Size: ~90k tokens.
Covers: falling_block
Read first: spec 2. Systems, 9. Hooks needed
Java: EntityFallingBlock#j_, EntityFallingBlock#drop, EntityFallingBlock#cascade
Files: mods/mystcraft/hooks/src/entities/falling_block.rs, planning/mods/mystcraft.contract/falling_block.json
