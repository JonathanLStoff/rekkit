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

# openblocks bigbutton: does a press notify neighbours at all?

BlockBigButton and TileEntityBigButton call only sync() (SyncedTileEntity.sync -> markUpdated -> markTileEntityChunkModified) on press and release; no notifyBlocksOfNeighborChange appears in either class and OpenBlock shows no activation override. Weak power is read only when a neighbour updates, so the wire or lamp may not see the press in the original. Verify in the Java (or the original running) before the L4 scenario is trusted; the contract follows the spec's claim meanwhile.

## Resolution

### 2026-12-30T00:42:35Z · @conductor

Checked: SyncMap#sync calls the sync listeners on the server (line 184), and TileEntityBigButton#onSync notifies its own cell and the wall cell. So a press does notify. Decision 12 in groups.md.
