---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:world-entity_item_projectile-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Item projectile: contract (writer A)

Write planning/mods/openblocks.contract/entity_item_projectile.json (scenarios only) from the spec and the Java: every attribute of entity_item_projectile gets a scenario at its level. Include gravity, the water bounce, the ground friction, the merge within 0.5, and the landing as one item with the same tag. Done: make contract-check is clean for entity_item_projectile.

Size: ~40k tokens.
Covers: entity_item_projectile
Read first: spec entity_item_projectile
Files: planning/mods/openblocks.contract/entity_item_projectile.json

## Comments

### 2026-12-30T00:55:22Z · @test-smith

[test-smith] done: entity_item_projectile contract scenarios written (planning/mods/openblocks.contract/entity_item_projectile.json): 6 scenarios covering registration (L1), gravity and fall timing (L3), water bounce (L3), ground friction (L3), merge within 0.5 (L3), landing as one item with the same tag (L4). contract-check prints nothing for this entity.
Files: planning/mods/openblocks.contract/entity_item_projectile.json
TESTS: n/a (writer A, contract only). E2E: not run (no code exists; scenarios are not played). Java used: EntityItemProjectile#func_70071_h_ (lines 26-112): gravity -0.04, water check on cell change or age%25==0 sets motionY 0.2, ground factor slipperiness*0.98 (0.588 on stone), vertical x -0.5, landing converts to EntityItem with the same tag. Fall timing: y = 10 - 0.02*n(n+1) gives landing at tick 22, so the scenario checks in the air at 20 ticks and gone by 23. UNTESTED or weak, with reasons: (1) 'each tick the stack's own onEntityItemUpdate runs first; a stack that answers true ends the tick there': no openblocks item was found that answers true, so no scenario can reach it; (2) lifespan and ItemExpireEvent, and 'a stack at size 0 or below removes it': the base lifespan is not checked in the Java, and no scenario expires an item; (3) 'pickup delay is set to 20 by the cannon': that is the cannon's fire-time code, covered by the cannon contract, not by this entity; (4) L5 render: a person looks, no step reads it; (5) the fizz sound and the random sideways motion in water: sound has no harness check, sideways motion is not measured; (6) the vertical x -0.5 on ground: after a collision motionY is 0, so the factor has no visible effect; only the landing itself is tested. Assumptions for the builder to verify: the merge scenario relies on the Java's search at cell changes while the projectile bounces in the water column (search box expands 0.5 horizontally only), and the ground item floats there; the friction scenario uses area [16, 4] (the plot must reach past x 9 so that a missing friction makes the item leave the floor); the landing ctl check expects a reply matching the digit 1 (reply format not verified); the summon nbt uses 'Item:{id,count}' and a components custom_data tag (format not verified against 26.4.1). The cannon's contract check line (cannon.json, level 4 fire attribute) belongs to the other writer and was not touched.

## Resolution

### 2026-12-30T00:55:23Z · @conductor

entity_item_projectile contract scenarios written (planning/mods/openblocks.contract/entity_item_projectile.json): 6 scenarios covering registration (L1), gravity and fall timing (L3), water bounce (L
