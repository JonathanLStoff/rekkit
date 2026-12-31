---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 contract_b iron_golem_guardian_entity: the block the guardian is placed on may hide the husk

In the dart scenario a full stone stays at (0,6,0) between the guardian (north of it, eye height about 0.8) and the husk at z 7. The Java needs line of sight to shoot (AIDartAttack#e), so a right port may never fire and fail, and the 'without a Dart Launcher' scenario may pass for the wrong reason. Found by reading, not by playing. Remove the stone after placing, as golem_dart_launcher.json does. The Visor experience scenario places the same way, with its stone at (0,0,0) and its husk at z 5: check it too.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-living.
