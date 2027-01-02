---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:entities-contract-a
- mod:mystcraft
- role:test-smith
- step:2
- ticket
---

# mystcraft: Entity contracts: linkbook entity, meteor, falling block, lightning bolt, dummy

Write the entity contract files from the Java: spawn, health or fall behaviour and the attributes listed in entities.features.json, with a scenario at the stated level for each. Done: contract files valid for all five entities; scenarios for each attribute at its level.

Size: ~80k tokens.
Covers: linkbook_entity, meteor, falling_block, lightning_bolt, dummy
Read first: spec 2. Systems, 9. Hooks needed
Java: EntityLinkbook#a, EntityMeteor#j_, EntityFallingBlock#j_, EntityLightningBoltAdv#j_
Files: planning/mods/mystcraft.contract/linkbook_entity.json, planning/mods/mystcraft.contract/meteor.json, planning/mods/mystcraft.contract/falling_block.json, planning/mods/mystcraft.contract/lightning_bolt.json, planning/mods/mystcraft.contract/dummy.json

## Comments

### 2026-12-31T10:44:42Z · @test-smith

[test-smith] partial: Entity A contracts written for linkbook, meteor, falling block, lightning bolt; dummy has no scenario (code-only).
Files: planning/mods/mystcraft.contract/linkbook_entity.json, planning/mods/mystcraft.contract/meteor.json, planning/mods/mystcraft.contract/falling_block.json, planning/mods/mystcraft.contract/lightning_bolt.json, planning/mods/mystcraft.contract/dummy.json
Written from planning/mods/mystcraft.parts/entities.md, not re-read from Java. Scenario steps for entities use names not yet checked against planning/harness.md; contract-check not run. Lightning 'thunder' message and bolt entity id unverified. Dummy has not_observable reason.
