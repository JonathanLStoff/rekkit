---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: spec 3.3 says the crystal's cube is mirrored, the Java does not mirror it

ModelSoulTower:10-13 adds the box before it sets the mirror flag (i = true). From knowledge of 1.4.7's ModelRenderer (not checked in its source), the flag is read when the box is built, so it has no effect. The port draws it unmirrored.

## Resolution

### 2026-12-28T17:54:09Z · @conductor

Spec 3.3 and its part file now say the cube is not mirrored.
