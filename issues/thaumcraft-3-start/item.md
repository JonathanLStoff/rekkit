---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: start the game again and confirm the create_dynamic_texture refusal is gone

The fix for warning 3 passes the hook tests but has not been run in the game. Check that the log has no 'out-of-phase mod call' and that the crystal core's rays are drawn; the magic item's glow can only be seen once its entity type exists.

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
