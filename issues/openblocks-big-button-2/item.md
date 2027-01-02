---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:redstone-bigbutton-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Big button: second contract from the Java

Write the second contract for bigbutton, from the same Java and spec section, independently: the released state after the hold ends, the redstone update on press and release, the screen's one slot. One scenario per attribute. Do not read the other contract. Done: the file exists and make contract-check is clean for bigbutton.

Size: ~40k tokens.
Covers: bigbutton
Read first: spec bigbutton
Java: BlockBigButton#func_149719_a, BlockBigButton#func_149709_b, TileEntityBigButton#func_145845_h, TileEntityBigButton#onSync
Files: planning/mods/openblocks.contract_b/bigbutton.json

## Comments

### 2026-12-30T00:38:15Z · @test-smith

[test-smith] partial: bigbutton contract written in planning/mods/openblocks.contract_b/bigbutton.json: 7 scenarios from BlockBigButton, TileEntityBigButton, ContainerBigButton and GuiBigButton. Strong power on the wall side and the sound clause are untested (no vanilla way to separate strong from weak; no audio). make contract-check's messages name only the other folder's scenarios; none names mine.
Files: planning/mods/openblocks.contract_b/bigbutton.json
STATUS: partial. TESTS: 7 scenarios added, pass/fail: not run (no port code in this ticket). E2E: dry-run not run (contract only). Facts used from the Java: press sets active and tickCounter = getTickTime() (1 when the slot is empty, else the stack count), sound random.click 0.3 at pitch 0.6 on press and 0.5 on release; the tile entity counts down only while tickCounter > 0 and releases at 0; weak power 15 on every side while pressed; strong power 15 only toward orientation.north() (the wall); sneak opens GuiBigButton (176x142) with one slot at (80,23) (addInventoryGrid(80,23,1)); the texture is the block's own icon, assets/openblocks/textures/blocks/bigbutton.png (no icon code in the Java, so the default block icon from the block name). Shape [1,1,0,15,15,2] assumes the default setblock orientation has the wall to the north (the box sits on the north face); a player-placed button is rotated to its wall. The facing is given as horizontal (FOUR_DIRECTIONS) but the wall comes from the clicked face (SURFACE). UNTESTED: (1) strong power 15 only on the wall side: vanilla redstone cannot separate strong from weak (a torch or lamp reacts to both); (2) the click sounds (random.click 0.3 at 0.6 and 0.5): no audio in the harness, a person checks; (3) placement refusal where the wall behind is not solid: setblock bypasses canPlaceBlock and a click needs a solid face, so no scenario; (4) the 0-count slot (a non-null stack of size 0 holds 0 ticks in the Java): the harness cannot make a 0-count stack, so the scenario checks only the empty slot (1 tick); (5) the sneak-click step: the scenario uses an interact step with "sneak": true, which harness.md does not list; the builder must confirm the step or add a key-hold; (6) sync to clients (a photo of the pressed depth) is not written. Assumption: the expect_container count string "4" means exactly 4.

## Resolution

### 2026-12-30T00:42:59Z · @conductor

The contract file is written and read by the conductor or the check. What it leaves open (attributes without a scenario, step spelling) is settled with the other writer's file in this step's settle ticket.
