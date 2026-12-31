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

# thaumrust_3: decide how empty_space's faces are checked (contract asks for a static face, original is renderer-drawn)

The contract has faces.all = tunnel.png, so contract-check demands every face on the block model, while its own notes say 'not as a cube' (TileHoleRenderer). An empty model fails 6 checks; a cube would block the view through the tunnel. The test-smith or conductor must choose: an exemption for renderer-drawn blocks in the contract/check, or an accepted static model. This bead's 'contract-check is clean' condition cannot be met faithfully until then.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
