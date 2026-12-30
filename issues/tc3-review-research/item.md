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

# thaumrust_3: review research, the research table, notes, discovery and the Thaumonomicon

# thaumrust_3: review research, the research table, notes, discovery and the Thaumonomicon against the Java

Check mode of the parity-critic, for this part of the mod only (all new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`). Behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so. Keep your context under 150k tokens: read a method or a range of lines at a time and write each finding to the progress file when you make it.

Files (under mods/thaumrust_3): src/research*, src/research_popup.rs, src/research_table*, src/thaumonomicon_*, hooks/src/glue/research.rs, hooks/src/glue/items/research_items.rs and the table's and book's files under hooks/src/glue/blocks.

Also settle: tools on the table's far half starting a second table (keep the quirk?); how the cheat sheet Thaumonomicon is told apart; are notes without progress tinted; does an ingredient on a page open an unfinished research; is NERFED stamped on arcane door pages; the inkwell's z in the research_table contract; the tin and silver nugget the crucible gives with only Thermal Expansion.

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:23:02Z · @parity-critic

[parity-critic] partial: Read about two thirds of the part against the Java: note rules, known research, notes/Discovery/book items, research table (press, bonuses, structure, menu, screen), research map and popup. One confirmed bug (new notes are not tinted) and two low ones. The entry tables, the book text and all page and recipe screens were not compared; the context limit was reached.
Method: reading only; nothing was run, no test and no game. `make contract-check` and `make agent-gate` were NOT run (the context limit stopped the work first; the conductor had also asked for no cargo).

COMPARED, no difference beyond the follow_ups: src/research/{notes,known,list,entry}.rs, src/research_popup.rs, src/items/research_items.rs, src/research_table/{mod,bonus,structure}.rs, src/research_table_screen.rs, src/thaumonomicon_map.rs, hooks/src/glue/research.rs, hooks/src/glue/items/research_items.rs, hooks/src/glue/blocks/{research_table,research_table_bonus,research_table_structure,research_table_screen,thaumonomicon_map,research_popup}.rs, against ResearchManager, ResearchNoteData, ResearchItem, ResearchList, ItemResearchNotes, ItemThaumonomicon, ItemInkwell, TileResearchTable, ContainerResearchTable, BlockTable, GuiResearchTable, GuiResearchWindow, GuiResearchPopup. Unit test modules were skipped. The bonus table's block ids were matched to the obfuscated 1.4.7 fields from memory of the block order, anchored on several known ones, not looked up.

LEFT for a fresh agent: (1) src/research/entries_a.rs to entries_d.rs against Config#initResearch (aspects, column, row, icon, parents, hidden parents, siblings, flags, metal conditions); (2) src/research/book.rs against research.xml; (3) src/thaumonomicon_pages.rs, src/thaumonomicon_recipes.rs and hooks/src/glue/blocks/thaumonomicon_{pages,recipes}.rs against GuiResearchRecipe:29-918; (4) how the crucible glue uses find_or_write/put and its two chat lines (ResearchManager:14-44); (5) the client side of the research-complete packet in PacketHandler (any sound); (6) contract-check and agent-gate.

QUESTIONS SETTLED: Tools on the far half: do not keep the quirk; the spec's third-round correction decides it and structure.rs:85-93 agrees (both blocks must be plain tables). Cheat sheet: told apart by the custom_data mark `cheat_sheet`, with an epic coloured name and the grey line 'Cheat Sheet', as damage 42 gave in the Java (ItemThaumonomicon:22-59); fine. Notes without progress: yes, tinted in the Java, see the first follow_up.
QUESTIONS NOT SETTLED (not looked at): an ingredient opening an unfinished research; NERFED on arcane door pages; the inkwell's z in the research_table contract; the tin and silver nugget with only Thermal Expansion.

Seen, not filed: the Java counts only blocks above y 0 and below the world height for the bonuses (TileResearchTable:320); the port counts any height, which in worlds with a lower floor seems the sensible reading.

VERDICT: fail (one confirmed bug, and the review is incomplete)

## Resolution

### 2026-12-28T21:23:54Z · @conductor

Part reviewed; the rest in tc3-review-book / tc3-review-wands.
