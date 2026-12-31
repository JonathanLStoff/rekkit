---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:blocks-build-writing-desk
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-contract-writing-2', '@mystcraft-contract-b-8', '@mystcraft-lectern-book']
---

# mystcraft: Writing desk: two-half placement, GUI 0, drop rules

Build the writing desk: two halves along the facing, the foot removed with the head and the other way round, right-click opens GUI 0 from either half, drop rules from the head only. Done: contract-check clean; its level 1, 2, 3, 5 scenarios pass.

Size: ~90k tokens.
Covers: writing_desk
Read first: spec Machines / devices, Complete registry
Java: BlockWritingDesk#a, BlockWritingDesk#getMetadataFromDirection
Files: mods/mystcraft/src/blocks/writing_desk.rs, mods/mystcraft/hooks/src/blocks.rs
