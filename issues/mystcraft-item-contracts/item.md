---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:items-contract-a
- mod:mystcraft
- role:test-smith
- step:2
- ticket
- needs-split
---

# mystcraft: Item contracts: age book, linkbook, notebook, page, writing desk, vial

Write the contract files for the six items: shape-free items with sprite, max_stack, durability and the use each attribute names, from the Java only (items.features.json has the attributes). Done: contract files valid for every item listed; scenarios for each attribute at its level. Notebook grid: 4 rows by 9 columns visible (36 slots).

Size: ~90k tokens.
Covers: agebook, linkbook, notebook, page, writing_desk_item, vial
Read first: spec 4. Tools, armor, items, 6. Complete registry
Java: ItemAgebook#initialize, ItemLinkbook#initialize, ItemNotebook#initialize, ItemPage#remapItemstack, ItemWritingDesk#a
Files: planning/mods/mystcraft.contract/agebook.json, planning/mods/mystcraft.contract/linkbook.json, planning/mods/mystcraft.contract/notebook.json, planning/mods/mystcraft.contract/page.json, planning/mods/mystcraft.contract/writing_desk_item.json, planning/mods/mystcraft.contract/vial.json

## Comments

### 2026-12-31T10:44:16Z · @test-smith

[test-smith] partial: Contract files for agebook, linkbook, notebook, page, writing_desk_item and vial written; vial has no scenarios.
Files: planning/mods/mystcraft.contract/agebook.json, planning/mods/mystcraft.contract/linkbook.json, planning/mods/mystcraft.contract/notebook.json, planning/mods/mystcraft.contract/page.json, planning/mods/mystcraft.contract/writing_desk_item.json, planning/mods/mystcraft.contract/vial.json
Not run: contract-check, not verified against the harness. Vial render attribute open: vial art missing (mystcraft-assets-2). Page symbol custom-data key (mystcraft_symbol) is a guess, not in the design. Notebook gui size omitted. No tests written.

### 2026-12-31T10:44:16Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
