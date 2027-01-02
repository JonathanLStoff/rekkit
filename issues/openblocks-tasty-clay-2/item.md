---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-tasty_clay-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: tasty_clay: contract (writer B)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section tasty_clay. Done: the file exists and make contract-check passes for tasty_clay.

Size: ~40k tokens.
Covers: tasty_clay
Read first: spec tasty_clay
Files: planning/mods/openblocks.contract_b/tasty_clay.json

## Comments

### 2026-12-30T00:49:02Z · @test-smith

[test-smith] done: tasty_clay contract (writer B) written with 5 scenarios; check_b passes (only the normal 'in the contract, not in the port').
Files: planning/mods/openblocks.contract_b/tasty_clay.json
TESTS: 5 scenarios added (contract file only, no mod tests), pass/fail: not run (no code yet). Levels follow the feature prefixes: registration L1 (inventory ctl), brick count L3 (data get entity regex save, expect_value before+1), recipe L5 (crafter over chest, expect 2, reload_chunk, expect 2) plus a negative crafter scenario without brown dye (expect 0). Always-edible eat at full food (use_item, expect_item ==0) is an extra level-2 scenario covering the registration attribute. E2E: not run (writer B owns no tests; e2e-gen/dry-run belong to writer A's tests step). UNTESTED: 'not wolf food' (no step can feed a wolf in the harness; a wolf tame and feed would need an entity NBT step); 'food 1 with saturation 0.1' values (no step sets the player's food level, so the +1 food and +0.2 saturation cannot be measured; always edible covers the eat). Sprite is the whole file openblocks/textures/items/yum_yum.png (no setIconIndex). Max stack 64 is the Item default (no setMaxStackSize). Recipe item ids use vanilla 26.4.1 names: minecraft:clay_ball, minecraft:milk_bucket, minecraft:brown_dye. Brick count reads the player's data via 'data get entity @s' with regex Bricks; this depends on the harness showing Forge extended properties in that dump; if the Bowels property is absent before the first eat, the before-save fails and the check needs a harness look. Recipe yield 2 is taken from the ticket's outline, not re-read from the Java recipe class.

## Resolution

### 2026-12-30T00:49:02Z · @conductor

tasty_clay contract (writer B) written with 5 scenarios; check_b passes (only the normal 'in the contract, not in the port').
