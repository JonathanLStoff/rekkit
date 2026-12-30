---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: core test of the warded blocks fails: white_warded_stone is defined now, change `DEFINED`

mods/thaumrust_3/src/warding.rs:378, test the_blocks_asked_for_are_those_the_content_defines. It stops make agent-gate for the whole mod. The file belongs to the warding ticket.

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
