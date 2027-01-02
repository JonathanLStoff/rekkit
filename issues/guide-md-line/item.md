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

# guide.md line 34: a half-axis copy negates the value; the Java copies it equal

TileEntityGuide.copyHalfAxis (planning path: OpenBlocks TileEntityGuide.java:209-215) does toV.set(fromV.get()): the opposite half axis takes the same value. BlockGuide.createHalfAxisCopier (BlockGuide.java:60-68) passes halfAxis.negate() only as the target. The outline's 'negated for the other half' is wrong.

## Resolution

### 2026-12-30T02:20:54Z · @conductor

Corrected in 7e83d170 (TileEntityGuide.java 209-215).
