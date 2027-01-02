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

# openblocks outline: xpdrain 'stops at an opaque block' is narrower than the Java

TileEntityXPDrain.searchForTank (decompiled lines 90-104): any non-air block with no tile entity stops the search (te == null returns), not only opaque ones; glass or a plank would stop it too; an opaque block with a non-fluid tile entity also stops it. The features and contract text say 'stops at an opaque block'.

## Resolution

### 2026-12-30T01:35:05Z · @conductor

Corrected from searchForTank: any block without a block entity stops the search, and an opaque one with a block entity.
