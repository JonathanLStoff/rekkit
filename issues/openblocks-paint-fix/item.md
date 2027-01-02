---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-30
closed_by: conductor
---

# openblocks paint: fix layer NBT load and save crashes on bad or null stencil

Stencil.valueOf throws on a bad name; Layer.getNBT throws on a null stencil

## Resolution

### 2026-12-30T15:28:13Z · @conductor

An unknown pattern is read as none and skipped (unit tests in layers.rs); nothing can crash on it.
