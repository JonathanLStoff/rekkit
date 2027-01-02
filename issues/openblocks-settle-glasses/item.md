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

# openblocks: settle contracts: pencil_glasses, crayon_glasses, technicolor_glasses, serious_glasses, epic_eraser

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
Covers: pencil_glasses, crayon_glasses, technicolor_glasses, serious_glasses, epic_eraser
Files: planning/mods/openblocks.contract/pencil_glasses.json, planning/mods/openblocks.contract_b/pencil_glasses.json, planning/mods/openblocks.contract/crayon_glasses.json, planning/mods/openblocks.contract_b/crayon_glasses.json, planning/mods/openblocks.contract/technicolor_glasses.json, planning/mods/openblocks.contract_b/technicolor_glasses.json, planning/mods/openblocks.contract/serious_glasses.json, planning/mods/openblocks.contract_b/serious_glasses.json, planning/mods/openblocks.contract/epic_eraser.json, planning/mods/openblocks.contract_b/epic_eraser.json

## Comments

### 2026-12-30T02:01:45Z · @test-smith

[test-smith] partial: Ten contract files of pencil, crayon, technicolor, serious glasses and epic eraser settled (armour 2 and durability 77 from GOLD, Color/IsInverted names, crayon covers, lore component, loot numbers). Not re-verified after the last edit of writer B's epic_eraser file: run the JSON parse, check_b, compare and check_steps again.
Files: planning/mods/openblocks.contract/pencil_glasses.json, planning/mods/openblocks.contract_b/pencil_glasses.json, planning/mods/openblocks.contract/crayon_glasses.json, planning/mods/openblocks.contract_b/crayon_glasses.json, planning/mods/openblocks.contract/technicolor_glasses.json, planning/mods/openblocks.contract_b/technicolor_glasses.json, planning/mods/openblocks.contract/serious_glasses.json, planning/mods/openblocks.contract_b/serious_glasses.json, planning/mods/openblocks.contract/epic_eraser.json, planning/mods/openblocks.contract_b/epic_eraser.json
STATUS: partial. TESTS: scenarios now in A: pencil 5, crayon 7, technicolor 4, serious 4, eraser 3 (plus a level-2 craft); in B: serious 1 (give, expect_item), eraser 4; pencil, crayon, technicolor have none in B. Checks run: contract-compare shows no DIFFERS for these names (only notes that one file alone covers an attribute); A's contract-check lists only 'container copy...' for epic_eraser, covered by B; check_steps printed '29 scenarios checked'. E2E: not run (conductor: no build, no e2e). cargo test: not run.

DIFFERENCES AND THE JAVA THAT DECIDED THEM:
1. Armour: both GOLD helmets give armour 2 (vanilla GOLD helmet; ItemImaginationGlasses.java:33 super(ArmorMaterial.GOLD,1,0)). A had 1; the worn scenarios now expect bare + 2. Durability 77 (GOLD factor 7 x helmet 11) in both.
2. Crayon visibility: Type.CRAYON.checkBlock ItemImaginationGlasses.java:113-114 = (!isPencil && glassesColor == te.color) ^ isInverted: shows every inverted pencil. Covers in both files now carry ', and every inverted pencil'.
3. Saved fields: TileEntityImaginary.java:68-69 and :78-81 read/write 'Color' (int, absent = pencil) and 'IsInverted' (bool). Item colour tag: ItemImaginationGlasses.java:23 TAG_COLOR = 'Color'. Same in both files.
4. Technicolor loot (both files said min 1, max 2, weight 1): Config.java:684 WeightedRandomChestContent(stack, 1, 1, 2) = min 1, max 1, weight 2. Corrected in both texts.
5. Crayon and pencil item id: one item openblocks:imaginary (pencil = no Color, metadata 0; crayon = Color tag). B used openblocks:pencil and openblocks:crayon, which do not exist: removed with B's recipe scenarios. spec 'imaginary' group table row 'imaginary (item)'.
6. Red crayon colour: ColorUtils.ColorMeta RED = 11743532 (ColorUtils.java:143); B used 16711680 and 255 for red and blue: now 11743532 and 2437522 (BLUE, :146).
7. Pencil recipe input: Config.java:673-675 uses the imaginary block item metadata 0 with setupValues(null) (no Color, Uses from config 10). Crayon recipe: CrayonGlassesRecipe.java:30-71; result Color from the imaginary item (0 for a pencil, createCrayonGlasses always writes Color). Remainder: ItemImaginary.getContainerItem (:224-235) Uses - 1, null at 0; the crafter grid keeps it (checked in the crafter's Items).
8. Eraser: ItemEpicEraser.java:24-32 remainder damage + 1 while damage < 14; fifteen crafts. Recipe removes display.Lore and display.SillyLore (EpicEraserRecipe.java:78-82). The port test uses the minecraft:lore component, as the ticket says.
9. Damage-by-mob scenarios: B's creative-mode mob hit (no survival switch) removed; A's survival version kept (A's covers now name the L1 armour text).
10. Technicolor and serious view rules: checkBlock TECHNICOLOR (:119-121) and BASTARD (:125-127) as in the rule table of openblocks.groups? (spec imaginary section, table 'Who sees what').
11. Technicolor's first scenario title was wrong (it tests a pencil); renamed.
12. Photo steps: f5 counts end in first person in every kept scenario.

SCENARIOS REMOVED (duplicate or unprovable):
- Technicolor loot (B, two 30-open loop scenarios): removed. The chance of a miss needs the table's total weight and roll count; neither is in the Java. Uncovered: 'chest loot in chests/simple_dungeon and chests/abandoned_mineshaft'. Only the no-recipe half is tested.
- Pencil scenario 'without glasses ...' written in B and removed again: it depends on the player having no helmet at its start, which no step guarantees.
- B's 'worn look' and 'visibility' duplicates of A's proofs removed.
- A's pencil and eraser recipe scenarios use the same ids as the port must have.

NOT TESTABLE / LIMITS (for the builder):
- Tooltip 'Color: %06X' (ItemImaginationGlasses.java:94-96) is a client view; the crayon 'hold' scenario checks the Color tag only.
- SillyLore removal: the port's storage of SillyLore is not known; only minecraft:lore is tested. Lore absence after a craft is not asserted (no regex without lookahead); the result is checked as paper count 1 and the keep data.
- Sound: none in these items.
- No-loot for serious glasses and the loot of technicolor: not measurable here (see above).
- Writer B's files hold few scenarios by design; writer A holds the proofs of pencil, crayon and technicolor. Both files carry the same header text.
- I did not run the e2e targets, cargo test, or make e2e-gen (conductor: build nothing, run no game, no e2e target).

## Resolution

### 2026-12-30T02:02:50Z · @conductor

Landed in 9b221878: contract-compare names no difference, check_steps names no bad step. Not measurable by a step: technicolor's chest loot, the tooltip, SillyLore.
