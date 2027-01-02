---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-smelting-bonus
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-food-3', '@thaumcraft-3-messages', '@thaumcraft-3-messages-2', '@thaumcraft-3-native-3', '@thaumcraft-3-research-20', '@thaumcraft-3-tin-3', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Smelting bonus and other mods' metals

The bonus of a smelted result as data, its look-up for the infernal furnace, the dusts that give none as a tag, the smelting of copper, tin, silver and lead clusters into two ingots with 1 xp (the last three only when a mod owns the ingot), and one function that says whether a metal is there, for the transmutation research and crucible recipes. Tin (Config:2894-2912), silver (2922-2940) and lead (3035-3055) are as copper in the Java, line for line but for the aspects, which o2-aspects-mods owns: every ingot of the metal gets the bonus, only the first one found is what the cluster smelts into. The dusts of all four give no bonus. Done: both smelting_bonus scenarios pass. Cluster smelting: only the copper, tin, silver and lead clusters are this ticket's; iron and gold are it-recipes-crafting's. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): native copper, tin, silver and lead clusters lack their aspects when the metal exists (thaumcraft-3-native-4). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: smelting_bonus
Read first: spec Smelting bonus and other mods' metals, 6. Recipes
Java: ThaumcraftApi:49-63, Config:614-629, Config:2866-2889
Files: mods/thaumrust_3/src/recipes/bonus.rs, mods/thaumrust_3/hooks/src/glue/smelting_bonus.rs, mods/thaumrust_3/content/data/thaumrust_3/smelting_bonus, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals, mods/thaumrust_3/content/data/thaumrust_3/tags/item/no_smelting_bonus.json

## Comments

### 2026-12-28T06:22:46Z · @hook-engineer

[hook-engineer] done: Smelting bonuses as data with their look-up and roll, the no-bonus tag for the six dusts, copper/tin/silver/lead cluster smelting, metal_found, the clusters' aspects and creative tab hiding. Unit tests, clippy, check-mods and the gate pass; nothing was played in the game.
Files: mods/thaumrust_3/src/recipes/bonus.rs, mods/thaumrust_3/hooks/src/glue/smelting_bonus.rs, mods/thaumrust_3/hooks/src/glue/aspect_table.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/data/thaumrust_3/smelting_bonus/bonuses.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_copper_cluster.json, mods/thaumrust_3/content/data/thaumrust_3/tags/item/no_smelting_bonus.json, planning/mods/thaumrust_3.engine/world.md
STATUS: done
HOOKS: add_server_reload_listeners -> glue::smelting_bonus::add_listeners -> loads smelting_bonus/*.json and the ingot tag files. data_pack_files -> glue::smelting_bonus::data_pack_files -> pushes the smelting recipes of the tin, silver and lead clusters (2 of the first existing ingot, 1 xp, 200 ticks); copper's is a JSON file. edit_creative_mode_tab_contents -> glue::smelting_bonus::creative_tab -> removes the tin, silver and lead clusters from our tab and the search while the metal is missing.
FOR OTHERS: glue::smelting_bonus::metal_found(h, Metal) and roll(S, level, input, result, bellows) -> Option<ItemStack>; call roll once for each result item thrown out. Neither has an outside caller yet, so they (and others' unused functions) give dead_code warnings.
DECISIONS: one line outside the listed files, in aspect_table.rs aspects_of: a found metal's cluster has metal 12, rock 2 and life/crystal/exchange/void 4 (thaumcraft-3-native-4). Copper always counts as found, and the aspects contract already expects the larger numbers for it. We have no tin, silver or lead nugget of our own, so their bonus is the first item of thaumrust_3:<metal>_nuggets; a metal with an ingot but no nugget anywhere (inrustrialcraft_2 alone has tin) gives no bonus.
NOT VERIFIED IN GAME: that reload listeners' applies run before data_pack_files on the first world open (taken from the hook's documentation), that the pushed recipes' conditions are judged as for files, and that the creative list is rebuilt when tags change.
LIMIT: a reload listener sees only the winning pack's file of a tag, so with two mods owning a metal the cluster smelts into the first ingot of the winning file, which may not be the first of the merged tag. The bonus works for every ingot.
GAPS: see the horizon follow_up.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; 11 new unit tests pass; the 11 scenarios were not run.

## Resolution

### 2026-12-28T06:22:46Z · @conductor

Smelting bonuses as data with their look-up and roll, the no-bonus tag for the six dusts, copper/tin/silver/lead cluster smelting, metal_found, the clusters' aspects and creative tab hiding. Unit test
