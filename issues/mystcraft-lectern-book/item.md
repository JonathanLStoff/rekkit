---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:blocks-build-holders
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-book', '@mystcraft-contracts-b-2', '@mystcraft-book-binder']
---

# mystcraft: Lectern and book stand: book holding, rotation, GUI

Build the lectern (four-step rotation) and book stand (eight-step rotation, three-box model). Book insert, sneak take-back, GUI 1 otherwise; breaking drops the book; state kept on chunk reload. Done: contract-check clean for both; their level 1, 3, 5 scenarios pass.

Size: ~100k tokens.
Covers: lectern, bookstand
Read first: spec Machines / devices, Complete registry
Java: BlockLectern#a, BlockBookstand#a
Files: mods/mystcraft/src/blocks/lectern.rs, mods/mystcraft/src/blocks/bookstand.rs, mods/mystcraft/hooks/src/blocks.rs
