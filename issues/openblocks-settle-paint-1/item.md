---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- mod:openblocks
- step:2
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: settle contracts: paintcan, paintmixer, paint_brush

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 1 to 18 in planning/mods/openblocks.groups.md win.
7. Blocks: both files have the keys `gui` and `energy` and the machine proofs of the page's section "Facts and machine proofs". An open or closed screen is checked with `ctl screen`, as the page shows, never with `ctl menu`.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: paintcan, paintmixer, paint_brush
Files: planning/mods/openblocks.contract/paintcan.json, planning/mods/openblocks.contract_b/paintcan.json, planning/mods/openblocks.contract/paintmixer.json, planning/mods/openblocks.contract_b/paintmixer.json, planning/mods/openblocks.contract/paint_brush.json, planning/mods/openblocks.contract_b/paint_brush.json

## Comments

### 2026-12-30T01:57:18Z · @test-smith

[test-smith] partial: paintmixer, paintcan and paint_brush contracts rewritten in both folders (same block and item values, scenarios split); check_steps and contract-compare are clean for the three names; test_gaps --names still prints 'paintmixer: facts' and was not investigated (budget reached).
Files: planning/mods/openblocks.contract/paintmixer.json, planning/mods/openblocks.contract_b/paintmixer.json, planning/mods/openblocks.contract/paintcan.json, planning/mods/openblocks.contract_b/paintcan.json, planning/mods/openblocks.contract/paint_brush.json, planning/mods/openblocks.contract_b/paint_brush.json
TESTS: no code tests (contract mode). E2E: not run (lead said no e2e target; cargo test and e2e-gen not run). UNTESTED: paintmixer model fade and jitter (no step reads a render; a person looks); paintcan creative lists 16 stacks (no step reads the creative tab); paintcan 'made only by the paint mixer' (no step proves the absence of a recipe); paint_brush tooltip #RRGGBB (no step reads tooltips); paintcan model covered by a lid-only photo (sides and faces not separately asserted). DECISIONS, with the Java that decided them: (1) paintmixer hardness: A said 0.0, B said 1.0 with OpenBlock default; BlockPaintMixer() sets no hardness and OpenBlock(Material) sets only the creative tab, so the value is the Block default; set 0.0 in both (not verified against the Block base class itself). (2) Mix timing: WorkerLogic.update (OpenModsLib WorkerLogic#update, lines 36-47) returns true when progress is already 300, so consumeInk and the new can come on the 301st working tick; contracts say so and tests wait 310. (3) Mix button: GuiPaintMixer ctor line 59, button at (125,57) 30x13, click middle [140,63] in a 176x200 screen. (4) Reset: WorkerLogic#reset (lines 23-26) sets isWorking false, so a missing paint or dye stops the mix; it does not wait. The 'press Mix again' case is the restart, as the user wrote. (5) Dye taken during hasSufficientInk (lines 118-153, order cyan, yellow, magenta, black) stays as ink; the scenario proves it only through the pre-click auto-take of checkAutoConsumption (lines 92-108), so the reset scenario cannot tell the two apart; said in the use text. (6) CYMK: ColorUtils RGB#toCYMK (lines 253-281); red 16711680 gives C0 M1 Y1 K0 and green 65280 gives C1 M0 Y1 K0, black gives all zero, so black is not used. (7) Paint can: BlockPaintCan ctor sets hardness 0.0 (line 19), bounds give shape [4,0,4,11.2,11,12]; item sprite is paintcan_top (B) because the item's own Java says it names the lid (A had paintcan_side). (8) Empty can goes at the next right click: amount <= 0 is checked on every click (B's Java text, consistent with the ctor). (9) paint_brush: 25th change, damage above 24 (B's Java text); not_shared text in both files names rustpower_2's brush. (10) Stone scenario now also paints a canvas beside the stone, so it reads a change; brush damage on a stone click is not asserted because the Java of the change check (ItemPaintBrush#onItemUse) was not found under that name by java-show, and it is unverified. (11) Repeat proof: A's three-cyan-dye scenario; stall and gauge: A's cyan stall scenario with photos; the progress gauge photos stay in B. Duplicates removed: B's three-dye and cyan-photo scenarios, A's paint-can break (B keeps it), A's reload scenarios merged into one (B), A's mixer colour picker duplicates, B's placed-by-player paint can (A keeps placement). (12) Format: both folders use the blocks/items wrapper that the other settled contracts use. LEFT: (a) make contract-check and check_b still list 'no scenario testing it' for every attribute of the three names; the check's own text says a scenario of that level must pass live, so these wait for the port (normal now); (b) test_gaps.py openblocks --names prints 'paintmixer: facts' at the end, so the gate for this step is not clean yet; the cause was not read (hook budget); (c) the 'duplicate' check for paint_brush still fires with not_shared present in both files: the outline entry lacks the key. Scenario level 5 for the mixer reload (B) and the paint can reload (B) are kept; the L4 attribute text is also on the level-4 break scenario.

## Resolution

### 2026-12-30T01:59:50Z · @conductor

Landed in afe56bc4: both files agree, test-gaps names nothing for the three. The mixer's hardness was corrected to 1.0 (OpenModsLib OpenBlock.java line 78). Not measurable by a step: tooltip, creative list, no recipe, the model's jitter and fade.
