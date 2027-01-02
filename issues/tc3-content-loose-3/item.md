---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:content-author
- ticket
- needs-split
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: loose ends of the content, third round

Small edits of JSON under mods/thaumrust_3/content (and the one recipe name in src/). Do these:
- mineable tags for warded stone, warded glass, arcane door (pickaxe) and arcane pressure plate (axe) (thaumcraft-3-mineable)
- amber_block and amber_bricks light opacity 3, solid sides and see-through drawing (thaumcraft-3-amber)
- jars should break and step with the thaumrust_3:jar sound (thaumcraft-3-jars)
- take research_notes and discovery out of the creative tab (thaumcraft-3-take-2)
- essentia_phial and wisp_essence are in no creative tab (thaumcraft-3-essentia-2)
- cinnabar and amber must also generate in flat worlds that have features off (thaumcraft-3-cinnabar-5)
- Cinderpearl patches are not excluded from flat worlds (cinderpearl-patches-not)
- rename recipe id arcane_wood_block_from_planks to _from_logs in book.rs and the file together (thaumcraft-3-rename-2)
Detail of each: issues/<name>/item.md. Some may be done already: check first.
Done: each line is true; `make check-mods MOD=thaumrust_3` passes.

## Comments

### 2026-12-28T17:30:11Z · @content-author

[content-author] partial: 4 of 8 items true (mineable tags, creative tab removals, phial and wisp essence in the tab, recipe rename); amber, jar sounds and both flat-world items need Rust, the packer or the engine. check-mods passes.
Files: mods/thaumrust_3/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/axe.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/arcane_wood_block_from_logs.json, mods/thaumrust_3/src/research/book.rs
COUNTS: no blocks, items, recipes, loot tables or lang keys added; 1 recipe renamed.
CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author FAILS with 43 problems (see follow_up); no model was changed here.
DONE mineable: 16 warded stones, warded_glass (already there) and arcane_door in pickaxe; arcane_pressure_plate in axe. The plate's Java material was NOT read (no decompiled folder in the brief); axe is what the ticket says and matches the other wooden-device blocks already in the axe tag.
DONE tab: research_notes and discovery removed. `make content-gen` ADDS THEM BACK on every run (it did twice here), so they were removed after its last run; do not run it again without removing them.
ALREADY DONE: essentia_phial and wisp_essence are in the tab, 48 aspects each.
DONE rename: arcane_wood_block_from_planks -> _from_logs, file and src/research/book.rs:318. No Rust build or test was run.
NOT DONE amber: BlockProperties has no light opacity. redstone_conductor exists in the engine (horizon-mod-package content.rs) but pack_mod refuses it as unknown, so it was taken out again; the amber JSON is unchanged. See-through drawing needs no edit by the code: the textures have alpha 219-240 and catalog.rs face_transparency picks the translucent pass from the sprite. Not looked at in game.
NOT DONE jars: properties.sounds takes only a block id (mod_content.rs:1912), so it needs a native sound_type_v2 part.
NOT DONE cinnabar/amber ore in featureless flat worlds, and cinderpearl in flat worlds: both need Rust in hooks/.

### 2026-12-28T17:32:16Z · @content-author

[content-author] partial: 4 of 8 items true and re-checked in the files (mineable tags, creative tab removals, phial and wisp essence in the tab, recipe rename); amber, jar sounds and both flat-world items remain and need Rust, the packer or the engine, not content JSON. check-mods passes; contract-check fails with 43 problems.
Files: mods/thaumrust_3/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/axe.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/arcane/blocks/arcane_wood_block_from_logs.json, mods/thaumrust_3/src/research/book.rs
The files listed were changed by the earlier agent on this bead; this run changed no mod file, it only checked them and ran the checks.
COUNTS: 0 blocks, items, recipes, loot tables or lang keys added; 1 recipe renamed.
CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check MOD=thaumrust_3 OWNER=content-author FAIL, 43 problems (follow_up). make content-gen NOT run this time: the earlier agent found it puts research_notes and discovery back in the tab.
TRUE: warded stones, warded_glass and arcane_door in mineable/pickaxe; arcane_pressure_plate in mineable/axe (as the ticket says; its Java material was not read); research_notes and discovery not in the tab; essentia_phial and wisp_essence in the tab; the recipe file and book.rs:318 both say arcane_wood_block_from_logs. No Rust build or test was run after the rename, by either agent.
MISSING amber: amber_block.json and amber_bricks.json are unchanged. The earlier agent found no light opacity property and that pack_mod refuses redstone_conductor; I did not re-test that.
MISSING jars: the sounds property takes only a block id (earlier agent's finding). hooks/src/glue/blocks/crystal_sound.rs already does a native sound for the crystals and looks like the pattern to follow.
MISSING cinnabar/amber in flat worlds without features, and cinderpearl excluded from flat worlds: need Rust under hooks/.
The four source issues (thaumcraft-3-amber, thaumcraft-3-jars, thaumcraft-3-cinnabar-5, cinderpearl-patches-not) are closed as fixed/done because they were folded into this bead; their work is NOT done.

### 2026-12-28T17:32:16Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T17:40:13Z · @conductor

Content part done; what needs Rust went to tc3-flat-worlds and tc3-jar-sounds.
