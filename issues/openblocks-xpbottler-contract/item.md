---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:machines-xpbottler-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: xpbottler: contract (writer A)

Write the contract for xpbottler from its Java: shape and collision box, facing or rotation, face sprites, GUI slots and their restrictions, tank capacity, sides, stack size, and a scenario per attribute of planning/mods/openblocks.parts/machines.features.json for xpbottler. Done: the file exists and make contract-check passes for xpbottler.

Size: ~60k tokens.
Covers: xpbottler
Read first: spec xpbottler
Java: BlockXPBottler, TileEntityXPBottler
Files: planning/mods/openblocks.contract/xpbottler.json

## Comments

### 2026-12-30T01:29:40Z · @test-smith

[test-smith] done: xpbottler contract written (shape, four-direction facing, five faces, GUI slots, two gauges, three tabs, 11 scenarios incl. repeat, stall, gauge proofs); make contract-check shows only 'in the contract, not in the port'; test_gaps clear for xpbottler.
Files: planning/mods/openblocks.contract/xpbottler.json
STATUS: done. TESTS: 11 scenarios written, not run (no code, no game). E2E: not run (contract-check only). UNTESTED / caveats: (1) Sound openblocks:bottler.signal (0.5, 0.8) is named in the scenario text only; no step can hear it. (2) Fluid source block id 'openblocks:xpjuice' is assumed from the fluid lang key fluid.OpenBlocks.xpjuice and the jar texture xpjuicestill.png; the block id must be confirmed by the builder. (3) Flags and sides default off/empty (SyncableFlags.create = 0, SyncableSides = EnumSet.noneOf), and the side selector is a 3D trackball cube (GuiComponentSideSelector), so no fixed click sets a side. The scenarios therefore use a top-level 'setup' key {flags, sides} that the harness must realise; that is a harness need, not checked by contract-check. (4) Tab coordinates for the GUI clicks (183,39) and (189,117) are derived from GuiComponentTabWrapper/GuiComponentTab (tab x = 176-5, y = 4 + 23 per folded tab, checkbox at tab-local (10,82)); not verified in game. (5) The progress and stall timings assume tank fill 16 ticks then 40 ticks of work; the 25-tick reads leave a margin of one tick. (6) Persistence: the chunk reload scenario checks progress, the 2 slots and the tank path only; flags and sides persistence has no direct read step. (7) Recipe: only the positive shaped craft; no negative shapeless check. (8) Tank capacity 160 mB taken from the brief (xp 8 x Config.xpToLiquidRatio); the Config default was not read. (9) Progress bar background frame is components.png (0,38) 29x12; the fill is (0,50) per GuiComponentProgress. (10) Restricted slots: input refuses stone is tested through insert; if insert bypasses slot rules the scenario fails correctly. (11) Lang: title 'XP Bottler', tab labels from en_US.lang (Auto extract, Auto eject, Auto drink). No obfuscated name was needed beyond the GuiComponent library classes (not in planning/mods/openblocks.names.md; looked up by class name).

## Resolution

### 2026-12-30T01:29:41Z · @conductor

xpbottler contract written (shape, four-direction facing, five faces, GUI slots, two gauges, three tabs, 11 scenarios incl. repeat, stall, gauge proofs); make contract-check shows only 'in the contrac
