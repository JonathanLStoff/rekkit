---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:block_entities-page-binder
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-book', '@mystcraft-contracts-b-2', '@mystcraft-contract-page', '@mystcraft-contract-b-2']
---

# mystcraft: Page binder: blank page input, bound book result

Build the page binder: one filtered blank-page input at (241,27), a result slot at (385,27) that consumes inputs when taken, title and page list kept on the block. Done: contract-check clean for page_binder; levels 3 and 5 pass.

Size: ~100k tokens.
Covers: page_binder_gui
Read first: spec Machines / devices
Java: TileEntityBookBinder#insertPage, TileEntityBookBinder#buildItem, ContainerPageBinder#processMessage
Files: mods/mystcraft/src/block_entities/page_binder.rs
