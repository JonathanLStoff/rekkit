---
created: 2026-12-29
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: a shared helper for the library's grey panel

bigbutton_screen draws the panel and the slot frames of openblocks:gui/components itself; the other screens of the port need the same. It belongs in group base.

## Resolution

### 2026-12-30T22:05:47Z · @conductor

hooks/src/base/panel.rs draws the panel and the slot frames; eleven screens use it.
