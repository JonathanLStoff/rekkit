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

# pedometer: icon scenario is a photo diff of the hotbar, not a read of the icon

moving vs still is read from pixels over a walk of 1 s; a ctl that reports the stack's icon would test it exactly, and the sprint threshold 0.01 needs a faster walk than normal walking

## Resolution

### 2026-12-30T00:42:38Z · @conductor

Accepted: what a player sees is the picture, so a photo difference is the right test.
