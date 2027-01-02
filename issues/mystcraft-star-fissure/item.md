---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:blocks-build-star-fissure
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-book-2', '@mystcraft-contracts-b-3', '@mystcraft-link-portal']
---

# mystcraft: Star fissure: invisible link block

Build the star fissure: no box, no drop, entities that enter travel through a link with the fissure sound keeping yaw. Done: contract-check clean; its level 1 and 4 scenarios pass.

Size: ~60k tokens.
Covers: starfissure
Read first: spec Machines / devices, Hooks needed
Java: BlockStarFissure#a
Files: mods/mystcraft/src/blocks/starfissure.rs, mods/mystcraft/hooks/src/blocks.rs
