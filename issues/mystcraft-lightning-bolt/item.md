---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:entities-lightning-bolt
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-entity-contracts', '@mystcraft-entity-contracts-2']
---

# mystcraft: Lightning bolt: strike, fire in storms, sounds and struck entities

Build the advanced lightning bolt: sounds, bolt render with its colour, fire at the strike during a storm, struck entities within 3 blocks, sync packet to clients. Done: make contract-check clean for lightning_bolt; its level 2 and 4 scenarios pass.

Size: ~90k tokens.
Covers: lightning_bolt
Read first: spec 2. Systems, 9. Hooks needed
Java: EntityLightningBoltAdv#EntityLightningBoltAdv, EntityLightningBoltAdv#j_, RenderLightningBoltAdv#doRenderLightningBolt
Files: mods/mystcraft/hooks/src/entities/lightning_bolt.rs, planning/mods/mystcraft.contract/lightning_bolt.json
