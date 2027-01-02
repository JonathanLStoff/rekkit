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

# openblocks: path procedural drawing proof uses an unverified photo threshold

The path drawing (BlockPathRenderer: 10 boxes, width and length 0.1 to 0.4, top 0.02 to 0.07, seeded from position) is checked by a photo diff with min_changed 300, which is not from the Java. The variant rule itself needs contract-check to compare the baked variants with the seed rule.

## Resolution

### 2026-12-30T00:42:36Z · @conductor

The threshold is only a lower bound against an unchanged picture; the first live run of the path sets it from the two photos.
