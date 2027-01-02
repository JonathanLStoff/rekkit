---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:blocks-build-receptacle-crystal
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-book-2', '@mystcraft-contracts-b-3', '@mystcraft-writing-desk-2']
---

# mystcraft: Book receptacle and crystal: attachment and self-break rules

Build the receptacle (attaches to one of five faces against a crystal, thin plate, pulse fires its book) and the crystal (breaks itself without a linked book beside it, drops itself). Done: contract-check clean for both; their level 1, 3, 4 scenarios pass.

Size: ~110k tokens.
Covers: receptacle, crystal
Read first: spec Machines / devices, Hooks needed
Java: BlockBookReceptacle#b_, BlockCrystal#a
Files: mods/mystcraft/src/blocks/receptacle.rs, mods/mystcraft/src/blocks/crystal.rs, mods/mystcraft/hooks/src/blocks.rs
