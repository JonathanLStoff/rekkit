---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks tank id is also ported by buildrust: decide shared_with or not_shared

make-style contract check reports 'duplicate': buildrust already ports a block named tank. The outline entry tank (BlockTank, TileEntityTank, xpJuice) needs either "shared_with": "buildrust" with a c: tag, or a "not_shared" reason saying it is the OpenBlocks xp fluid tank, a different thing. I did not decide this; the spec writer should.

## Resolution

### 2026-12-30T01:21:26Z · @conductor

Not shared: this tank holds the mod's xp juice, joins its neighbours and keeps its fluid as an item; writer A's file says so in not_shared.
