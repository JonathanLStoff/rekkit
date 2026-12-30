---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: empty_space contract faces require a cube the original does not draw

For the test-smith. faces.all is thaumcraft/resources/tunnel.png, so contract-check fails an invisible model on all six faces, while the contract's own notes say it is drawn by TileHoleRenderer, not as a cube, and BlockHole:54-60 is neither opaque nor a full block. computercraft's turtle contract uses "all": "drawn by the original's code" for such a block. Until this changes the ticket's 'contract-check is clean' cannot be met without drawing a wrong cube.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
