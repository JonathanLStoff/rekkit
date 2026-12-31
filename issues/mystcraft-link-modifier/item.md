---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:block_entities-link-book
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-book', '@mystcraft-contracts-b-2', '@mystcraft-contract-link', '@mystcraft-contract-b-3', '@mystcraft-contract-book', '@mystcraft-contract-b-4']
---

# mystcraft: Link modifier and single-book holder

Build the link modifier (one filtered book slot at (80,35), boolean link options) and the single-book holder that pipes can insert and extract. Done: contract-check clean for link_modifier; levels 3, 4 and 6 pass.

Size: ~90k tokens.
Covers: link_modifier_gui, book_inventory
Read first: spec Machines / devices
Java: TileEntityLinkModifier#processMessageData, TileEntityBook#handlePipedItem, TileEntityBook#ejectItem
Files: mods/mystcraft/src/block_entities/link_book.rs
