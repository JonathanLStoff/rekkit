---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:block_entities-displays
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-link-modifier', '@mystcraft-contracts-book', '@mystcraft-contracts-b-2', '@mystcraft-contracts-book-2', '@mystcraft-contracts-b-3', '@mystcraft-contracts-decay', '@mystcraft-contracts-b-4', '@mystcraft-contract-book-2', '@mystcraft-contract-b-5', '@mystcraft-contract-star', '@mystcraft-contract-b-6', '@mystcraft-contract-volcano', '@mystcraft-contract-b-7']
---

# mystcraft: Lectern, bookstand, receptacle display family

Build the four book display tile entities (rotation, lectern timer, receptacle portal colour), the star fissure bounds and the volcano pipe controller. Done: levels 3 and 4 scenarios for displays pass.

Size: ~80k tokens.
Covers: book_display_family, star_fissure_te, volcano_controller_te
Read first: spec Machines / devices
Java: TileEntityBookDisplay#link, TileEntityLectern#g, TileEntityBookReceptacle#handleItemChange, TileEntityVolcanoController#updatePipe
Files: mods/mystcraft/src/block_entities/displays.rs
