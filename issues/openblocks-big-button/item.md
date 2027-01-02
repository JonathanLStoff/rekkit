---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:redstone-bigbutton-contract
- mod:openblocks
- role:test-smith
- step:2
- ticket
- needs-split
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Big button: contract from the Java

Write the contract for bigbutton from the Java and the spec section: placement (SURFACE, FOUR_DIRECTIONS, the wall behind must be solid), box sizes raised and pressed, weak and strong power, the hold time from the slot's count, sneak to open the screen, the click sounds and pitches. One scenario per attribute. Do not read the other contract. Done: the file exists and make contract-check is clean for bigbutton.

Size: ~40k tokens.
Covers: bigbutton
Read first: spec bigbutton
Java: BlockBigButton#func_149719_a, BlockBigButton#func_149709_b, BlockBigButton#func_149748_c, TileEntityBigButton#onBlockActivated, TileEntityBigButton#func_145845_h
Files: planning/mods/openblocks.contract/bigbutton.json

## Comments

### 2026-12-30T00:40:26Z · @test-smith

[test-smith] partial: Big button contract written from the Java (6 attributes, 5 scenarios); placement and wall scenarios pass the checker, the two redstone readout scenarios are flagged as placeholders like the target's, and sneak, sounds and strong power are untested.
Files: planning/mods/openblocks.contract/bigbutton.json
STATUS: partial. TESTS: 5 scenarios written (level 1: placement on a solid wall and the negative on iron bars with a positive control; level 3: hold equals the slot's stack count (3 ticks, checked with tick freeze and tick step) with weak power read on a wire at [1,0,0]; level 4: wire powered while pressed; level 5: slot contents kept after reload_chunk). Not run (no code yet). E2E: not run. Contract-check: no failures for the bigbutton placement or wall scenarios; 2 scenarios ('a press holds for the slot's stack count of ticks', 'a pressed button powers the wire beside it') flagged as placeholders because the readout is a vanilla wire. Java facts: shape raised = [1,1,0,15,15,2] for the default XP_YP orientation (wall at orientation north); the pressed box is depth 1 px; canPlaceBlock requires isNeighborBlockSolid at blockDirection.north(); getTickTime = stack count or 1 when empty; weak power 15 on all sides when pressed; strong only to the wall side; sneak opens the screen (GuiBigButton 176x142, one slot at (80,23) from ContainerBigButton). SyncedTileEntity.writeToNBT writes the sync map, so the pressed state does save (the spec is right on that; no inventory key name is checked). UNTESTED: sneak + right-click opens the screen (no sneak step in the harness); click sounds random.click 0.3 at pitch 0.6 on press and 0.5 on release (harness has no audio, a person checks); strong power 15 into the wall block (no mod-owned readout); the empty-slot one-tick hold (one tick is not observable through a step; the count-0 bug fix cannot be reached by insert); the pressed box shape (only the default outline is checked). Assumed texture path openblocks/textures/blocks/bigbutton.png (no asset list confirms it). Not checked: the outline of the wall block's orientation for the 'turned to the wall' part beyond placement.

### 2026-12-30T00:40:27Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T00:42:59Z · @conductor

The contract file is written and read by the conductor or the check. What it leaves open (attributes without a scenario, step spelling) is settled with the other writer's file in this step's settle ticket.
