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
- role:domain-builder
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: loose ends of the research list

Small ends of thaumrust_3's research in the pure Rust crate (mods/thaumrust_3/src/research/, recipes/book.rs, aspects tests). Detail: issues/<name>/item.md.
1. One real research list built from entries_a to entries_d, with a test over all 85 entries (thaumcraft-3-build). 2. Names, popup and long texts come from research.xml (the book pages ticket put them in content assets research_book/pages.json and lang): give each entry its keys or texts, so that ResearchList::name is never empty (fill, fill-2, fill-3, research-22, research-24).
3. book.rs test fails when pages.json is missing (book-3). 4. Find research by recipe output and recipes by research (find). 5. Test that the filled tables auto-unlock exactly the contract's 18 entries (test-17). 6. A unit test loads every item_aspects/*.json with AspectTable::load (unit-27). 7. map_bounds_of_the_whole_table passes (research-23).
Done: each line is true, `cargo test --locked` and clippy in mods/thaumrust_3 pass. Report what was already in place.

## Comments

### 2026-12-28T06:32:02Z · @domain-builder

[domain-builder] done: All seven loose ends are in place: one real research list of 85 entries, texts for every entry, recipe/research look-ups both ways, and the missing tests. Limit: the crucible half of the recipe/research test checks nothing yet, because no crucible recipe files exist.
Files: mods/thaumrust_3/src/research/mod.rs, mods/thaumrust_3/src/research/entry.rs, mods/thaumrust_3/src/research/list.rs, mods/thaumrust_3/src/research/book.rs, mods/thaumrust_3/src/research/entries_d.rs, mods/thaumrust_3/src/recipes/book.rs, mods/thaumrust_3/src/aspects/table.rs
STATUS: done

TEST: cargo test --locked (391 pass, 1 doc example ignored as before), cargo clippy --locked --all-targets -D warnings (clean), make contract-check MOD=thaumrust_3 OWNER=domain-builder (matches), cargo check of the hooks crate (builds; only unused-code warnings). Nothing was run in the game.

PER ITEM
1. New: research::TABLES and research::research_list(found: &[Metal]), plus Metal::ALL. A test compares all 85 keys with the contract. The count of 85 (81 without the metals) was already tested in entries_d.
2. New: Entry::name(), popup_text() and long_text() read the mod's en_us.json by the entry's lang key; ResearchList::name uses them. A test checks every name and popup, and the length of every long text, against the contract. The Entry fields name, long_text, popup_text and the builder texts() are gone: no table filled them. Client code should show the lang key (book::lang_key), not the English text.
3. Changed: the book.rs test now fails when pages.json is missing. The file is there and matches.
4. Already in place: research by recipe output (RecipeBook::research_of, reference_of). New: grid_recipes_for_research and crucible_recipes_for_research. A test over the mod's real recipe files checks that every recipe's research is in the list.
5. New: a test that a first login on the real list unlocks exactly the contract's 18 entries, with and without the metals.
6. Partly in place: objects_mods.rs loaded the three files by name. New: a test in table.rs that loads every .json file in item_aspects.
7. Already in place: map_bounds_of_the_whole_table passed before any change.

DEFERRED: none. The crucible part of the_mods_recipes_and_research_find_each_other passes over zero recipes, as content has no crucible recipe files yet (ticket thaumcraft-3-recipes-3).
CORE-NEEDS: none

## Resolution

### 2026-12-28T06:32:02Z · @conductor

All seven loose ends are in place: one real research list of 85 entries, texts for every entry, recipe/research look-ups both ways, and the missing tests. Limit: the crucible half of the recipe/resear
