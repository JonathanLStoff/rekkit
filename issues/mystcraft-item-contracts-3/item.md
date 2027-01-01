---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:items-contract-b
- mod:mystcraft
- role:test-smith
- step:2
- ticket
- needs-split
---

# mystcraft: Item contracts (second pass): age book, linkbook, notebook, page, writing desk, vial

Independent second contract for the six items above, written from the Java only; do not read the first pass. Done: contract files valid for every item listed; scenarios for each attribute at its level. Notebook grid: 4 rows by 9 columns visible (36 slots).

Size: ~90k tokens.
Covers: agebook, linkbook, notebook, page, writing_desk_item, vial
Read first: spec 4. Tools, armor, items, 6. Complete registry
Java: ItemAgebook#initialize, ItemLinkbook#initialize, ItemNotebook#initialize, ItemPage#remapItemstack, ItemWritingDesk#a
Files: planning/mods/mystcraft.contract_b/agebook.json, planning/mods/mystcraft.contract_b/linkbook.json, planning/mods/mystcraft.contract_b/notebook.json, planning/mods/mystcraft.contract_b/page.json, planning/mods/mystcraft.contract_b/writing_desk_item.json, planning/mods/mystcraft.contract_b/vial.json

## Comments

### 2026-12-31T10:45:25Z · @test-smith

[test-smith] partial: B contracts for agebook, linkbook, notebook, page, writing_desk_item, vial written from the Java. Vial has no scenarios (render open); several custom-data key names are chosen here and unproven.
Files: planning/mods/mystcraft.contract_b/agebook.json, planning/mods/mystcraft.contract_b/linkbook.json, planning/mods/mystcraft.contract_b/notebook.json, planning/mods/mystcraft.contract_b/page.json, planning/mods/mystcraft.contract_b/writing_desk_item.json, planning/mods/mystcraft.contract_b/vial.json
Outline vs Java differences: (1) ItemPage.remapItemstack sets the stack to 0 when a page has no symbols, the outline does not say so; (2) ItemAgebook.initialize also rebinds a book whose age data is gone, not only first update; (3) notebook GUI is 4x9 visible but rowCount grows, so more pages scroll; (4) agebook/notebook display names: Java t() is 'AgeBook' and 'Descriptive Book' is the l() name, outline says 'Age Book'. Durability loss per use is not in the Java path I read (setHealth callers not checked): OPEN. Desk side-face refusal OPEN (use step has no face).

### 2026-12-31T20:42:03Z · @test-smith

[test-smith] partial: No files edited. Every scenarios list stays empty. Files with a stated reason (not_observable/no_scenario) were kept as written. Not verified against the spec. contract-check MOD=mystcraft: 0 problems. Open: vial.json, liquid.json, linkbook_entity.json and network_packets.json (contract_b) state no reason for empty scenarios; scenario steps not written because the step vocabulary was not read in this slice.

### 2026-12-31T20:42:03Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
