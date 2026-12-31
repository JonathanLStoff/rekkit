---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
blocked_by: ['@tc3-goo-sparkles', '@tc3-golem-faces', '@tc3-mob-harm', '@tc3-altar-charge', '@tc3-aspect-points', '@tc3-tower-desert', '@tc3-blocks-points', '@tc3-shards', '@tc3-bore-dust', '@tc3-last-points', '@tc3-core-lines']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: book pages with a tag as the result, item tooltips of the book

# thaumrust_3: book pages with a tag as the result, item tooltips of the book

1. **Tin, silver and lead transmutation pages show no result.** Their recipes' results are tags (`#thaumrust_3:tin_nuggets`); `recipe_stack` (`hooks/src/glue/blocks/thaumonomicon_pages.rs:371`, called from `crucible_page:321`) reads them as item ids and gets nothing. Resolve the tag to its first item as `result()` in `hooks/src/glue/crucible_wand.rs:49` does, with one shared function, so the page draws the 3 nuggets and their tooltip (`GuiResearchRecipe#drawCruciblePage:768-838`). Check the other page kinds, the map and the popup for the same mistake.
2. **Item tooltips** (`item_tip`, line 254) always pass `false` for advanced tooltips; pass the player's setting (F3+H) as the original does.

Acceptance: a unit test that every page of the book has a result that is not empty (also tin, silver and lead, when some mod has the nugget); `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src/glue

## Comments

### 2026-12-28T23:28:57Z · @hook-engineer

[hook-engineer] done: Book pages resolve a #tag result to its first item (tin, silver and lead transmutation show 3 nuggets), and the book's item tooltips follow the player's F3+H setting.
Files: mods/thaumrust_3/hooks/src/glue/named_item.rs, mods/thaumrust_3/hooks/src/glue/mod.rs, mods/thaumrust_3/hooks/src/glue/crucible_wand.rs, mods/thaumrust_3/hooks/src/glue/smelting_bonus.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_pages.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_map.rs
HOOKS: no new hook. ClientHost::gui_options().advanced_item_tooltips -> PageDraw::item_tip -> advanced lines; Host::tags -> named_item -> result of crucible, arcane and infusion pages. The new glue/named_item.rs replaces the copies of the look-up in crucible_wand, smelting_bonus and thaumonomicon_map.
OTHER PAGES: arcane and infusion pages use the same recipe_stack, so they are covered; crafting pages use the engine's own results; ingredients already resolved tags. The map and the popup (both icon_item) already fell back to the metal's tags: no bug there.
TESTS: every_page_of_the_book_has_a_result goes over every recipe id of every page, with a stand-in game where another mod has each metal's nugget (mod items checked against our horizon/ files, minecraft: ids assumed to exist); a_metal_no_mod_has_is_no_item.
NOT CHECKED: the pages were not looked at in the running game. The Java was not read: java-show DIR=thaumrust_3 found no such folder, so the behaviour follows the ticket's description of it.
GAPS: none.
CHECK: cargo test --locked (hooks) 579 passed; make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.

## Resolution

### 2026-12-28T23:28:57Z · @conductor

Book pages resolve a #tag result to its first item (tin, silver and lead transmutation show 3 nuggets), and the book's item tooltips follow the player's F3+H setting.
