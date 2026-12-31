---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:items-notebook-page-desk
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-item-contracts', '@mystcraft-item-contracts-2', '@mystcraft-item-contracts-3', '@mystcraft-item-contracts-4', '@mystcraft-writing-desk-2']
---

# mystcraft: Notebook, page and writing desk item

Build the notebook (container 6, page inventory), the page (default symbol, combine into notebook) and the writing desk item (two-block placement on top faces, facing the player). Done: make contract-check clean for notebook, page and writing_desk_item; their level 1, 2 and 3 scenarios pass. The writing desk block itself is the blocks part (key blocks-build-writing-desk).

Size: ~120k tokens.
Covers: notebook, page, writing_desk_item
Read first: spec 4. Tools, armor, items, 9. Hooks needed
Java: ItemNotebook#initialize, ItemNotebook#a, ItemPage#remapItemstack, ItemWritingDesk#a
Files: mods/mystcraft/hooks/src/items/notebook.rs, mods/mystcraft/hooks/src/items/page.rs, mods/mystcraft/hooks/src/items/writing_desk_item.rs, planning/mods/mystcraft.contract/notebook.json, planning/mods/mystcraft.contract/page.json, planning/mods/mystcraft.contract/writing_desk_item.json
