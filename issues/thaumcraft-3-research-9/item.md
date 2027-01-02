---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:it-research-items
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-config', '@thaumcraft-3-known-3', '@thaumcraft-3-magic-7', '@thaumcraft-3-research-12', '@thaumcraft-3-research-21', '@thaumcraft-3-research-3', '@thaumcraft-3-research-6', '@thaumcraft-3-research-7', '@thaumcraft-3-research-8', '@thaumcraft-3-tables', '@thaumcraft-3-thaumonomicon', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Research notes, discovery and Thaumonomicon

Tooltips by progress, learning a finished discovery with its siblings, the message, opening the map, the cheat sheet under its config. Research state is the research system's. Forming the table is be2-table-form's. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): call research/notes.rs from the research table, the notes item and the crucible (thaumcraft-3-call-9); use the config values in warded stone, Thaumonomicon and portable hole, then run the 5 L3 config scenarios (thaumcraft-3-use-2). Also left for it by others (detail in issues/<name>/item.md): set custom_model_data colors[0] on research notes and discoveries (thaumcraft-3-set). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: research_notes, discovery, thaumonomicon, scribing_tools
Read first: spec Research items
Java: ItemResearchNotes:28-87, ItemThaumonomicon:30-59
Files: mods/thaumrust_3/hooks/src/glue/items/use_items.rs

## Comments

### 2026-12-28T14:42:01Z · @hook-engineer

[hook-engineer] done: Research notes, Discovery and Thaumonomicon (with the cheat sheet) are written, wired and unit-tested; no scenario was played. agent-gate still fails on the formatting of other tickets' files, and contract-check has one open problem, in a scribing_tools scenario.
Files: mods/thaumrust_3/src/items/research_items.rs, mods/thaumrust_3/src/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/research_items.rs, mods/thaumrust_3/hooks/src/glue/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/use_items.rs, mods/thaumrust_3/hooks/src/glue/research.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/items.md
STATUS: done. HOOKS: ItemPart::use_item on research_notes and discovery -> learns the finished research and each sibling whose requirements are met, uses the item up (kept in creative), sound learn 0.75; or the message when requirements are missing; unfinished, blank or known: nothing. ItemPart::tooltip on both -> name from 20%, percent above a third (notes only). ItemPart::use_item on thaumonomicon -> client: sound page and thaumonomicon_map::open; server: a cheat sheet with allow_cheat_sheet on finishes every research through the new research::complete_all, without popups. ItemPart::item_name and tooltip -> the cheat sheet's epic colour and its line. Hooks::edit_creative_mode_tab_contents -> the cheat sheet after the book when the option is on. The hooks file is items/research_items.rs instead of growing use_items.rs, where only use_one became pub. The item writes tcr and custom_model_data colors[0] (thaumcraft-3-set). read, written, find_or_write and put are the API for the table and the crucible; they have no caller yet, so they compile but only their pure parts (NBT, slot choice, ink) are tested. Choices to know: the cheat sheet's rarity is only its name's colour, the item's rarity component stays uncommon, and that this colour beats the rarity's is not seen in play; in a full pack new notes drop and find_or_write answers None, while the original still experiments on the dropped notes. CHECKS: check-mods passes. Unit tests pass: 693 in the rules crate, 228 in hooks. clippy has only dead-code warnings, 7 of them in my file for the API without callers. agent-gate FAILS at cargo fmt --check, on files not mine; I ran clippy and the tests by hand instead, other steps of the gate after fmt were not run. contract-check VERBOSE=1: 136 problems in the mod, one of them on my four items. NOT PLAYED: none of the 33 scenarios.

## Resolution

### 2026-12-28T14:42:02Z · @conductor

Research notes, Discovery and Thaumonomicon (with the cheat sheet) are written, wired and unit-tested; no scenario was played. agent-gate still fails on the formatting of other tickets' files, and con
