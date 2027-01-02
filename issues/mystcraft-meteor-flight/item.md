---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:entities-meteor
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-entity-contracts', '@mystcraft-entity-contracts-2']
---

# mystcraft: Meteor: flight, impact crater and ore veins

Build the meteor: flight with breaking of blocks in its box, four-tick landing then the five blasts (centre 5, lower 10 and 20 and 10, flaming side blasts), ore pass after the explosion. Done: make contract-check clean for meteor; its level 4 scenario for the crater and ore veins passes.

Size: ~120k tokens.
Covers: meteor
Read first: spec 2. Systems, 8. Hazards
Java: EntityMeteor#j_, EntityMeteor#onImpact, EntityMeteor#newExplosion, EntityMeteor#breakBlocksInAABB
Files: mods/mystcraft/hooks/src/entities/meteor.rs, planning/mods/mystcraft.contract/meteor.json
