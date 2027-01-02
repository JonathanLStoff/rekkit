---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# slimalyzer: one-in-ten chunk state needs a stronger scenario

the current scenario only checks damage is 0 or 1; the Java's chunk.getRandomWithSeed(987234911L) needs the world seed to predict each chunk, so a ctl reporting that value would make it exact

## Resolution

### 2026-12-30T00:42:37Z · @conductor

Writer B has the stronger one: 60 chunks with a sum of 1 to 20. The merge keeps it.
