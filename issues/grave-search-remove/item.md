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

# grave_search: remove the duplicate old band text (6..249) from the outline

planning/mods/openblocks.features.json holds two grave_search attributes: the old text with the Java band 6..249 (around line 2242) and the superseded one with the port band -58..313 (around line 2248). The contract covers use the port band; the old line should go, so no writer copies it.

## Resolution

### 2026-12-30T02:10:12Z · @conductor

Already done in e6bd3fb1: only the text with the port's band (-58..313) is left.
