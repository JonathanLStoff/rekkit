---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:machines-xpbottler-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: xpbottler: contract (writer B)

Write the contract for xpbottler from its Java: shape and collision box, facing or rotation, face sprites, GUI slots and their restrictions, tank capacity, sides, stack size, and a scenario per attribute of planning/mods/openblocks.parts/machines.features.json for xpbottler. Done: the file exists and make contract-check passes for xpbottler.

Size: ~60k tokens.
Covers: xpbottler
Read first: spec xpbottler
Java: BlockXPBottler, TileEntityXPBottler
Files: planning/mods/openblocks.contract_b/xpbottler.json

## Comments

### 2026-12-30T01:29:38Z · @test-smith

[test-smith] done: xpbottler contract (writer B) written from the Java: full cube, four-direction facing, five face textures, 2 restricted slots at (48,30) and (110,30), progress gauge (72,33) and tank gauge (140,18), 4 scenarios (placement, input/output validity, recipe, reload). check_b passes except 4 attributes no step can measure yet.
Files: planning/mods/openblocks.contract_b/xpbottler.json
TESTS: no Rust tests (contract only). E2E: not run (build nothing, per brief). UNTESTED (check_b reports them as blockers): (1) 'three side sets and three auto flags (input, output, XP) with GUI tabs' and (2) 'fills its 160 mB xpJuice tank from neighbours on the XP faces' and (3) '40-tick bottling ... sound openblocks:bottler.signal': the side sets and auto flags start empty and false (SyncableSides EnumSet.noneOf; no flag set in the constructor), and no step can set them (GUI tab toggles and side selectors are not slots; click_slot covers only container slots). Without them the tank is never filled, so bottling and its repeat/stall/gauge proofs cannot run either. Needs a harness step that sets a side set or an auto flag through the GUI, or a way to fill the tank. Sound is not testable (named in the java text). (4) 'progress bar at (72, 33) and tank bar at (140, 18)': the gauges are in the contract (progress from the OpenMods components sheet at [0,50], 29x12, grow right, 40 ticks; tank 17x37, grow up, 160 mB, border colour 0xC6C6C6, fluid icon drawn by tessellator so from is null); a photo gauge needs a fill (same blocker as above). Output-stack limit (XP bottle 64 default, not set in the Java) is not testable by a player: the output slot refuses every player insert (isItemValidForSlot returns false for slot 1), so only the machine fills it. Assumptions to confirm at build time: 'give' fills hotbar slots 0, 1, 2 in that order (scenario 2 clicks 0, 1, 2 with shift). The interact step uses keep:true so the given items stay. Save names: the Java writes only the inventory (writeToNBT); progress, tank, side sets and flags are not in this class's save, so the reload scenario covers the inventory only. No outline mistake found; no follow_ups. Java used: BlockXPBottler func_149651_a and ctor, TileEntityXPBottler update, save/load, createSyncedFields, ctor, inventory callback, flag and side helpers, ContainerXPBottler ctor, GuiXPBottler addCustomizations/createTab/createLabel, OpenMods GuiComponentProgress/GuiComponentTankLevel render, OpenMods OpenBlock.func_149691_a (textures rotate with the metadata's orientation). No obfuscated name needed a lookup in openblocks.names.md (none was guessed).

## Resolution

### 2026-12-30T01:29:38Z · @conductor

xpbottler contract (writer B) written from the Java: full cube, four-direction facing, five face textures, 2 restricted slots at (48,30) and (110,30), progress gauge (72,33) and tank gauge (140,18), 4
