---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:o1-contract-recipes-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Arcane, infusion and crucible recipes: contract A

Write the contracts from the Java and the spec: a scenario for each attribute at its level, with the numbers of the section. The Flying Carpet and the Rod of the Nine Hells are deferred: leave them out. Done: make contract-check has no complaint about the shape of these files. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~110k tokens.
Covers: arcane_crafting, infusion_crafting, crucible_alchemy
Read first: spec Arcane and infusion recipe matching, Crucible recipe matching
Java: ShapedArcaneCraftingRecipes:30-94, ShapelessArcaneCraftingRecipes#matches, ShapelessInfusionCraftingWithNBTRecipes#matches, RecipeCrucible:29-54
Files: planning/mods/thaumrust_3.contract/arcane_crafting.json, planning/mods/thaumrust_3.contract/infusion_crafting.json, planning/mods/thaumrust_3.contract/crucible_alchemy.json

## Comments

### 2026-12-27T23:32:08Z · @test-smith

[test-smith] done: Contract A for arcane_crafting, infusion_crafting and crucible_alchemy: 11 scenarios, 8 of the 10 attributes covered in full, 1 by half, 1 not testable in play. Accepted by the dry run; never played, since no code exists yet.
Files: planning/mods/thaumrust_3.contract/arcane_crafting.json, planning/mods/thaumrust_3.contract/infusion_crafting.json, planning/mods/thaumrust_3.contract/crucible_alchemy.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done. TESTS: 11 scenarios added (arcane 4, infusion 4, crucible 3), none run in the game; cargo test passes (1 existing test, none added). E2E: dry-run pass. The dry run does read these files: an unknown step put in arcane_crafting.json on purpose made it fail and name the step; the file was then restored. contract-check exits 1 with 823 problems for the whole mod; none names these files, but it does not report the uncovered feature attribute below either, so its silence proves little for features. UNTESTED: (1) infusion_crafting 'the NBT kind needs one listed tag on every input': no scenario. ShapelessInfusionCraftingWithNBTRecipes is never constructed in the original, so no recipe in the game can show it. (2) arcane_crafting 'recipe NBT must be on the input, extra NBT is allowed': its scenario covers only the second half although `covers` has to name the whole attribute; no NBT recipe was found in Config. Both need unit tests. COMMAND NEEDED: a way to register or match a recipe that carries NBT, only if these two are to be proven in play. ASSUMPTIONS the builder or conductor should know: aspect names in `aspect set|get` are the lower-case EnumTag constants (crystal, vision, flesh, tool), which the spec does not state; `aspect get` must have the amount as the number the harness saves from its reply; the crucible's output entity keeps its stack under NBT `Item`, as EntitySpecialItem does; block slots are 0-8 grid, 9 output, 10 wand, and menu slots 300 output, 301 wand, 302-310 grid, the order of both Container classes. The altar screen photos use the `gauge` form of expect_photo with fill 1 on transparent, pulsing icons: its tolerance there is unverified, check it at the first run. The altar scenarios use a 27 wide patch so that jars of neighbouring patches stay outside the 12 block search. e2e-gen added two draft entries with wrong targets; corrected to water bucket on crucible and adept wand on arcane stone block. The three stage 5 drafts (research_table, hungry_chest, infusion_altar) come from other tickets and still carry their mark. contract_b was not opened.

### 2026-12-27T23:32:08Z · @conductor

Report filed, status not changed to done: For more information, try '--help'.. Redo this work when the issue is ready (make fleet-ready).
