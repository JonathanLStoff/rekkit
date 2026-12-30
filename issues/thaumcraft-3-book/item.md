---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-book-model
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-research-12', '@thaumcraft-3-research-18', '@thaumcraft-3-research-19', '@thaumcraft-3-research-20']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Book pages: format and structures

The format of the book's data: an entry's pages in order, each a text key or a kind with recipe keys, the recipe key to recipe id table, the alternatives (markers, warded stone, table), and structures as size, cost and blocks by layer. Write the seven structures. The page screens draw from it. Write the format at the top of book.rs. Done: tests load the structures; every recipe key resolves or is listed as missing. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Covers: research_book
Read first: spec Research texts and pages, Thaumonomicon recipe pages
Java: Config:836-841, Config:854-908, Config:923-961
Files: mods/thaumrust_3/src/research/book.rs, mods/thaumrust_3/content/assets/thaumrust_3/research_book/structures.json

## Comments

### 2026-12-28T03:29:36Z · @domain-builder

[domain-builder] done: The book's data format, the recipe key to recipe id table (all 100 recipe and structure pages of the original resolve), alternatives by the second, and the seven structures.
Files: mods/thaumrust_3/src/research/book.rs, mods/thaumrust_3/content/assets/thaumrust_3/research_book/structures.json
STATUS: done
FILES: research/book.rs, research_book/structures.json
TEST: cargo test (140 unit tests) pass; cargo clippy -D warnings pass; make contract-check OWNER=domain-builder pass. No scenario was played.
WHAT IS TESTED: the structures against the contract's facts (size, vis, every block); where each block is drawn, from GuiResearchRecipe#drawCompoundCraftingPage; '100 vis' and 'Mystical Construct'; all 85 entries and 213 pages of the facts, written in our format, resolve; what does not resolve is listed by book::missing.
NOT TESTED YET: (1) The recipe ids are names only: no recipe file exists, so nothing shows that the files will have these names. (2) the_ports_pages_are_the_originals compares pages.json, names, popups and long text lengths with the facts, but passes without comparing anything while pages.json does not exist.
CHOICES: recipe ids are <folder of the recipe ticket>/<result item>; two recipes with one result get _from_<ingredient>, golems get _<core>. The TABLE key is one recipe whose tag ingredients take turns; MARKERBLOCK, WARDEDSTONE and the C_ keys are lists of recipes.
DEFERRED: nothing of this ticket.
CORE-NEEDS: none.

## Resolution

### 2026-12-28T03:29:36Z · @conductor

The book's data format, the recipe key to recipe id table (all 100 recipe and structure pages of the original resolve), alternatives by the second, and the seven structures.
