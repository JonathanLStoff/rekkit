---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-knives-a
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (A): knives

Write balkons_weaponmod.contract/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. The file has the item's fields (sprite, stack, durability, use, held) from the Java already: keep them and add the scenarios. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Cobweb: string drops, and faster than another block. The flying knife is in knife.json of the entities part. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~90k tokens.
Covers: wooden_knife, stone_knife, iron_knife, diamond_knife, golden_knife, knives
Read first: spec Melee: hits, wear and blocking, Melee: mining, Throwing spears, knives and javelins
Files: planning/mods/balkons_weaponmod.contract/wooden_knife.json, planning/mods/balkons_weaponmod.contract/stone_knife.json, planning/mods/balkons_weaponmod.contract/iron_knife.json, planning/mods/balkons_weaponmod.contract/diamond_knife.json, planning/mods/balkons_weaponmod.contract/golden_knife.json, planning/mods/balkons_weaponmod.contract/knives.json

## Comments

### 2026-12-30T02:47:47Z · @test-smith

[test-smith] done: Side A contracts for the five knives (10 scenarios each) and the knives feature (3). Every outline attribute is covered. Written from the Java; nothing has been played in the game.
Files: planning/mods/balkons_weaponmod.contract/wooden_knife.json, planning/mods/balkons_weaponmod.contract/stone_knife.json, planning/mods/balkons_weaponmod.contract/iron_knife.json, planning/mods/balkons_weaponmod.contract/diamond_knife.json, planning/mods/balkons_weaponmod.contract/golden_knife.json, planning/mods/balkons_weaponmod.contract/knives.json
Durability is uses x 0.5 cut: 29/65/125/780/16; damage 3/5/7/9/3; push 0.2, gold 0.4, up 0.4; 1 wear a hit, 2 a mined block; 1.5 on every block, 15 on cobweb. The table of vanilla uses, bonuses and enchantability is from memory. Scenarios that take a side: '<material> knife changes neither reach nor swing speed' (Q-O4) and '<material> knife is offered nothing by the enchanting table' (spec's proposal). Wear at maximum minus one is not tested (a person decides). Spec line 471, Weapon knockback: the sprint's 0.25 * k up adds nothing in the end, since the upward push is capped at 0.4 after the 0.4 is added; the spec leaves the cap out. Tolerances in the timed mining scenarios are the side A halberds', unplayed. No build, game, cargo or e2e run: ruled out for this slice.

## Resolution

### 2026-12-30T02:47:47Z · @conductor

Side A contracts for the five knives (10 scenarios each) and the knives feature (3). Every outline attribute is covered. Written from the Java; nothing has been played in the game.
