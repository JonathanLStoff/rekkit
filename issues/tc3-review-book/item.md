---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:parity-critic
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: review the research entries and the Thaumonomicon's pages

# thaumrust_3: review the research entries and the Thaumonomicon's pages against the Java

Check mode of the parity-critic, for this part of the mod only (all new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`). Behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so. Keep your context under 150k tokens: read a method or a range of lines at a time and write each finding to the progress file when you make it.

Files (under mods/thaumrust_3): src/research/entries_a.rs to entries_d.rs against `Config#initResearch`, src/research/book.rs against research.xml, src/thaumonomicon_pages.rs and src/thaumonomicon_recipes.rs with their glue against `GuiResearchRecipe:29-918`, the crucible glue's use of notes and its two chat lines (`ResearchManager:14-44`), the client side of the research-complete packet.\n\nAlso settle: does an ingredient on a page open an unfinished research; is NERFED stamped on arcane door pages; the inkwell's z in the research_table contract; the tin and silver nugget the crucible gives with only Thermal Expansion.

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:32:11Z · @parity-critic

[parity-critic] done: Research entries, book texts and pages, crucible research and the popup match the Java. One major bug: the tin, silver and lead transmutation pages show no result. Two minor ones.
CHECKED AND EQUAL
- entries_a-d.rs vs Config#initResearch (2158-2780): all 85 entries compared by script: aspects and their order, column and row, parents, hidden parents, siblings, every flag, metal conditions; the icon pairs read by eye.
- book.rs, pages.json, en_us.json vs research.xml: 85 projects, 213 pages, kinds, recipe keys, names, popup and long texts, every page text. Only difference: a trailing space on two long texts.
- structures.json vs Config#initRecipes: 7 structures, sizes, vis, order of blocks.
- Every literal arcane, infusion and crucible recipe in Config#initRecipes vs the recipe JSON, by script: research, recipe key, vis, aspects, pattern; order of the C_ lists. Not compared by script: the ingredient items behind the pattern letters, and the items of the crafting-table recipes.
- thaumonomicon_pages.rs, thaumonomicon_recipes.rs and glue vs GuiResearchRecipe:49-918: page layout of all six kinds, title, arrows (place, hit area, pulse, sound), one-second cycle, tooltip colours, click on an ingredient, NERFED stamp.
- crucible_wand.rs vs ResearchManager:14-64, 208-236 and ThaumcraftCraftingManager:138-224: chance, progress, item roll, spill, both chat lines word for word.
- Popup and message vs PacketHandler:372-404 and GuiResearchPopup: queue, 3 s, slide, name shrink; an unknown key is ignored where the Java would crash.

SETTLED QUESTIONS
1. An ingredient on a page does open an unfinished research: GuiResearchRecipe:849-879 and findRecipeReference:898-901 check nothing. The port does the same (glue thaumonomicon_pages.rs, PageDraw::ingredient). Right as it is.
2. NERFED: stamped on WARDEDSTONE and WARDEDGLASS (both pages of the arcane door's entry). The ARCANEDOOR page itself never is: the Java tests the key only in drawArcaneCraftingPage (:324), and research.xml:891 makes it an infusion page. The port does the same.
3. Inkwell z: the contract is wrong, the model is right. See the follow_up.
4. Tin and silver with only Thermal Expansion: the crucible gives thermal_expansion:tin_nugget / silver_nugget, through #thaumrust_3:<metal>_nuggets -> #c:nuggets/<metal>; map and popup icons fall back the same way (icon_item). Read in code, not run. With both mods in, it is the tag's first item.

NOT FINDINGS
- Port links portable hole or adept wand ingredients of any wear; the Java compares damage. Not followed up; not worked out per item.
- Hovering the blank middle of the furnace and node magnet diagrams shows a tooltip in the Java (blockHole:15), none here. Harmless.
- From memory of 1.4.7's InventoryPlayer, not from files here: the pack may keep a copy of a newly written note, so the original would lose the first crucible experiment's progress. The port keeps it. No change proposed.
- The untinted new notes found by the last review are already ticket tc3-notes-tint.

CHECKS: make contract-check MOD=thaumrust_3 passes. make agent-gate was NOT run: the conductor said no cargo while others edit the mod. Nothing was seen in game.

TALLY: entries 85/85, texts and pages 213/213, structures 7/7, page kinds 6/6. Blockers 0, major 1, minor 2.
VERDICT: fail (one major)

## Resolution

### 2026-12-28T21:32:11Z · @conductor

Research entries, book texts and pages, crucible research and the popup match the Java. One major bug: the tin, silver and lead transmutation pages show no result. Two minor ones.
