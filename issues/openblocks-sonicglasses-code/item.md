---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-sonicglasses
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-sonicglasses-content', '@openblocks-scaffold-openblocks', '@openblocks-sonicglasses-contract', '@openblocks-sonicglasses-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: sonicglasses: code

Helmet armour: worn in the head slot and drawn with its own model (the head display) with texture glasses.png; dungeon loot when sonicGlassesLoot is on (min 1, max 1, weight 2). Done: make contract-check clean for sonicglasses; its scenarios at the levels in planning/mods/openblocks.features.json pass.

Size: ~90k tokens.
Covers: sonicglasses
Read first: spec sonicglasses
Java: ItemSonicGlasses#ItemSonicGlasses, ItemSonicGlasses#isValidArmor, ItemSonicGlasses#getArmorModel, ItemSonicGlasses#getArmorTexture, ModelSonicGlasses#ModelSonicGlasses
Files: mods/openblocks/src/gadgets/sonicglasses.rs, mods/openblocks/hooks/src/gadgets/sonicglasses.rs

## Comments

### 2026-12-30T08:37:01Z · @domain-builder

[domain-builder] done: Sonic glasses in dungeon chests when the setting is on; worn look by data
Files: mods/openblocks/src/gadgets/sonicglasses.rs, mods/openblocks/hooks/src/gadgets/sonicglasses.rs, mods/openblocks/hooks/src/lib.rs
STATUS done. loot.sonicGlasses adds one entry of weight 2 to the first pool of chests/simple_dungeon; read when the tables load, so a change counts from the next /reload. Run g2k: 200 chests with the setting on held glasses (chance of a miss about 0.2 %). NOT PLAYED: that none are there with the setting off (a unit test only). The worn look: the two photo scenarios of the contract (worn look, darkness) pass on the final build (run g2l). cargo test (domain crate): 211 pass; clippy of the domain crate clean; clippy of the hooks crate names nothing in gadgets (one error stands in src/xp/xpdrain.rs:30, type_complexity, the xp agent's file).

## Resolution

### 2026-12-30T08:37:01Z · @conductor

Sonic glasses in dungeon chests when the setting is on; worn look by data
