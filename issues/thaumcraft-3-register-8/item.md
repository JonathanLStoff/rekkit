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

# thaumrust_3: register the 16 warded stones for warding (use BLOCKS for DEFINED)

All 16 <colour>_warded_stone block JSONs now exist, but src/warding.rs:38 DEFINED still leaves the stones out, so hooks/src/glue/blocks/warding.rs:41,45 gives them no owner block entity and the test the_blocks_asked_for_are_those_the_content_defines should fail. Use BLOCKS there and remove DEFINED with its test. Must land in the same change as this content (issue thaumcraft-3-16).

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
