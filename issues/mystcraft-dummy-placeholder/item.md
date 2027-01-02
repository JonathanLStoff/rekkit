---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:entities-dummy
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-entity-contracts', '@mystcraft-entity-contracts-2']
---

# mystcraft: Dummy placeholder entity and link particle

Build the invisible dummy entity: placed at a position with yaw and pitch, removes itself on its first tick, never saved. The link particle is a client effect with no server state and is not built here. Done: make contract-check clean for dummy; its level 2 scenario passes.

Size: ~40k tokens.
Covers: dummy
Read first: spec 2. Systems
Java: EntityDummy#EntityDummy, EntityDummy#j_
Files: mods/mystcraft/hooks/src/entities/dummy.rs, planning/mods/mystcraft.contract/dummy.json
