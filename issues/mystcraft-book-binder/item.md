---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:blocks-build-inventory
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-book', '@mystcraft-contracts-b-2']
---

# mystcraft: Book binder and link modifier: model, GUI slots, item drops

Build the two inventory blocks: full cube with the sprites in the features file, sided sprites on the link modifier, right-click opens GUI 5 and GUI 2, breaking drops stored items, hardness and resistance from the contract. Done: contract-check clean for both; their level 1, 3, 5 scenarios pass.

Size: ~90k tokens.
Covers: bookbinder, linkmodder
Read first: spec Machines / devices, Complete registry
Java: BlockBookBinder#a, BlockLinkModifier#a
Files: mods/mystcraft/src/blocks/bookbinder.rs, mods/mystcraft/src/blocks/linkmodder.rs, mods/mystcraft/hooks/src/blocks.rs
