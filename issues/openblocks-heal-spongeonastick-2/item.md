---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:simple-heal-spongeonastick-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: heal / spongeonastick: contract (writer B)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots (none here), sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name.

Size: ~70k tokens.
Covers: heal, spongeonastick
Read first: spec heal, spongeonastick
Files: planning/mods/openblocks.contract_b/heal.json, planning/mods/openblocks.contract_b/spongeonastick.json

## Comments

### 2026-12-30T00:55:20Z · @test-smith

[test-smith] done: heal and spongeonastick contracts (writer B) written; check_b.py reports only the expected 'missing -> content-author' for each (no code yet).
Files: planning/mods/openblocks.contract_b/heal.json, planning/mods/openblocks.contract_b/spongeonastick.json
heal: full cube, facing none, all faces openblocks/textures/blocks/heal.png, gui null, energy null; 4 scenarios: placement by use (L1), box + regen test with 100 ticks (survival: +5 HP exactly, outside the box +0, uses tp x=1.5 as the outside cell), creative player gets +0 (L3), and a weak negative for 'no recipe' (crafter of nine stones yields no heal; no step lists recipes, so absence cannot be proven). UNTESTED: saturation part of the regen attribute (no step reads food; the regen half is tested); leaves replacement and flammability (no step sets leaves or reads flammability). spongeonastick: item max_stack 1, durability 256, sprite openblocks/textures/items/spongeonastick.png; 8 scenarios: give (L1), durability regex on ctl inventory (L1), one soak in the air costs durability (L2, needed by the checker for a usable item), three water cells cost 3 damage with the one at distance 4 kept (L3), use count 2 destroys the stick (settings sponge.spongeStickUseCount, L3), use on a block with radius 3 (L3), lava destroys the stick and sets Fire 101-120 ticks (L3), shaped recipe via crafter (L4). UNTESTED: 'creative tab' (no step reads tabs); the stick's stack size beyond expect_item ==1. Regex guesses to confirm when the harness runs: ctl inventory reply format for max_damage and damage; data get entity @s Fire on a player. The item's soak uses the clicked block for use on a block and the player's block (truncated) for use_item, as the Java does.

## Resolution

### 2026-12-30T00:55:20Z · @conductor

heal and spongeonastick contracts (writer B) written; check_b.py reports only the expected 'missing -> content-author' for each (no code yet).
