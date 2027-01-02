---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:blocks-build-link-portal
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-book-2', '@mystcraft-contracts-b-3', '@mystcraft-book-receptacle']
---

# mystcraft: Link portal: frame tension, dynamic box, travel through the book

Build the link portal: dynamic box from neighbours, frame tension check that removes invalid portal blocks, entity travel through the receptacle's book keeping momentum without a platform, colour from the book. Travel code is the linking system in its own part; use what it provides. Done: contract-check clean; its level 1, 3, 4 scenarios pass.

Size: ~150k tokens.
Covers: linkportal
Read first: spec Machines / devices, Hooks needed, Uses from rekkit_core
Java: BlockLinkPortal#a, BlockLinkPortal#checkPortalTension, BlockLinkPortal#a
Files: mods/mystcraft/src/blocks/linkportal.rs, mods/mystcraft/hooks/src/blocks.rs
