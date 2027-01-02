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

# openblocks guide: no guide.maxHalfAxis cap exists in the Java

The outline says each half-axis size runs 0 .. guide.maxHalfAxis (default 64). In the Java, Config has no maxHalfAxis key (make java-find finds none; guideRedstone and guideRenderRangeSq only, Config.java 336-339) and TileEntityGuide.incrementHalfAxis (TileEntityGuide.java 191-196) increments without any cap, decrementHalfAxis stops at 0. The outline's cap is not in the original: decide whether the port adds a cap (anti-crash rule 2 in classic-bug-policy) or the outline drops the 64 cap.

## Resolution

### 2026-12-30T02:09:38Z · @conductor

Known and decided (openblocks.parts/guide.md line 52): the cap is new in the port, so that a huge box cannot freeze the server; the outline marks it as port only.
