---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:content-author
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Recipes: every one of the original's that no file makes yet

Compare the recipes the contracts and the outline give (recipes sections, `make spec-toc MOD=thaumrust_3`) with the files under mods/thaumrust_3/content/data/thaumrust_3/recipe/, and write the missing ones, under the names research/book.rs looks for. Known:
- infusion recipes for the golem cores and the golems made from them (thaumcraft-3-infusion-9)
- no recipe files for the three casting wands yet (thaumcraft-3-no-2)
- no recipe file makes enchanted_fabric, flux_filter or mirrored_glass, and none uses knowledge_fragment (thaumcraft-3-no-3)
- recipes for the arcane keys and magic hand mirror (thaumcraft-3-recipes-9)
- scribing tools recipes and ink sac refill (thaumcraft-3-scribing)
- the Wand of the Apprentice's crafting recipe must give custom_data vis 0 (thaumcraft-3-wand-7)
- confirm a ticket owns the quicksilver, amber and smelting recipes (thaumcraft-3-confirm-10)
- recipe tickets must name their files as research/book.rs does (thaumcraft-3-recipe-2)
- rename recipe id arcane_wood_block_from_planks to say logs (thaumcraft-3-rename)
- check that every recipe of the book is loaded (thaumcraft-3-check-16)
 Detail of each: issues/<name>/item.md. Some may be done already by a later ticket: check first and say so in the report.
Done: every recipe of the original has its file (list any left out and why), the names agree with book.rs, `cargo test --locked` in mods/thaumrust_3 and `make check-mods MOD=thaumrust_3` pass.

## Comments

### 2026-12-28T14:49:08Z · @content-author

[content-author] done: Wrote the 12 missing infusion recipes (5 misc, 7 wands) and renamed 25 golem recipe files to the ids the book looks up; every recipe id in book.rs now has a file.
Files: mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/misc/flux_filter.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/misc/goggles_of_revealing.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/misc/magic_hand_mirror.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/misc/mirrored_glass.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/misc/portable_hole.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands/wand_of_equal_trade.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands/wand_of_excavation.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands/wand_of_fire.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands/wand_of_frost.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands/wand_of_lightning.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands/wand_of_the_adept.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/wands/wand_of_the_thaumaturge.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/advanced_clay_golem.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/advanced_stone_golem.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/clay_golem_basic.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/clay_golem_intelligence.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/clay_golem_perception.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/clay_golem_speed.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/clay_golem_strength.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/stone_golem_basic.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/stone_golem_intelligence.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/stone_golem_perception.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/stone_golem_speed.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/stone_golem_strength.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/straw_golem_basic.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/straw_golem_intelligence.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/straw_golem_perception.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/straw_golem_speed.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/tallow_golem_basic.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/tallow_golem_perception.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/tallow_golem_speed.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/tallow_golem_strength.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/wood_golem_basic.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/wood_golem_intelligence.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/wood_golem_perception.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/wood_golem_speed.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/infusion/golems/wood_golem_strength.json
COUNTS: 0 blocks, 0 items, 12 recipes written, 25 recipe files renamed, 0 loot tables, 0 lang keys.
CHECK: make check-mods pass; cargo test --locked pass (703 + 1 passed, 1 ignored); content-gen wrote 0 files. make contract-check OWNER=content-author still exits 1 with 55 problems, none about recipes: items and blocks with no data JSON (portable_hole, wand_of_equal_trade, wand_of_excavation, 16 warded stones) and block models. Not in this ticket. No recipe was tried in a running game.
RECIPES NOW: 180 files: 39 crafting, 46 arcane, 78 infusion, 11 crucible, 6 smelting (5 of the original plus the copper cluster). These are the spec's counts. All 150 recipe ids research/book.rs names have a file (compared by a throwaway script, not a test).
WRITTEN from Config:1022-1092, 1252-1263, 1584-1681: 5 misc and 7 wands.
RENAMED: infusion/golems/<x>_golem_worker[_core].json to <x>_golem[_core].json, as book.rs has them; the result ids are unchanged. Old names have to be deleted in the commit.
BY ISSUE: infusion-9 cores existed, golems renamed; no-2 apprentice existed, the others written; no-3 fabric and research_notes existed, filter and glass written; recipes-9 keys existed, hand mirror written; scribing (both and refill) existed; wand-7 existed with vis "0", a string, which is how casting_wand.rs reads it; confirm-10 existed; recipe-2 done; rename NOT done (needs book.rs); check-16 checked once by script, no Rust test.
LEFT OUT: iron ingot to nuggets and back (vanilla has them); copper, tin, silver and lead ingot/nugget crafting (vanilla or the mod with the metal); tin, silver and lead cluster smelting (see follow_up); flying carpet and Rod of the Nine Hells (no recipe in the original).

## Resolution

### 2026-12-28T14:49:08Z · @conductor

Wrote the 12 missing infusion recipes (5 misc, 7 wands) and renamed 25 golem recipe files to the ids the book looks up; every recipe id in book.rs now has a file.
