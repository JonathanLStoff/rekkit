---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-flails-a
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (A): flails

Write balkons_weaponmod.contract/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. The file has the item's fields (sprite, stack, durability, use, held) from the Java already: keep them and add the scenarios. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. 1 durability a throw, none a hit; one balkons_weaponmod:flail entity out; the second throw still leaves one. The ball's damage and tether are in flail.json of the entities part. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~90k tokens.
Covers: wooden_flail, stone_flail, iron_flail, diamond_flail, golden_flail, flails
Read first: spec Flail item, Melee: hits, wear and blocking
Files: planning/mods/balkons_weaponmod.contract/wooden_flail.json, planning/mods/balkons_weaponmod.contract/stone_flail.json, planning/mods/balkons_weaponmod.contract/iron_flail.json, planning/mods/balkons_weaponmod.contract/diamond_flail.json, planning/mods/balkons_weaponmod.contract/golden_flail.json, planning/mods/balkons_weaponmod.contract/flails.json

## Comments

### 2026-12-30T03:10:32Z · @test-smith

[test-smith] done: Contracts (A) for the five flails (9 scenarios each) and the flails feature (2). contract-check 105 -> 90 problems; what is left for the flails is only that the port lacks the items. Harness dry run generates.
Files: planning/mods/balkons_weaponmod.contract/wooden_flail.json, planning/mods/balkons_weaponmod.contract/stone_flail.json, planning/mods/balkons_weaponmod.contract/iron_flail.json, planning/mods/balkons_weaponmod.contract/diamond_flail.json, planning/mods/balkons_weaponmod.contract/golden_flail.json, planning/mods/balkons_weaponmod.contract/flails.json
Spec owed: 'Flail item' says 'with no push' and 'Melee: hits, wear and blocking' says the mod's push comes only when the row's strength is not 0. The Java adds gold's 0.2 to the row before that test, so the golden flail has the mod's push of 0.2 (and 0.4 up); the other four leave the usual push, not none. Not covered: that the flail setting off also removes the recipes; the sprite in the hand (person's check). The icon scenario needs a drawn run and is unproved until one.

## Resolution

### 2026-12-30T03:10:32Z · @conductor

Contracts (A) for the five flails (9 scenarios each) and the flails feature (2). contract-check 105 -> 90 problems; what is left for the flails is only that the port lacks the items. Harness dry run g
