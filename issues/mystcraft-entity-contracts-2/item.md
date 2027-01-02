---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:entities-contract-b
- mod:mystcraft
- role:test-smith
- step:2
- ticket
- needs-split
---

# mystcraft: Entity contracts (second pass): linkbook entity, meteor, falling block, lightning bolt, dummy

Independent second contract for the five entities, written from the Java only; do not read the first pass. Done: contract files valid for all five entities; scenarios for each attribute at its level.

Size: ~80k tokens.
Covers: linkbook_entity, meteor, falling_block, lightning_bolt, dummy
Read first: spec 2. Systems, 9. Hooks needed
Java: EntityLinkbook#a, EntityMeteor#j_, EntityFallingBlock#j_, EntityLightningBoltAdv#j_
Files: planning/mods/mystcraft.contract_b/linkbook_entity.json, planning/mods/mystcraft.contract_b/meteor.json, planning/mods/mystcraft.contract_b/falling_block.json, planning/mods/mystcraft.contract_b/lightning_bolt.json, planning/mods/mystcraft.contract_b/dummy.json

## Comments

### 2026-12-31T10:48:02Z · @test-smith

[test-smith] partial: Five B entity contracts written from the Java (EntityMeteor, EntityFallingBlock, EntityLightningBoltAdv, EntityLinkbook, EntityDummy). Scenarios only for meteor (falls, removed on impact) and lightning_bolt (fire beside a flammable block). Falling block, linkbook and dummy have no scenarios; dummy is code only. make contract-check MOD=mystcraft crashes in scripts/contract_check.py on expect_item given as a string (a file in the folder, not mine), so it is unproven.
Files: planning/mods/mystcraft.contract_b/meteor.json, planning/mods/mystcraft.contract_b/falling_block.json, planning/mods/mystcraft.contract_b/lightning_bolt.json, planning/mods/mystcraft.contract_b/linkbook_entity.json, planning/mods/mystcraft.contract_b/dummy.json
Attribute names are my own, the outline was not read. Entity type ids mystcraft:<id> are guesses. Meteor Motion via nbt is unverified. Linkbook max_health is null: its health comes from the book (ItemLinking), not a constant. Meteor ctor size 10x10, ore 1/20 K, 1/10 L, 1/40 J after the explosion. Linkbook decay 1 damage per 10000 ticks.

### 2026-12-31T20:41:54Z · @test-smith

[test-smith] partial: No files edited. Every scenarios list stays empty. Files with a stated reason (not_observable/no_scenario) were kept as written. Not verified against the spec. contract-check MOD=mystcraft: 0 problems. Open: vial.json, liquid.json, linkbook_entity.json and network_packets.json (contract_b) state no reason for empty scenarios; scenario steps not written because the step vocabulary was not read in this slice.

### 2026-12-31T20:41:54Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
