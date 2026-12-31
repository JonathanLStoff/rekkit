---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:gadgets-tasty_clay-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: tasty_clay: contract (writer A)

Write the contract from the Java: shape, facing, texture, stack size, durability, the creative tab, the recipe, the scenarios per attribute of planning/mods/openblocks.features.json for this item and the spec section tasty_clay. Done: the file exists and make contract-check passes for tasty_clay.

Size: ~40k tokens.
Covers: tasty_clay
Read first: spec tasty_clay
Files: planning/mods/openblocks.contract/tasty_clay.json

## Comments

### 2026-12-30T00:53:16Z · @test-smith

[test-smith] done: Contract file for tasty_clay written (sprite yum_yum.png, max stack 64, no durability); make contract-check names only the expected 'missing in the port' line for it; four scenarios cover every attribute part that a step can test.
Files: planning/mods/openblocks.contract/tasty_clay.json
TESTS (contract scenarios): 4. L1 registered and always edible (hold, eat at full hunger, item used up); L2 right-click eats it (covers empty, the level-2 item-use scenario the check requires); L3 each eaten clay adds one brick: two eaten, then kill @s, then two item entities expected within 6 blocks (the brick drop on death of LivingDropsEvent, min(brickCount,16)); L5 recipe shapeless clay_ball + milk_bucket + brown dye, placed in scattered slots, yields 2 into a chest, still 2 after reload_chunk. E2E: not run (writer mode, no code of the mod). Cargo tests: not run (no tests/ owned in writer mode). Brown dye is written as minecraft:cocoa_beans (1.7 dye meta 3 is cocoa beans in vanilla); the port's recipe may use c:dyes/brown. Sprite: yum_yum.png is the only texture of the item in the jar (assets/openblocks/textures/items/yum_yum.png). UNTESTED parts: 'food 1 with saturation 0.1': the numbers need hunger below 20, and no step sets food or reads saturation; only the always-edible part is measured. 'not wolf food': no step feeds a wolf and reads its reaction, so not tested. The brick count itself is not readable by a step; the death drop is the observable, and it relies on kill @s firing the drop event for a player and on the drops landing within radius 6 of the scenario, both unverified until the harness runs. Writer B folder was not opened or searched.

## Resolution

### 2026-12-30T00:53:16Z · @conductor

Contract file for tasty_clay written (sprite yum_yum.png, max stack 64, no durability); make contract-check names only the expected 'missing in the port' line for it; four scenarios cover every attrib
